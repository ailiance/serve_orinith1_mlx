# coder-response-debug-context

> Extraction du contexte de débogage depuis les erreurs HTTP de l'API :
> identifiants de requête, Cloudflare Ray, erreurs d'autorisation, et
> normalisation des messages d'erreur pour la télémétrie.

| | |
|---|---|
| **Couche** | 5 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-response-debug-context` extrait et normalise les métadonnées de débogage
présentes dans les réponses HTTP d'erreur du fournisseur de modèle (OpenAI /
ChatGPT). Elle sert deux usages distincts :

- **Débogage** : `ResponseDebugContext` agrège les en-têtes de corrélation
  (`x-request-id`, `x-oai-request-id`, `cf-ray`) et les informations
  d'erreur d'autorisation (`x-openai-authorization-error`,
  `x-error-json` décodé depuis base64 + JSON) pour aider au diagnostic.
- **Télémétrie** : `telemetry_transport_error_message` et
  `telemetry_api_error_message` produisent des messages d'erreur courts et
  sans données sensibles (les corps HTTP sont délibérément omis) destinés aux
  spans OTel.

**Frontières** : la crate ne fait aucune I/O, ne gère pas de retry, et ne
modifie pas les erreurs — elle les inspecte uniquement en lecture.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-api` — `ApiError`, `TransportError`
- **Dépendances externes notables** :
  - `base64` — décodage standard pour le header `x-error-json`
  - `http` — `HeaderMap`, `StatusCode` (via `TransportError::Http`)
  - `serde_json` — parsing JSON du payload décodé de `x-error-json`
- **Crates dépendantes** : `coder-core`, `coder-model-provider`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Contient l'intégralité de la crate : types, constantes privées, fonctions publiques et tests. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ResponseDebugContext` | **pub** | racine | Contexte de débogage extrait d'une réponse HTTP : `request_id`, `cf_ray`, `auth_error`, `auth_error_code` (tous `Option<String>`). Dérive `Debug`, `Default`, `Clone`, `PartialEq`, `Eq`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `extract_response_debug_context(transport: &TransportError) -> ResponseDebugContext` | **pub** | racine | Extrait le contexte depuis un `TransportError`. Ne traite que la variante `Http` ; retourne `Default` pour les autres. Essaie `x-request-id` puis `x-oai-request-id` pour `request_id`. Décode `x-error-json` (base64 → JSON → `error.code`). |
| `extract_response_debug_context_from_api_error(error: &ApiError) -> ResponseDebugContext` | **pub** | racine | Délègue à `extract_response_debug_context` si `ApiError::Transport`, sinon retourne `Default`. |
| `telemetry_transport_error_message(error: &TransportError) -> String` | **pub** | racine | Retourne `"http <code>"`, `"retry limit reached"`, `"timeout"`, ou le message réseau/build brut. N'inclut pas le corps HTTP. |
| `telemetry_api_error_message(error: &ApiError) -> String` | **pub** | racine | Délègue à `telemetry_transport_error_message` pour `Transport`, sinon retourne des messages courts (`"api error <code>"`, `"context window exceeded"`, etc.). |
| `extract_header` (closure interne) | privé | racine | Closure locale dans `extract_response_debug_context` : extrait la valeur d'un en-tête HTTP en `Option<String>`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `REQUEST_ID_HEADER` | privé `const &str` | racine | `"x-request-id"` |
| `OAI_REQUEST_ID_HEADER` | privé `const &str` | racine | `"x-oai-request-id"` |
| `CF_RAY_HEADER` | privé `const &str` | racine | `"cf-ray"` |
| `AUTH_ERROR_HEADER` | privé `const &str` | racine | `"x-openai-authorization-error"` |
| `X_ERROR_JSON_HEADER` | privé `const &str` | racine | `"x-error-json"` |

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` — tous les symboles publics sont définis directement dans `lib.rs`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_response_debug_context (lib.rs)"]
        RDC["struct ResponseDebugContext\nrequest_id, cf_ray\nauth_error, auth_error_code"]
        EXTR["extract_response_debug_context\nextract_response_debug_context_from_api_error"]
        TELEM["telemetry_transport_error_message\ntelemetry_api_error_message"]
        CONSTS["Constantes privees\n5 noms d'en-tetes"]
        EXTR --> RDC
        EXTR --> CONSTS
    end

    EXTR -->|"TransportError, ApiError"| API["coder-api"]
    EXTR -->|"base64 decode"| B64["base64"]
    EXTR -->|"JSON parse"| SJ["serde_json"]
    TELEM -->|"ApiError, TransportError"| API
```

