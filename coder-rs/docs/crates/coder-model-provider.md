# coder-model-provider

> Abstraction d'exécution pour les backends de modèles IA : trait `ModelProvider`
> unifiant OpenAI-compatible et Amazon Bedrock Mantle, résolution de l'auth par
> requête, catalogue de modèles et télémétrie des appels `/models`.

| | |
|---|---|
| **Couche** | 11 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-model-provider` expose le trait `ModelProvider` qui représente un backend
de modèle IA au moment de l'exécution. Elle couvre quatre responsabilités :

1. **Abstraction du provider** (`provider.rs`) : trait `ModelProvider` async,
   implémenté par `ConfiguredModelProvider` (OpenAI-compatible) et
   `AmazonBedrockModelProvider`. Fournit `capabilities()`, `api_auth()`,
   `models_manager()`, `account_state()`, etc.

2. **Résolution de l'auth par requête** (`auth.rs`) : sélectionne le bon
   `AuthProvider` selon le type de `CoderAuth` — `AgentIdentityAuthProvider`
   (en-tête `AgentAssertion` signé), `BearerAuthProvider` (token `Bearer`),
   ou `UnauthenticatedAuthProvider`. Gère aussi l'auth par commande externe
   via `AuthManager::external_bearer_only`.

3. **Amazon Bedrock Mantle** (`amazon_bedrock/`) : implémentation spécialisée
   avec SigV4 (`BedrockMantleSigV4AuthProvider`), token bearer via
   `AWS_BEARER_TOKEN_BEDROCK`, catalogue statique de deux modèles GPT remappés
   aux slugs Mantle, et résolution de l'URL régionale.

4. **Endpoint `/models`** (`models_endpoint.rs`) : client OpenAI-compatible
   wrappant `ModelsClient` avec timeout 5 s, telémétrie OTEL/feedback sur
   chaque tentative.

**Ce que la crate ne fait pas** : elle n'envoie pas les requêtes de complétion
IA (c'est `coder-api`), ne définit pas la structure des modèles (c'est
`coder-protocol`), et ne gère pas la configuration (c'est `coder-config`).

---

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-agent-identity` — `authorization_header_for_agent_task`,
    `AgentIdentityKey`, `AgentTaskAuthorizationTarget`.
  - `coder-login` — `AuthManager`, `CoderAuth`, `AuthEnvTelemetry`,
    `collect_auth_env_telemetry`, `default_client::build_reqwest_client`.
  - `coder-api` — trait `AuthProvider`, `SharedAuthProvider`, `ModelsClient`,
    `ReqwestTransport`, `RequestTelemetry`, `Provider`, `auth_header_telemetry`,
    `map_api_error`.
  - `coder-aws-auth` — `AwsAuthContext`, `AwsAuthConfig`, `AwsAuthError`,
    `AwsRequestToSign`.
  - `coder-client` — `Request`, `RequestBody`, `RequestCompression`.
  - `coder-feedback` — `FeedbackRequestTags`, `emit_feedback_request_tags_with_auth_env`.
  - `coder-model-provider-info` — `ModelProviderInfo`, `ModelProviderAwsAuthInfo`,
    constantes `AMAZON_BEDROCK_GPT_5_4_MODEL_ID`, `AMAZON_BEDROCK_GPT_5_5_MODEL_ID`.
  - `coder-models-manager` — `OpenAiModelsManager`, `StaticModelsManager`,
    `SharedModelsManager`, `ModelsEndpointClient`, `bundled_models_response`.
  - `coder-otel` — `TelemetryAuthMode`, `start_global_timer`.
  - `coder-protocol` — `ProviderAccount`, `ModelsResponse`, `ModelInfo`,
    `CoderErr`, types d'erreur.
  - `coder-response-debug-context` — `extract_response_debug_context`,
    `telemetry_transport_error_message`.

