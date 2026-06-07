# coder-backend-client

> Client HTTP asynchrone pour l'API REST de coder-backend (et son équivalent
> ChatGPT/WHAM), couvrant la gestion des limites de débit, des comptes, des
> tâches cloud et de la configuration distribuée.

| | |
|---|---|
| **Couche** | 12 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-backend-client` encapsule toutes les requêtes HTTP vers le backend Coder
(et vers l'API WHAM de ChatGPT) en un seul client `Clone`. Elle gère :

- La **négociation d'URL** selon le style de chemin (`/api/coder/…` vs
  `/wham/…`), détecté automatiquement depuis `base_url`.
- L'**authentification** via un `SharedAuthProvider` injectable.
- Le **mappage** des payloads OpenAPI générés (`coder-backend-openapi-models`)
  vers des types de protocole interne (`coder-protocol`), notamment pour les
  snapshots de limites de débit, les crédits et les plans.
- La **désérialisation tolérante** de réponses hétérogènes (format natif vs
  ChatGPT, champs `null`/absents normalisés en `Vec` vides).
- Des **modèles artisanaux** pour les détails de tâche (`CodeTaskDetailsResponse`
  et le trait `CodeTaskDetailsResponseExt`) là où les modèles générés sont
  insuffisants.

**Ce que la crate ne fait PAS** : elle ne contient pas de logique métier, ne
gère pas de sessions persistantes, ne connait pas le format Sentry/feedback, et
ne décide pas comment réagir aux erreurs (c'est le rôle des crates appelantes).

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-api` — `SharedAuthProvider`.
  - `coder-backend-openapi-models` — modèles générés (`PaginatedListTaskListItem`,
    `RateLimitStatusPayload`, `ConfigBundleResponse`, `PlanType`, etc.).
  - `coder-client` — constructeur `reqwest` avec CA custom et cookie store
    Cloudflare.
  - `coder-login` — `CoderAuth`, `get_coder_user_agent`.
  - `coder-model-provider` — `auth_provider_from_auth`,
    `unauthenticated_auth_provider`.
  - `coder-protocol` — types de snapshot (`RateLimitSnapshot`,
    `CreditsSnapshot`, `SpendControlLimitSnapshot`, `AccountPlanType`, etc.).
- **Dépendances externes notables** :
  - `reqwest 0.12` (rustls-tls, json) — client HTTP async.
  - `serde` + `serde_json` — désérialisation / sérialisation.
  - `anyhow` — propagation d'erreurs interne.
  - `pretty_assertions` (dev).
- **Crates dépendantes** : `coder-app-server`, `coder-cloud-config`,
  `coder-cloud-tasks-client`, `coder-memories-write`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les deux modules ; réexporte l'API publique. |