## 6. Diagramme de flux (extraction du contexte de débogage)

```mermaid
flowchart TD
    A["extract_response_debug_context(transport)"] --> B{"transport == Http ?"}
    B -->|"Non (Network, Timeout...)"| Z["ResponseDebugContext::default()"]
    B -->|"Oui"| C["headers = transport.headers"]
    C --> D["request_id = x-request-id OU x-oai-request-id"]
    D --> E["cf_ray = cf-ray"]
    E --> F["auth_error = x-openai-authorization-error"]
    F --> G{"x-error-json\npresent ?"}
    G -->|"Non"| H["auth_error_code = None"]
    G -->|"Oui"| I["base64::decode(value)"]
    I --> J{"decode OK ?"}
    J -->|"Non"| H
    J -->|"Oui"| K["serde_json::from_slice(bytes)"]
    K --> L{"parse OK ?"}
    L -->|"Non"| H
    L -->|"Oui"| M["json.get('error').get('code')"]
    M --> N["auth_error_code = Some(code)"]
    H --> O["ResponseDebugContext { ... }"]
    N --> O
```

## 7. Diagramme de séquence (rapport d'erreur avec contexte de débogage)

```mermaid
sequenceDiagram
    participant Core as coder-core
    participant F as extract_response_debug_context_from_api_error
    participant E as extract_response_debug_context
    participant T as telemetry_api_error_message

    Core->>F: api_error (ApiError::Transport(Http 401))
    F->>E: extract_response_debug_context(transport)
    E->>E: extrait x-oai-request-id -> "req-abc"
    E->>E: extrait cf-ray -> "ray-xyz"
    E->>E: x-error-json: base64 -> JSON -> error.code="token_expired"
    E-->>F: ResponseDebugContext { request_id, cf_ray, auth_error_code }
    F-->>Core: ResponseDebugContext

    Core->>T: telemetry_api_error_message(api_error)
    T-->>Core: "http 401"
```

## 8. Points d'attention

- **Corps HTTP délibérément omis des messages de télémétrie** : les corps
  peuvent contenir des données sensibles (tokens, messages d'erreur avec
  contexte utilisateur). `telemetry_transport_error_message` n'expose que le
  code de statut HTTP, le type d'erreur réseau ou le message transport non-HTTP.
  C'est un choix de sécurité explicite, validé par le test
  `telemetry_error_messages_omit_http_bodies`.
- **Décodage `x-error-json` en chaîne d'options** : le pipeline base64 → JSON
  → `get("error")` → `get("code")` utilise `?` à chaque étape. Tout échec
  silencieux produit `auth_error_code = None` — aucune erreur n'est remontée à
  l'appelant. Cela simplifie l'usage mais rend difficile le diagnostic si le
  format du header change.
- **Priorité `x-request-id` sur `x-oai-request-id`** : l'ordre `.or_else()`
  donne la priorité au header standard ; le header spécifique OpenAI est le
  repli. Ce choix peut être contre-intuitif dans un contexte purement OpenAI.
- **Pas d'`unsafe`**, pas de `unwrap` dans le code de production.
- **La crate est très petite (1 fichier, ~166 LOC)** : envisager une fusion
  avec `coder-core` ou `coder-api` si les responsabilités restent aussi limitées.
  Sa valeur réside principalement dans l'isolation du couplage à `base64` et
  `serde_json` pour cette extraction spécifique.