- **Dépendances externes notables** :
  - `async-trait` — macros pour les traits async.
  - `http` — `HeaderMap`, `HeaderValue`, `StatusCode`.
  - `tokio` (features `sync`, `time`) — `timeout`.
  - `tracing` (feature `log`) — logs structurés OTEL.
  - (dev) `pretty_assertions`, `serde_json`, `tokio` (macros, rt), `wiremock`.

- **Crates dépendantes** (qui utilisent `coder-model-provider`) :
  `coder-analytics`, `coder-app-server`, `coder-app-server-transport`,
  `coder-backend-client`, `coder-cli`, `coder-cloud-tasks`, `coder-core`,
  `coder-core-plugins`, `coder-core-skills`, `coder-image-generation-extension`,
  `coder-mcp`, `coder-tui`, `coder-web-search-extension`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | pub | Façade : déclare les sous-modules, `pub use` de l'API publique plate. |
| `provider.rs` | privé (items réexportés) | Trait `ModelProvider`, `ConfiguredModelProvider`, `ProviderCapabilities`, `ProviderAccountState`, `ProviderAccountError`, `create_model_provider`. |
| `auth.rs` | privé (deux fonctions réexportées) | Résolution de l'`AuthProvider` selon le type d'auth ; `auth_manager_for_provider` ; `AgentIdentityAuthProvider` ; `UnauthenticatedAuthProvider`. |
| `bearer_auth_provider.rs` | privé (struct réexportée) | `BearerAuthProvider` : en-têtes `Authorization: Bearer`, `ChatGPT-Account-ID`, `X-OpenAI-Fedramp`. |
| `models_endpoint.rs` | privé | `OpenAiModelsEndpoint` : impl `ModelsEndpointClient`, telémétrie OTEL/feedback. |
| `amazon_bedrock/mod.rs` | privé | `AmazonBedrockModelProvider` : impl `ModelProvider` sans auth managée. |
| `amazon_bedrock/auth.rs` | privé | Résolution de l'auth Bedrock : bearer token env ou SigV4 SDK. `BedrockMantleSigV4AuthProvider`. |
| `amazon_bedrock/catalog.rs` | privé | Catalogue statique Bedrock : deux modèles GPT remappés aux slugs Mantle avec fenêtre de contexte 272 000 tokens. |
| `amazon_bedrock/mantle.rs` | privé | URL régionales Mantle (12 régions), config `AwsAuthConfig`, résolution de région. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ProviderCapabilities` | **pub** | `provider` | Borne haute des capacités du provider : `namespace_tools`, `image_generation`, `web_search` (tous `bool`). Default = tous `true`. |
| `struct ProviderAccountState` | **pub** | `provider` | État de compte visible de l'app : `account: Option<ProviderAccount>`, `requires_openai_auth: bool`. |
| `enum ProviderAccountError` | **pub** | `provider` | Erreur de construction de l'état de compte. Variante : `MissingChatgptAccountDetails`. Impl `Display`, `Error`. |
| `type ProviderAccountResult` | **pub** | `provider` | `Result<ProviderAccountState, ProviderAccountError>`. |
| `trait ModelProvider` | **pub** | `provider` | Interface async pour un backend de modèle : `info()`, `capabilities()`, `approval_review_preferred_model()`, `supports_attestation()`, `auth_manager()`, `auth()`, `account_state()`, `api_provider()`, `runtime_base_url()`, `api_auth()`, `models_manager()`. Dérive `async_trait`. |
| `type SharedModelProvider` | **pub** | `provider` | `Arc<dyn ModelProvider>`. |
| `struct ConfiguredModelProvider` | privé | `provider` | Impl `ModelProvider` pour OpenAI-compatible : `info: ModelProviderInfo` + `auth_manager: Option<Arc<AuthManager>>`. |
| `struct AgentIdentityAuthProvider` | privé | `auth` | Impl `AuthProvider` pour l'auth AgentIdentity : construit l'en-tête `AgentAssertion` signé à chaque requête, ajoute `ChatGPT-Account-ID` et `X-OpenAI-Fedramp`. |
| `struct UnauthenticatedAuthProvider` | privé | `auth` | Impl `AuthProvider` vide : n'ajoute aucun en-tête. Pour les providers locaux/OSS sans auth. |
| `struct BearerAuthProvider` | **pub** | `bearer_auth_provider` | Impl `AuthProvider` bearer : `token: Option<String>`, `account_id: Option<String>`, `is_fedramp_account: bool`. Ajoute `Authorization: Bearer`, `ChatGPT-Account-ID`, `X-OpenAI-Fedramp`. |
| `struct OpenAiModelsEndpoint` | `pub(crate)` | `models_endpoint` | Impl `ModelsEndpointClient` : wrappeur du client `/models` avec auth, telémétrie et timeout 5 s. |
| `struct ModelsRequestTelemetry` | privé | `models_endpoint` | Impl `RequestTelemetry` : émet les événements OTEL et feedback à chaque tentative de requête `/models`. |
| `struct AmazonBedrockModelProvider` | `pub(crate)` | `amazon_bedrock/mod` | Impl `ModelProvider` pour Bedrock : `info: ModelProviderInfo` + `aws: ModelProviderAwsAuthInfo`. |
| `enum BedrockAuthMethod` | `pub(super)` | `amazon_bedrock/auth` | Méthode d'auth Bedrock sélectionnée : `EnvBearerToken { token, region }` ou `AwsSdkAuth { context }`. |
| `struct BedrockMantleSigV4AuthProvider` | privé | `amazon_bedrock/auth` | Impl `AuthProvider` async SigV4 : supprime les en-têtes snake_case avant signature, signe via `AwsAuthContext`. |

### 4.2 Fonctions et méthodes

**`provider.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `create_model_provider(provider_info, auth_manager) -> SharedModelProvider` | **pub** | Fabrique : retourne `AmazonBedrockModelProvider` si Bedrock, sinon `ConfiguredModelProvider`. |
| `ConfiguredModelProvider::new(provider_info, auth_manager) -> Self` | privé | Résout l'`auth_manager` via `auth_manager_for_provider` avant stockage. |
| `ModelProvider::info(&self) -> &ModelProviderInfo` | **pub** (trait) | Retourne les métadonnées du provider. |
| `ModelProvider::capabilities(&self) -> ProviderCapabilities` | **pub** (défaut) | Retourne `ProviderCapabilities::default()`. |
| `ModelProvider::approval_review_preferred_model(&self) -> &'static str` | **pub** (défaut) | Retourne `DEFAULT_APPROVAL_REVIEW_PREFERRED_MODEL`. |
| `ModelProvider::supports_attestation(&self) -> bool` | **pub** (défaut) | Retourne `false`. |
| `ModelProvider::auth_manager(&self) -> Option<Arc<AuthManager>>` | **pub** (trait) | Retourne le manager d'auth du provider, si présent. |
| `ModelProvider::auth(&self) -> Option<CoderAuth>` | **pub** async (trait) | Retourne l'auth courante. |
| `ModelProvider::account_state(&self) -> ProviderAccountResult` | **pub** (trait) | Retourne l'état de compte visible de l'app. |
| `ModelProvider::api_provider(&self) -> Result<Provider>` | **pub** async (défaut) | Construit le `Provider` API depuis `info` et le mode d'auth. |
| `ModelProvider::runtime_base_url(&self) -> Result<Option<String>>` | **pub** async (défaut) | Retourne l'URL de base du provider. |
| `ModelProvider::api_auth(&self) -> Result<SharedAuthProvider>` | **pub** async (défaut) | Résout l'`AuthProvider` à utiliser pour les requêtes. |
| `ModelProvider::models_manager(&self, coder_home, config_model_catalog) -> SharedModelsManager` | **pub** (trait) | Crée le gestionnaire de modèles approprié. |
| `ProviderAccountError::fmt(&self, f) -> fmt::Result` | pub (Display) | Formate le message d'erreur. |

