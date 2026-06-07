# Référence — API modèle (wire `Responses`)

> Pièce maîtresse de la documentation de référence. Décrit **comment l'agent dialogue avec le modèle** : le protocole « Responses », la forme des requêtes/réponses, le flux SSE, la sérialisation des outils, la sélection du fournisseur et l'authentification.
>
> Cible du fork `ailiance_coder` : **endpoint compatible OpenAI** (le wire `Responses` est conservé tel quel). Voir le How-to de configuration en fin de page.
>
> Chemins cités relatifs au workspace Rust (`coder-rs/`, renommé `coder-rs/` — cf. [crate-rename-map](crate-rename-map.md)). Les anciens crates `codex-api`/`codex-core`/`codex-model-provider-info` sont renommés `coder-api`/`coder-core`/`coder-model-provider-info`.

---

## 1. Vue d'ensemble

L'agent ne parle qu'**un seul protocole de fil** (« wire API »), l'API **Responses** d'OpenAI (`POST /responses`, en streaming SSE). L'ancien wire `chat` a été retiré.

```
core (boucle d'agent)
   │  construit un  Prompt { input, tools, ... }
   ▼
core/src/client.rs ── ResponsesApiRequest ──▶  coder-api (ResponsesClient)
   │                                              │  POST {base_url}/responses
   │                                              ▼
   │                                         endpoint HTTP du fournisseur
   │            flux SSE (text/event-stream)      │
   ◀── ResponseEvent ◀── parsing SSE ◀────────────┘
   │
   ▼  applique les ResponseItem (texte, function_call, reasoning…)
core → outils (apply-patch, shell, MCP) → nouvelle itération
```