| `client` | privé (`mod client`) | `Client`, `RequestError`, `AddCreditsNudgeCreditType`, `PathStyle` (privé), méthodes HTTP. |
| `types` | `pub(crate)` | Modèles artisanaux + réexports des modèles OpenAPI nécessaires. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum RequestError` | **pub** | `client` | Erreur enrichie : `UnexpectedStatus { method, url, status, content_type, body }` ou `Other(anyhow::Error)`. |
| `impl RequestError` | **pub** | `client` | `status() -> Option<StatusCode>`, `is_unauthorized() -> bool`. |
| `impl fmt::Display for RequestError` | **pub** | `client` | Message lisible incluant méthode, URL, status, body. |
| `impl std::error::Error for RequestError` | **pub** | `client` | `source()` pointe sur `anyhow::Error` pour `Other`. |
| `impl From<anyhow::Error> for RequestError` | **pub** | `client` | Conversion transparente. |
| `enum AddCreditsNudgeCreditType` | **pub** | `client` | `Credits` ou `UsageLimit`, sérialisé en `snake_case`. |
| `enum PathStyle` | privé | `client` | `CoderApi` (`/api/coder/…`) ou `ChatGptApi` (`/wham/…`). |
| `impl PathStyle` | privé | `client` | `from_base_url(base_url: &str) -> Self`. |
| `struct Client` | **pub** | `client` | Client HTTP cloneable : `base_url`, `http`, `auth_provider`, `user_agent`, `chatgpt_account_id`, `chatgpt_account_is_fedramp`, `path_style`. |
| `impl fmt::Debug for Client` | **pub** | `client` | Omet `auth_provider` (affiché `"<provider>"`). |
| `struct SendAddCreditsNudgeEmailRequest` | privé | `client` | Body JSON `{ credit_type }` pour l'endpoint de nudge. |
| `struct AccountsCheckResponse` | **pub** | `types` | Comptes disponibles : `accounts`, `account_ordering`, `default_account_id`. |
| `struct AccountEntry` | **pub** | `types` | Entrée de compte : `id`, `name`, `profile_picture_url`, `structure`. |
| `struct RawAccountsCheckResponse` | privé | `types` | DTO brut de désérialisation. |
| `enum RawAccounts` | privé | `types` | `List(Vec<AccountEntry>)` ou `Map(HashMap<String, ChatGptAccountEntry>)` — format ChatGPT vs Coder. |
| `impl Default for RawAccounts` | privé | `types` | `List(Vec::new())`. |
| `struct ChatGptAccountEntry` | privé | `types` | Wrapper ChatGPT `{ account: ChatGptAccountInfo }`. |
| `struct ChatGptAccountInfo` | privé | `types` | Champs du compte au format ChatGPT. |
| `impl<'de> Deserialize<'de> for AccountsCheckResponse` | privé | `types` | Normalise les deux formats en `Vec<AccountEntry>`. |
| `struct CodeTaskDetailsResponse` | **pub** | `types` | Détails d'une tâche cloud : `current_user_turn`, `current_assistant_turn`, `current_diff_task_turn`. |
| `struct Turn` | **pub** | `types` | Tour : `id`, `attempt_placement`, `turn_status`, `sibling_turn_ids`, `input_items`, `output_items`, `worklog`, `error`. |
| `struct TurnItem` | **pub** | `types` | Item d'un tour : `kind`, `role`, `content`, `diff`, `output_diff`. |
| `enum ContentFragment` | **pub** | `types` | `Structured(StructuredContent)` ou `Text(String)`. |
| `struct StructuredContent` | **pub** | `types` | `content_type`, `text`. |
| `struct DiffPayload` | **pub** | `types` | `diff: Option<String>`. |
| `struct Worklog` | **pub** | `types` | `messages: Vec<WorklogMessage>`. |
| `struct WorklogMessage` | **pub** | `types` | `author`, `content`. |
| `struct Author` | **pub** | `types` | `role: Option<String>`. |
| `struct WorklogContent` | **pub** | `types` | `parts: Vec<ContentFragment>`. |
| `struct TurnError` | **pub** | `types` | `code`, `message`. |
| `trait CodeTaskDetailsResponseExt` | **pub** | `types` | Extension du type `CodeTaskDetailsResponse` : `unified_diff`, `assistant_text_messages`, `user_text_prompt`, `assistant_error_message`. |
| `impl CodeTaskDetailsResponseExt for CodeTaskDetailsResponse` | **pub** | `types` | Implémentation parcourant les champs `current_*_turn`. |
| `struct TurnAttemptsSiblingTurnsResponse` | **pub** | `types` | `sibling_turns: Vec<HashMap<String, Value>>`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `Client::new(base_url) -> Result<Self>` | **pub** | `client` | Construit le client ; normalise les URL ChatGPT et détermine `PathStyle`. |
| `Client::from_auth(base_url, auth) -> Result<Self>` | **pub** | `client` | Constructeur avec `CoderAuth` et user-agent par défaut. |
| `Client::with_auth_provider(self, auth) -> Self` | **pub** | `client` | Builder : remplace le provider d'auth. |
| `Client::with_user_agent(self, ua) -> Self` | **pub** | `client` | Builder : fixe le User-Agent. |
| `Client::with_chatgpt_account_id(self, id) -> Self` | **pub** | `client` | Builder : ajoute l'en-tête `ChatGPT-Account-Id`. |
| `Client::with_fedramp_routing_header(self) -> Self` | **pub** | `client` | Builder : ajoute `X-OpenAI-Fedramp: true`. |
| `Client::with_path_style(self, style) -> Self` | **pub** | `client` | Builder : force le style de chemin. |
| `Client::headers(&self) -> HeaderMap` | privé | `client` | Assemble les en-têtes (UA, auth, ChatGPT account, FedRAMP). |
| `Client::exec_request(req, method, url) -> Result<(String,String)>` | privé (async) | `client` | Exécute et lit le corps ; bail sur status non-2xx. |
| `Client::exec_request_detailed(req, method, url) -> Result<(String,String), RequestError>` | privé (async) | `client` | Comme `exec_request` mais retourne `RequestError`. |
| `Client::decode_json<T>(url, ct, body) -> Result<T>` | privé | `client` | Désérialise JSON avec message d'erreur enrichi. |
| `Client::get_rate_limits(&self) -> Result<RateLimitSnapshot>` | **pub** (async) | `client` | Retourne le snapshot principal (préférence `limit_id = "coder"`). |
| `Client::get_rate_limits_many(&self) -> Result<Vec<RateLimitSnapshot>>` | **pub** (async) | `client` | Retourne tous les snapshots de limites (principal + additionnels). |
| `Client::get_accounts_check(&self) -> Result<AccountsCheckResponse>` | **pub** (async) | `client` | GET `/api/coder/accounts/check`. |
| `Client::send_add_credits_nudge_email(credit_type) -> Result<(), RequestError>` | **pub** (async) | `client` | POST nudge email crédits/usage-limit. |
| `Client::list_tasks(limit, task_filter, environment_id, cursor) -> Result<PaginatedListTaskListItem>` | **pub** (async) | `client` | GET liste de tâches avec filtres optionnels. |
| `Client::get_task_details(task_id) -> Result<CodeTaskDetailsResponse>` | **pub** (async) | `client` | GET détails d'une tâche. |
| `Client::get_task_details_with_body(task_id) -> Result<(CodeTaskDetailsResponse, String, String)>` | **pub** (async) | `client` | Idem + corps brut + content-type (pour logging). |
| `Client::list_sibling_turns(task_id, turn_id) -> Result<TurnAttemptsSiblingTurnsResponse>` | **pub** (async) | `client` | GET tentatives alternatives d'un tour. |
| `Client::get_config_bundle(&self) -> Result<ConfigBundleResponse, RequestError>` | **pub** (async) | `client` | GET bundle de configuration cloud. |
| `Client::create_task(request_body) -> Result<String>` | **pub** (async) | `client` | POST création d'une tâche ; extrait l'id depuis `task.id` ou `id`. |
| `Client::rate_limit_snapshots_from_payload(payload) -> Vec<RateLimitSnapshot>` | privé | `client` | Convertit `RateLimitStatusPayload` en vecteur de snapshots. |
| `Client::make_rate_limit_snapshot(…) -> RateLimitSnapshot` | privé | `client` | Assemble un snapshot individuel depuis ses composants. |
| `Client::map_rate_limit_reached_type(kind) -> Option<RateLimitReachedType>` | privé | `client` | Convertit le kind backend en type protocole. |
| `Client::send_add_credits_nudge_email_url(&self) -> String` | privé | `client` | Construit l'URL de nudge selon `PathStyle`. |
| `Client::map_rate_limit_window(window) -> Option<RateLimitWindow>` | privé | `client` | Convertit une fenêtre OpenAPI en `RateLimitWindow`. |
| `Client::map_credits(credits) -> Option<CreditsSnapshot>` | privé | `client` | Convertit `CreditStatusDetails` en `CreditsSnapshot`. |
| `Client::map_individual_limit(details) -> SpendControlLimitSnapshot` | privé | `client` | Convertit `SpendControlLimitDetails`. |
| `Client::map_plan_type(plan_type) -> AccountPlanType` | privé | `client` | Mappe exhaustivement tous les variants `PlanType` OpenAPI. |
| `Client::window_minutes_from_seconds(seconds) -> Option<i64>` | privé | `client` | Convertit des secondes en minutes (arrondies au plafond). |
| `ContentFragment::text(&self) -> Option<&str>` | privé | `types` | Extrait le texte non vide d'un fragment (texte brut ou `content_type=text`). |
| `TurnItem::text_values(&self) -> Vec<String>` | privé | `types` | Collecte les fragments textuels d'un item. |
| `TurnItem::diff_text(&self) -> Option<String>` | privé | `types` | Extrait le diff d'un item `output_diff` ou `pr`. |
| `Turn::unified_diff(&self) -> Option<String>` | privé | `types` | Premier diff trouvé dans `output_items`. |
| `Turn::message_texts(&self) -> Vec<String>` | privé | `types` | Messages textuels des output items + worklog assistant. |
| `Turn::user_prompt(&self) -> Option<String>` | privé | `types` | Texte du prompt utilisateur depuis `input_items`. |
| `Turn::error_summary(&self) -> Option<String>` | privé | `types` | Résumé d'erreur `code: message`. |
| `WorklogMessage::is_assistant(&self) -> bool` | privé | `types` | `role == "assistant"` (insensible à la casse). |
| `WorklogMessage::text_values(&self) -> Vec<String>` | privé | `types` | Textes des fragments du worklog. |
| `TurnError::summary(&self) -> Option<String>` | privé | `types` | Combine code et message si présents. |
| `deserialize_vec<D,T>(deserializer) -> Result<Vec<T>>` | privé | `types` | Désérialise `Option<Vec<T>>` → `Vec<T>` (None → vide). |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| (aucune déclarée explicitement) | — | — | Les URLs sont construites dynamiquement selon `PathStyle`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `AddCreditsNudgeCreditType` | `client::AddCreditsNudgeCreditType` |
| `Client` | `client::Client` |
| `RequestError` | `client::RequestError` |
| `AccountEntry` | `types::AccountEntry` |
| `AccountsCheckResponse` | `types::AccountsCheckResponse` |
| `CodeTaskDetailsResponse` | `types::CodeTaskDetailsResponse` |
| `CodeTaskDetailsResponseExt` | `types::CodeTaskDetailsResponseExt` |
| `ConfigBundleResponse` | `types::ConfigBundleResponse` (via `coder-backend-openapi-models`) |
| `DeliveredConfigToml` | `types` (via `coder-backend-openapi-models`) |
| `DeliveredRequirementsToml` | `types` (via `coder-backend-openapi-models`) |
| `DeliveredTomlFragment` | `types` (via `coder-backend-openapi-models`) |
| `PaginatedListTaskListItem` | `types` (via `coder-backend-openapi-models`) |
| `TaskListItem` | `types` (via `coder-backend-openapi-models`) |
| `TurnAttemptsSiblingTurnsResponse` | `types::TurnAttemptsSiblingTurnsResponse` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_backend_client"]
        LIB["lib.rs — pub use"]
        CLIENT["mod client\nClient / RequestError\nAddCreditsNudgeCreditType\nPathStyle (privé)"]
        TYPES["mod types (pub crate)\nModèles artisanaux\nCodeTaskDetailsResponse\nAccountsCheckResponse\nCodeTaskDetailsResponseExt\n+ réexports OpenAPI"]
    end

    LIB --> CLIENT
    LIB --> TYPES

    OPENAPI["coder-backend-openapi-models\n(PlanType, RateLimitStatusPayload,\nConfigBundleResponse, …)"]
    TYPES -.->|"pub use"| OPENAPI

    CODERAPI["coder-api\nSharedAuthProvider"]
    CODERCLIENT["coder-client\nbuild_reqwest_client_with_custom_ca\nwith_chatgpt_cloudflare_cookie_store"]
    CODERLOGIN["coder-login\nCoderAuth\nget_coder_user_agent"]
    CODERPROT["coder-protocol\nRateLimitSnapshot\nCreditsSnapshot…"]
    CODERMODEL["coder-model-provider\nauth_provider_from_auth"]

    CLIENT -.->|"dépend"| CODERAPI
    CLIENT -.->|"dépend"| CODERCLIENT
    CLIENT -.->|"dépend"| CODERLOGIN
    CLIENT -.->|"dépend"| CODERPROT
    CLIENT -.->|"dépend"| CODERMODEL
    CLIENT -.->|"mapping"| OPENAPI
```