**`auth.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `auth_provider_from_auth(auth: &CoderAuth) -> SharedAuthProvider` | **pub** | Mappe un `CoderAuth` vers le bon `AuthProvider` : `AgentIdentityAuthProvider` ou `BearerAuthProvider`. |
| `unauthenticated_auth_provider() -> SharedAuthProvider` | **pub** | Retourne un `UnauthenticatedAuthProvider`. |
| `auth_manager_for_provider(auth_manager, provider) -> Option<Arc<AuthManager>>` | `pub(crate)` | Si le provider a une auth par commande, crée un `AuthManager::external_bearer_only` ; sinon retourne le manager fourni. |
| `resolve_provider_auth(auth, provider) -> Result<SharedAuthProvider>` | `pub(crate)` | Résout l'auth : priorité bearer (env key / experimental token) → auth Coder → non authentifié. |
| `bearer_auth_for_provider(provider) -> Result<Option<BearerAuthProvider>>` | privé | Construit un `BearerAuthProvider` depuis la clé API ou le token experimental du provider. |
| `AgentIdentityAuthProvider::add_auth_headers(&self, headers)` | privé (trait) | Signe et insère `Authorization: AgentAssertion ...`, `ChatGPT-Account-ID`, `X-OpenAI-Fedramp`. |
| `UnauthenticatedAuthProvider::add_auth_headers(&self, _headers)` | privé (trait) | Ne fait rien. |

**`bearer_auth_provider.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `BearerAuthProvider::new(token: String) -> Self` | **pub** | Construit avec token uniquement. |
| `BearerAuthProvider::for_test(token, account_id) -> Self` | **pub** | Constructeur de test avec token et account_id optionnels. |
| `BearerAuthProvider::add_auth_headers(&self, headers)` | pub (trait) | Insère `Authorization: Bearer <token>`, `ChatGPT-Account-ID`, `X-OpenAI-Fedramp` si présents. |