- **`coder-core`** orchestre : il transforme l'état de conversation en `ResponsesApiRequest`, ouvre le flux, consomme les `ResponseEvent`, exécute les outils demandés, et boucle.
- **`coder-api`** est la couche transport : construction de la requête HTTP, en-têtes, ouverture du flux, **parsing SSE** en `ResponseEvent`, gestion des erreurs/retries, et variante **WebSocket** (`Responses-over-WebSocket`).
- **`coder-model-provider-info`** décrit *où* et *comment* appeler (base URL, clé d'API, en-têtes, timeouts).

---

## 2. La requête : `ResponsesApiRequest`

Définie dans [`coder-api/src/common.rs:170`](../../coder-rs/coder-api/src/common.rs) :

```rust
pub struct ResponsesApiRequest {
    pub model: String,                 // id du modèle demandé
    pub instructions: String,          // prompt système (omis si vide)
    pub input: Vec<ResponseItem>,      // historique + nouveaux messages/outils
    pub tools: Vec<serde_json::Value>, // outils exposés (JSON, format Responses)
    pub tool_choice: String,           // "auto" | "none" | ...
    pub parallel_tool_calls: bool,
    pub reasoning: Option<Reasoning>,  // effort + résumé de raisonnement
    pub store: bool,                   // persistance côté serveur
    pub stream: bool,                  // true → SSE
    pub include: Vec<String>,          // champs additionnels à inclure
    pub service_tier: Option<String>,
    pub prompt_cache_key: Option<String>,
    pub text: Option<TextControls>,    // format de sortie / verbosité
    pub client_metadata: Option<HashMap<String, String>>,
}
```

Points saillants :
- **`input: Vec<ResponseItem>`** — c'est le cœur : la conversation est une liste d'« items » typés (message utilisateur, sortie texte du modèle, appel d'outil, sortie d'outil, raisonnement). Le type `ResponseItem` vient de `coder-protocol`.
- **`tools: Vec<serde_json::Value>`** — déjà sérialisés au **format Responses** (voir §5).
- **`reasoning`** — `Reasoning { effort: Option<ReasoningEffortConfig>, summary: Option<ReasoningSummaryConfig> }` ([`common.rs`](../../coder-rs/coder-api/src/common.rs)).
- La construction se fait dans [`coder-core/src/client.rs:745`](../../coder-rs/core/src/client.rs) (`get_formatted_input()` + `create_tools_json_for_responses_api`).

### Variante WebSocket

Pour les fournisseurs supportant `supports_websockets`, la même charge utile est convertie en `ResponseCreateWsRequest` (enveloppe `ResponsesWsRequest` taggée `response.create` / `response.processed`, [`common.rs:216-277`](../../coder-rs/coder-api/src/common.rs)), permettant l'envoi **incrémental** de l'`input` (réutilisation du delta — cf. `client.rs:1018`).

---

## 3. La réponse : flux SSE → `ResponseEvent`

L'endpoint répond en **`text/event-stream`**. Le parsing (dans [`coder-api/src/sse/`](../../coder-rs/coder-api/src/sse/)) produit un flux d'événements typés `ResponseEvent` ([`common.rs:72`](../../coder-rs/coder-api/src/common.rs)) :

| Variante | Sens |
|---|---|
| `Created` | La réponse a été créée côté serveur. |
| `OutputItemAdded(ResponseItem)` / `OutputItemDone(ResponseItem)` | Un item de sortie commence / est finalisé (message, `function_call`, reasoning…). |
| `OutputTextDelta(String)` | Fragment de texte en streaming. |
| `ToolCallInputDelta { item_id, call_id, delta }` | Fragment des arguments d'un appel d'outil. |
| `ReasoningSummaryDelta` / `ReasoningContentDelta` / `ReasoningSummaryPartAdded` | Fragments de raisonnement. |
| `Completed { response_id, token_usage, end_turn }` | Fin de la réponse : id, usage de tokens, fin de tour. |
| `ServerModel(String)` | Modèle réellement utilisé (peut différer si routage de sécurité). |
| `ModelVerifications(Vec<…>)` | Vérification de compte recommandée. |
| `ServerReasoningIncluded(bool)` | Le serveur a déjà compté les tokens de raisonnement. |
| `RateLimits(RateLimitSnapshot)` | Instantané des quotas. |
| `ModelsEtag(String)` | ETag du catalogue de modèles. |

`core` consomme ces événements pour : accumuler le texte affiché, détecter les appels d'outils à exécuter, suivre l'usage de tokens, et décider de la fin du tour (`end_turn`).

---

## 4. Le client transport : `coder-api`

Modules clés ([`coder-api/src/`](../../coder-rs/coder-api/src/)) :

| Module | Rôle |
|---|---|
| `endpoint/responses.rs` | `ResponsesClient` — POST `/responses`, ouverture du flux. |
| `endpoint/responses_websocket.rs` | Variante WebSocket. |
| `requests/responses.rs`, `requests/headers.rs` | Construction de la requête HTTP et des en-têtes. |
| `sse/responses.rs` | Parsing SSE → `ResponseEvent`. |
| `auth.rs` | `trait AuthProvider` (applique l'auth à la requête). |
| `rate_limits.rs` | Extraction des quotas depuis les en-têtes. |
| `error.rs` | `enum ApiError`. |
| `common.rs` | Types partagés (requêtes, `ResponseEvent`, `Reasoning`, `TextControls`…). |
| `endpoint/{compact,images,memories,models,search,realtime_*}.rs` | Endpoints annexes (compaction, images, mémoires, catalogue, recherche, realtime). |

Côté `core`, l'endpoint et les constantes sont dans [`client.rs`](../../coder-rs/core/src/client.rs) :
- `RESPONSES_ENDPOINT = "/responses"` (`:147`), `RESPONSES_COMPACT_ENDPOINT = "/responses/compact"` (`:148`).
- Transport `reqwest` construit par `build_reqwest_client()` ([`coder-login`](../../coder-rs/login/)).

---

## 5. Sérialisation des outils

Les outils exposés au modèle (édition de fichiers, shell, MCP, recherche…) sont convertis au format attendu par l'API Responses via **`create_tools_json_for_responses_api(&prompt.tools)`** (crate [`coder-tools`](../../coder-rs/tools/), appelé en [`client.rs:748`](../../coder-rs/core/src/client.rs)). Le résultat est un `Vec<serde_json::Value>` placé dans `ResponsesApiRequest.tools`. Les appels d'outils renvoyés par le modèle arrivent comme `ResponseItem::FunctionCall` (via `OutputItemDone`) et leurs arguments en streaming via `ToolCallInputDelta`.

---

## 6. Le fournisseur : `ModelProviderInfo`

Défini dans [`coder-model-provider-info/src/lib.rs:85`](../../coder-rs/model-provider-info/src/lib.rs). C'est la **structure de configuration** qui décrit un fournisseur :

| Champ | Rôle |
|---|---|
| `name: String` | Nom affiché. |
| `base_url: Option<String>` | URL de base de l'API **compatible OpenAI**. |
| `env_key: Option<String>` | Nom de la variable d'env contenant la clé d'API. |
| `env_key_instructions: Option<String>` | Aide pour obtenir/poser la clé. |
| `experimental_bearer_token: Option<String>` | Jeton bearer statique (déconseillé hors usage programmatique). |
| `auth: Option<ModelProviderAuthInfo>` | Auth par commande (bearer généré par un programme). |
| `aws: Option<ModelProviderAwsAuthInfo>` | Auth AWS SigV4 (Bedrock). |
| `wire_api: WireApi` | Protocole de fil — **toujours `Responses`** (`:53`). |
| `query_params`, `http_headers`, `env_http_headers` | Paramètres d'URL et en-têtes (valeur littérale ou via variable d'env). |
| `request_max_retries`, `stream_max_retries`, `stream_idle_timeout_ms`, `websocket_connect_timeout_ms` | Robustesse réseau. |
| `requires_openai_auth: bool` | Si `true`, écran de login OpenAI/ChatGPT au 1ᵉʳ lancement ; si **`false`** (défaut), pas de login, la clé vient de `env_key`. |
| `supports_websockets: bool` | Active le transport WebSocket. |

Constructeurs utiles : `create_openai_provider(base_url)` (`:319`), `create_oss_provider(port, wire)` (`:476`, pour Ollama/LM Studio), `create_built_in_model_providers()` (`:412`, registre des défauts). Les utilisateurs peuvent **surcharger/étendre** via la clé `model_providers` de `config.toml`.

### Authentification

- **Clé d'API par variable d'env** (cas du fork) : `env_key` nomme la variable, lue à l'exécution, posée en `Authorization: Bearer <clé>`.
- **Bearer statique** : `experimental_bearer_token`.
- **Commande** : `auth.command` produit le jeton.
- **AWS SigV4** : `aws` (incompatible avec les autres modes et avec les WebSockets — cf. `validate()` `:150`).
- Le `trait AuthProvider` ([`coder-api/src/auth.rs:30`](../../coder-rs/coder-api/src/auth.rs)) applique l'auth à chaque requête (`async fn apply_auth(...)`).

---

## 7. How-to — brancher un endpoint compatible OpenAI

> Mode **How-to** (Diátaxis), distinct de la référence ci-dessus.

Objectif : faire pointer `ailiance_coder` vers votre endpoint compatible Responses, sans login ChatGPT.

1. **Provider par défaut intégré** (fait dans le code lors de la Phase 2 du fork) : un `ModelProviderInfo` est enregistré dans `create_built_in_model_providers()` avec `wire_api = Responses`, `requires_openai_auth = false`, `base_url = "<votre endpoint>"`, `env_key = "AILIANCE_CODER_API_KEY"`.

2. **Ou via `config.toml`** (`~/.ailiance_coder/config.toml`), sans modifier le code :

   ```toml
   model = "votre-modele"
   model_provider = "ailiance"

   [model_providers.ailiance]
   name = "Ailiance"
   base_url = "https://api.exemple.tld/v1"
   env_key = "AILIANCE_CODER_API_KEY"
   wire_api = "responses"
   # en-têtes optionnels :
   # http_headers = { "X-Custom" = "valeur" }
   # env_http_headers = { "X-Org" = "AILIANCE_ORG" }
   ```

3. **Fournir la clé** :

   ```bash
   export AILIANCE_CODER_API_KEY="sk-…"
   ```

4. **Lancer** :

   ```bash
   cargo run --bin ailiance_coder -- exec "dis bonjour"
   # diagnostic réseau :
   RUST_LOG=debug cargo run --bin ailiance_coder -- exec "ping"
   ```

   Vérifier dans les logs que la requête part vers `{base_url}/responses` et qu'un flux SSE est reçu.

### Pré-requis : l'endpoint doit parler « Responses »

Le serveur cible doit implémenter `POST /responses` en SSE avec la sémantique d'événements du §3. **S'il ne parle qu'une autre API** (Chat Completions classique, Anthropic Messages, Gemini…), il faut un nouveau wire : ajouter une variante à `WireApi`, un module `endpoint/` dans `coder-api`, et la traduction requête/réponse/SSE dans `core/src/client.rs`. **Hors périmètre du fork** (choix : compatible OpenAI).