## 6. Diagramme de flux (get_rate_limits → RateLimitSnapshot)

```mermaid
flowchart LR
    A["get_rate_limits()"] --> B["get_rate_limits_many()"]
    B --> C["GET /api/coder/usage\nou /wham/usage"]
    C --> D["exec_request → body"]
    D --> E["decode_json → RateLimitStatusPayload"]
    E --> F["rate_limit_snapshots_from_payload"]
    F --> G["make_rate_limit_snapshot (coder)"]
    F -->|"additional_rate_limits"| H["make_rate_limit_snapshot (autres)"]
    G --> I["Vec<RateLimitSnapshot>"]
    H --> I
    I --> J{"find limit_id == coder ?"}
    J -->|"oui"| K["retourne ce snapshot"]
    J -->|"non"| L["retourne snapshots[0]"]
```

## 7. Diagramme de séquence (create_task + désambiguïsation de l'id)

```mermaid
sequenceDiagram
    participant Caller as "coder-cloud-tasks-client"
    participant C as "Client"
    participant Backend as "Backend HTTP"

    Caller->>C: create_task(request_body)
    C->>Backend: POST /api/coder/tasks (JSON)
    Backend-->>C: 200 OK { "task": { "id": "xyz" }, … }
    C->>C: serde_json::from_str(body)
    alt "task.id" présent
        C-->>Caller: Ok("xyz")
    else "id" présent au niveau racine
        C-->>Caller: Ok(id_racine)
    else aucun id
        C-->>Caller: Err(bail)
    end
```