**`models_endpoint.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `OpenAiModelsEndpoint::new(provider_info, auth_manager) -> Self` | `pub(crate)` | Constructeur. |
| `OpenAiModelsEndpoint::auth(&self) -> Option<CoderAuth>` | privé async | Délègue à l'`auth_manager`. |
| `OpenAiModelsEndpoint::auth_env(&self) -> AuthEnvTelemetry` | privé | Collecte la telémétrie des variables d'env auth. |
| `ModelsEndpointClient::has_command_auth(&self) -> bool` | pub (trait) | Délègue à `provider_info.has_command_auth()`. |
| `ModelsEndpointClient::uses_coder_backend(&self) -> bool` | pub async (trait) | Vrai si l'auth courante utilise le backend Coder. |
| `ModelsEndpointClient::list_models(&self, client_version) -> CoreResult<(Vec<ModelInfo>, Option<String>)>` | pub async (trait) | Appelle `GET /models` avec timeout 5 s, auth et telémétrie complète. |
| `ModelsRequestTelemetry::on_request(&self, attempt, status, error, duration)` | privé (trait) | Émet deux événements tracing OTEL (`log_only` + `trace_safe`) et un événement feedback. |

**`amazon_bedrock/mod.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `AmazonBedrockModelProvider::new(provider_info) -> Self` | `pub(crate)` | Extrait `aws` depuis `provider_info` (défaut si absent). |
| `AmazonBedrockModelProvider::info(&self) -> &ModelProviderInfo` | pub (trait) | Retourne `&self.info`. |
| `AmazonBedrockModelProvider::capabilities(&self) -> ProviderCapabilities` | pub (trait) | `namespace_tools: true`, `image_generation: false`, `web_search: false`. |
| `AmazonBedrockModelProvider::approval_review_preferred_model(&self) -> &'static str` | pub (trait) | Retourne `AMAZON_BEDROCK_GPT_5_4_MODEL_ID`. |
| `AmazonBedrockModelProvider::auth_manager(&self) -> Option<Arc<AuthManager>>` | pub (trait) | Retourne toujours `None`. |
| `AmazonBedrockModelProvider::auth(&self) -> Option<CoderAuth>` | pub async (trait) | Retourne toujours `None`. |
| `AmazonBedrockModelProvider::account_state(&self) -> ProviderAccountResult` | pub (trait) | Retourne `ProviderAccount::AmazonBedrock`, `requires_openai_auth: false`. |
| `AmazonBedrockModelProvider::api_provider(&self) -> Result<Provider>` | pub async (trait) | Résout l'URL Mantle régionale et construit le `Provider`. |
| `AmazonBedrockModelProvider::runtime_base_url(&self) -> Result<Option<String>>` | pub async (trait) | Retourne l'URL Mantle régionale. |
| `AmazonBedrockModelProvider::api_auth(&self) -> Result<SharedAuthProvider>` | pub async (trait) | Délègue à `amazon_bedrock::auth::resolve_provider_auth`. |
| `AmazonBedrockModelProvider::models_manager(&self, _coder_home, config_model_catalog) -> SharedModelsManager` | pub (trait) | Retourne un `StaticModelsManager` avec le catalogue statique (ou configuré + `with_default_only_service_tier`). |

**`amazon_bedrock/auth.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `resolve_auth_method(aws) -> Result<BedrockAuthMethod>` | `pub(super)` async | Sélectionne la méthode d'auth : bearer env ou SDK SigV4. |
| `resolve_provider_auth(aws) -> Result<SharedAuthProvider>` | `pub(super)` async | Construit l'`AuthProvider` depuis la méthode sélectionnée. |
| `non_empty_env_var_from(name, env_var) -> Option<String>` | privé | Lit une variable d'env non vide via une fonction injectable (testable). |
| `bearer_token_region(aws, env_var) -> Result<String>` | privé | Résout la région : config → `AWS_REGION` → `AWS_DEFAULT_REGION`. |
| `aws_auth_error_to_coder_error(error) -> CoderErr` | privé | Mappe `AwsAuthError` en `CoderErr::Fatal`. |
| `aws_auth_error_to_auth_error(error) -> AuthError` | privé | Mappe `AwsAuthError` en `AuthError::Transient` ou `AuthError::Build`. |
| `remove_headers_not_preserved_by_bedrock_mantle(headers)` | privé | Supprime les en-têtes dont le nom contient `_` (snake_case) avant signature SigV4. |
| `BedrockMantleSigV4AuthProvider::new(context) -> Self` | privé | Constructeur. |
| `BedrockMantleSigV4AuthProvider::add_auth_headers(&self, _headers)` | privé async (trait) | Ne fait rien (la signature se fait dans `apply_auth`). |
| `BedrockMantleSigV4AuthProvider::apply_auth(&self, request) -> Result<Request, AuthError>` | privé async (trait) | Prépare le corps, supprime les en-têtes snake_case, signe via SigV4. |

**`amazon_bedrock/catalog.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `static_model_catalog() -> ModelsResponse` | `pub(crate)` | Retourne le catalogue statique Bedrock (GPT-5.5 + GPT-5.4 avec slugs Mantle). |
| `with_default_only_service_tier(catalog) -> ModelsResponse` | `pub(crate)` | Vide `additional_speed_tiers`, `service_tiers` et `default_service_tier` sur tous les modèles. |
| `gpt_5_bedrock_model(openai_slug, bedrock_slug, priority) -> ModelInfo` | privé | Prend le modèle du catalogue groupé, remplace le slug et la fenêtre de contexte (272 000). |
| `bundled_openai_model(slug) -> ModelInfo` | privé | Cherche un modèle dans `bundled_models_response()` par slug, panique si absent. |