## 8. Points d'attention

- **Double format de réponse** (`accounts/check`) : le backend natif renvoie un tableau d'objets, le backend ChatGPT renvoie une map `{ account_id: { account: … } }`. La désérialisation untagged de `RawAccounts` gère les deux, avec reconstruction de `Vec<AccountEntry>` depuis `account_ordering`.
- **`CodeTaskDetailsResponse` artisanal** : un commentaire dans `types.rs` indique explicitement que les modèles générés sont « pretty bad » — les structs `Turn`, `TurnItem`, `ContentFragment`, etc. sont des modèles main-rolled avec tolérance aux `null`/absents (via `deserialize_vec`).
- **Normalisation ChatGPT** : dans `Client::new`, les hostnames `chatgpt.com` et `chat.openai.com` sont automatiquement redirigés vers `/backend-api`, et `PathStyle` bascule sur `ChatGptApi` — transparent pour l'appelant.
- **`window_minutes_from_seconds`** : division entière avec arrondissement au plafond `(seconds + 59) / 60` ; retourne `None` si `seconds <= 0`.
- **`#[allow(clippy::unwrap_used)]` absent** : les `unwrap_or_default()` dans `exec_request` (lecture du body) sont volontairement laissés tolérants — une erreur de lecture de corps est convertie en chaîne vide, pas en panique.
- **`publish = false`** dans `Cargo.toml` : crate non publiée sur crates.io, usage interne uniquement.