**`amazon_bedrock/mantle.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `aws_auth_config(aws) -> AwsAuthConfig` | `pub(super)` | Construit `AwsAuthConfig` avec service `"bedrock-mantle"`. |
| `region_from_config(aws) -> Option<String>` | `pub(super)` | Extrait la région configurée (trim + filtre vide). |
| `base_url(region) -> Result<String>` | `pub(super)` | Construit l'URL Mantle régionale ou retourne `CoderErr::Fatal` si région non supportée. |
| `runtime_base_url(aws) -> Result<String>` | `pub(super)` async | Résout la région via `resolve_auth_method` et appelle `base_url`. |
| `resolve_region(aws) -> Result<String>` | privé async | Extrait la région depuis `BedrockAuthMethod`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DEFAULT_APPROVAL_REVIEW_PREFERRED_MODEL` | **pub** `const &str` | `provider` | `"codex-auto-review"` — modèle par défaut pour la revue d'approbation automatique. |
| `MODELS_REFRESH_TIMEOUT` | privé `const Duration` | `models_endpoint` | `Duration::from_secs(5)` — timeout du rafraîchissement de la liste de modèles. |
| `MODELS_ENDPOINT` | privé `const &str` | `models_endpoint` | `"/models"` — chemin de l'endpoint, utilisé dans la télémétrie. |
| `AWS_BEARER_TOKEN_BEDROCK_ENV_VAR` | privé `const &str` | `amazon_bedrock/auth` | `"AWS_BEARER_TOKEN_BEDROCK"` — variable d'env pour le token bearer Bedrock. |
| `AWS_REGION_ENV_VAR` | privé `const &str` | `amazon_bedrock/auth` | `"AWS_REGION"`. |
| `AWS_DEFAULT_REGION_ENV_VAR` | privé `const &str` | `amazon_bedrock/auth` | `"AWS_DEFAULT_REGION"`. |
| `GPT_5_BEDROCK_CONTEXT_WINDOW` | privé `const i64` | `amazon_bedrock/catalog` | `272_000` — fenêtre de contexte des modèles GPT sur Bedrock. |
| `GPT_5_5_OPENAI_MODEL_ID` | privé `const &str` | `amazon_bedrock/catalog` | `"gpt-5.5"` — slug du catalogue OpenAI groupé. |
| `GPT_5_4_OPENAI_MODEL_ID` | privé `const &str` | `amazon_bedrock/catalog` | `"gpt-5.4"` — slug du catalogue OpenAI groupé. |
| `BEDROCK_MANTLE_SERVICE_NAME` | privé `const &str` | `amazon_bedrock/mantle` | `"bedrock-mantle"` — nom de service AWS pour la signature SigV4. |
| `BEDROCK_MANTLE_SUPPORTED_REGIONS` | privé `const [&str; 12]` | `amazon_bedrock/mantle` | 12 régions AWS supportées par Mantle (us-east-1/2, us-west-2, ap-*, eu-*, sa-east-1). |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `auth_provider_from_auth` | `auth::auth_provider_from_auth` |
| `unauthenticated_auth_provider` | `auth::unauthenticated_auth_provider` |
| `BearerAuthProvider` | `bearer_auth_provider::BearerAuthProvider` |
| `CoreAuthProvider` | `bearer_auth_provider::BearerAuthProvider` (alias) |
| `ProviderAccount` | `coder_protocol::account::ProviderAccount` |
| `ModelProvider` | `provider::ModelProvider` |
| `ProviderAccountError` | `provider::ProviderAccountError` |
| `ProviderAccountResult` | `provider::ProviderAccountResult` |
| `ProviderAccountState` | `provider::ProviderAccountState` |
| `ProviderCapabilities` | `provider::ProviderCapabilities` |
| `SharedModelProvider` | `provider::SharedModelProvider` |
| `create_model_provider` | `provider::create_model_provider` |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_model_provider"]
        LIB["lib.rs (façade pub use)"]

        subgraph provmod["provider.rs"]
            TRAIT["trait ModelProvider"]
            CONFIGURED["ConfiguredModelProvider"]
            FACTORY["create_model_provider()"]
            CAPS["ProviderCapabilities\nProviderAccountState\nProviderAccountError"]
            FACTORY --> CONFIGURED
            CONFIGURED -->|"impl"| TRAIT
        end

        subgraph authmod["auth.rs"]
            AIAP["AgentIdentityAuthProvider"]
            UNAUTH["UnauthenticatedAuthProvider"]
            BEARER_FN["auth_provider_from_auth()\nunauthenticated_auth_provider()\nauth_manager_for_provider()\nresolve_provider_auth()"]
        end

        subgraph bearermod["bearer_auth_provider.rs"]
            BEARER["BearerAuthProvider\n(Authorization: Bearer\nChatGPT-Account-ID\nX-OpenAI-Fedramp)"]
        end

        subgraph modelsmod["models_endpoint.rs"]
            ENDPOINT["OpenAiModelsEndpoint\n(ModelsEndpointClient)"]
            TELEMETRY["ModelsRequestTelemetry\n(RequestTelemetry)"]
            ENDPOINT --> TELEMETRY
        end

        subgraph bedrock["amazon_bedrock/"]
            BPROV["AmazonBedrockModelProvider\n(ModelProvider)"]
            BAUTH["resolve_auth_method()\nresolve_provider_auth()\nBedrockMantleSigV4AuthProvider"]
            BCATALOG["static_model_catalog()\nwith_default_only_service_tier()"]
            BMANTLE["base_url()\nruntime_base_url()\naws_auth_config()"]
            BPROV --> BAUTH
            BPROV --> BCATALOG
            BPROV --> BMANTLE
        end

        LIB --> FACTORY
        LIB --> BEARER_FN
        LIB --> BEARER
        FACTORY --> BPROV
        CONFIGURED --> ENDPOINT
        CONFIGURED --> BEARER_FN
        BEARER_FN --> AIAP
        BEARER_FN --> UNAUTH
        BEARER_FN --> BEARER
    end

    AGENTID["coder-agent-identity\nauthorization_header_for_agent_task"]
    LOGIN["coder-login\nAuthManager · CoderAuth"]
    AWSAUTH["coder-aws-auth\nAwsAuthContext · SigV4"]

    AIAP -.->|"utilise"| AGENTID
    BEARER_FN -.->|"utilise"| LOGIN
    ENDPOINT -.->|"utilise"| LOGIN
    BAUTH -.->|"utilise"| AWSAUTH
```

---

## 6. Diagramme de flux (résolution de l'auth par requête)

```mermaid
flowchart TD
    A["resolve_provider_auth(auth: Option&lt;&CoderAuth&gt;, provider: &ModelProviderInfo)"] --> B{"provider.api_key() présente\n(env key) ?"}
    B -->|oui| Z1["BearerAuthProvider::new(api_key)"]
    B -->|non| C{"provider.experimental_bearer_token\nprésent ?"}
    C -->|oui| Z2["BearerAuthProvider::new(token)"]
    C -->|non| D{"auth fournie ?"}
    D -->|non| Z3["unauthenticated_auth_provider()"]
    D -->|oui| E{"Variante de CoderAuth ?"}
    E -->|AgentIdentity| Z4["AgentIdentityAuthProvider\n→ en-tête AgentAssertion signé\n+ ChatGPT-Account-ID\n+ X-OpenAI-Fedramp (si FedRAMP)"]
    E -->|"ApiKey / Chatgpt / ChatgptAuthTokens"| Z5["BearerAuthProvider\n{ token: get_token(), account_id, is_fedramp_account }"]
```

---

## 7. Diagramme de séquence (requête `/models` avec telémétrie)

```mermaid
sequenceDiagram
    participant Manager as "OpenAiModelsManager"
    participant Endpoint as "OpenAiModelsEndpoint"
    participant Auth as "resolve_provider_auth"
    participant Client as "ModelsClient"
    participant Transport as "ReqwestTransport"
    participant Telemetry as "ModelsRequestTelemetry"
    participant OTEL as "coder-otel / coder-feedback"

    Manager->>Endpoint: list_models(client_version)
    Endpoint->>Endpoint: auth().await → Option<CoderAuth>
    Endpoint->>Auth: resolve_provider_auth(auth, &provider_info)
    Auth-->>Endpoint: SharedAuthProvider
    Endpoint->>Endpoint: build ModelsRequestTelemetry
    Endpoint->>Client: ModelsClient::new(transport, api_provider, api_auth).with_telemetry(...)
    Endpoint->>Client: timeout(5s, client.list_models(version, HeaderMap::new()))
    Client->>Transport: GET /models (avec en-têtes auth)
    Transport-->>Client: Response / TransportError
    Client->>Telemetry: on_request(attempt, status, error, duration)
    Telemetry->>OTEL: tracing::event! coder.api_request (log_only)
    Telemetry->>OTEL: tracing::event! coder.api_request (trace_safe)
    Telemetry->>OTEL: emit_feedback_request_tags_with_auth_env(...)
    Client-->>Endpoint: Result<(Vec<ModelInfo>, Option<String>)>
    alt timeout
        Endpoint-->>Manager: Err(CoderErr::Timeout)
    else succès
        Endpoint-->>Manager: Ok((models, next_url))
    end
```

---

## 8. Points d'attention

- **`BearerAuthProvider` est réexporté sous deux noms** : `BearerAuthProvider`
  et `CoreAuthProvider` (alias). L'alias est présent pour compatibilité avec
  les appelants qui utilisent le nom générique `CoreAuthProvider`. Ils sont
  strictement identiques.

- **Suppression des en-têtes snake_case avant SigV4** :
  `remove_headers_not_preserved_by_bedrock_mantle` supprime tous les en-têtes
  dont le nom contient `_`, car le front-door Mantle ne les préserve pas avant
  la vérification SigV4. Cela touche `session_id`, `thread_id`, etc. Tout
  nouvel en-tête Coder utilisant un underscore sera silencieusement supprimé
  sur Bedrock — un risque à surveiller lors des évolutions de protocole.

- **Catalogue Bedrock statique remplace les slugs OpenAI** : `static_model_catalog`
  produit des `ModelInfo` avec les slugs Mantle (`openai.gpt-5.5`,
  `openai.gpt-5.4`) en repartant du catalogue groupé (`bundled_models_response`).
  Si un modèle disparaît du catalogue groupé, `bundled_openai_model` panique à
  l'exécution. Toute suppression de `gpt-5.5` ou `gpt-5.4` du bundle casse
  Bedrock.

- **`with_default_only_service_tier` est appliqué systématiquement** : même
  quand un catalogue externe est fourni via `config_model_catalog`, les tiers
  de service sont effacés. Amazon Bedrock ne supporte que le tier implicite
  "default". Les clients qui configurent des tiers via `config_model_catalog`
  les verront silencieusement ignorés.

- **Priorité de l'auth Bedrock** : `AWS_BEARER_TOKEN_BEDROCK` prend la
  priorité absolue sur le SDK AWS. Si la variable est définie mais vide, la
  logique bascule sur le SDK (filtre `!value.is_empty()`). La région est alors
  résolue dans l'ordre : config → `AWS_REGION` → `AWS_DEFAULT_REGION`. Une
  région manquante produit un `CoderErr::Fatal` non récupérable.

- **`ConfiguredModelProvider` ignore le `auth_manager` passé si le provider
  a une auth par commande** : `auth_manager_for_provider` crée un
  `AuthManager::external_bearer_only` indépendant, remplaçant complètement
  le manager transmis. Le manager parent n'est donc jamais utilisé pour les
  providers avec `auth.command`.

- **`AgentIdentityAuthProvider` signe à chaque appel** : l'en-tête
  `Authorization: AgentAssertion` est calculé dans `add_auth_headers` à chaque
  requête (horodatage courant + signature Ed25519). Si la signature échoue
  (clé PKCS#8 corrompue), l'en-tête est silencieusement omis — la requête part
  sans auth et échouera en 401.

- **Telémétrie `/models` en double canal** : `ModelsRequestTelemetry` émet
  l'événement `coder.api_request` deux fois : vers `coder_otel.log_only`
  (données complètes côté logs) et vers `coder_otel.trace_safe` (données
  sûres pour le tracing distribué). Les deux cibles ont exactement les mêmes
  champs — toute évolution doit être synchronisée dans les deux blocs
  `tracing::event!`.
