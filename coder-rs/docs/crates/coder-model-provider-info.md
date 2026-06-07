# coder-model-provider-info

> Registre des fournisseurs de modèles supportés par Coder : définit la
> structure `ModelProviderInfo`, les fournisseurs intégrés (Ailiance/OpenAI,
> Amazon Bedrock, Ollama, LM Studio) et les fonctions de construction/fusion
> du catalogue de fournisseurs.

| | |
|---|---|
| **Couche** | 6 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-model-provider-info` centralise toute la connaissance statique et
configurable sur les fournisseurs de modèles compatibles OpenAI.  Elle sert de
**source de vérité** pour :

- La **définition structurée** d'un fournisseur (`ModelProviderInfo`) : URL de
  base, clé d'API, en-têtes HTTP, auth AWS SigV4 ou commande externe, options
  de reconnexion et de timeout.
- Le **catalogue intégré** compilé dans le binaire : providers `ailiance`,
  `amazon-bedrock`, `ollama`, `lmstudio` avec leurs valeurs par défaut.
- La **fusion** des fournisseurs configurés dans `config.toml` avec les
  fournisseurs intégrés.
- La **conversion** vers le type `coder_api::Provider` consommé par la couche
  réseau.

**Frontières** : la crate ne fait aucune I/O réseau ni lecture de fichier — elle
ne lit pas `config.toml` elle-même. Elle ne contient pas la logique de sélection
du modèle ni la gestion du cycle de vie des sessions.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-api` — types `Provider`, `RetryConfig`, `is_azure_responses_provider`
  - `coder-app-server-protocol` — `AuthMode`
  - `coder-protocol` — `ModelProviderAuthInfo`, `CoderErr`, `EnvVarError`
  - `coder-utils-absolute-path` (dev uniquement — tests de désérialisation `auth.cwd`)
- **Dépendances externes notables** :
  - `http` — `HeaderMap`, `HeaderName`, `HeaderValue`
  - `schemars` — dérivation `JsonSchema` pour la génération de schéma JSON/TOML
  - `serde` — sérialisation/désérialisation (`Serialize`, `Deserialize`)
  - `toml` (dev) — tests de désérialisation de la configuration
  - `maplit` (dev) — macros de construction de `HashMap` dans les tests
- **Crates dépendantes** :
  `coder-app-server`, `coder-config`, `coder-core`, `coder-core-api`,
  `coder-exec`, `coder-image-generation-extension`, `coder-lmstudio`,
  `coder-login`, `coder-model-provider`, `coder-ollama`, `coder-tui`,
  `coder-utils-oss`, `coder-utils-sandbox-summary`, `coder-web-search-extension`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Contient l'intégralité de la crate : types, constantes, impls, fonctions de catalogue et tests. |
| `model_provider_info_tests` | privé (`#[path = ...]`) | Tests unitaires de désérialisation TOML, de validation, de construction et de fusion des fournisseurs. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum WireApi` | **pub** | racine | Protocole filaire utilisé par le fournisseur. Variante unique active : `Responses` (API `/v1/responses`). La variante `chat` est rejetée à la désérialisation avec un message d'erreur explicite. |
| `impl fmt::Display for WireApi` | pub | racine | Affiche `"responses"`. |
| `impl Deserialize for WireApi` | pub | racine | Accepte `"responses"`, rejette `"chat"` avec `CHAT_WIRE_API_REMOVED_ERROR`, erreur pour toute autre valeur. |
| `struct ModelProviderInfo` | **pub** | racine | Configuration complète d'un fournisseur de modèle : URL, auth, en-têtes, retry, timeouts, flags. Dérive `Default`, `Serialize`, `Deserialize`, `JsonSchema`, `PartialEq`. |
| `struct ModelProviderAwsAuthInfo` | **pub** | racine | Configuration AWS SigV4 (profil et région optionnels). Dérive `Serialize`, `Deserialize`, `JsonSchema`, `PartialEq`, `Eq`. |
| `impl ModelProviderInfo` | pub | racine | Méthodes de construction, validation, conversion et accès aux valeurs effectives. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `ModelProviderInfo::validate(&self) -> Result<(), String>` | **pub** | racine | Vérifie les combinaisons d'auth invalides (aws + websockets, aws + env_key/bearer/auth, auth + env_key/bearer/requires_openai_auth). |
| `ModelProviderInfo::build_header_map(&self) -> CoderResult<HeaderMap>` | privé | racine | Construit un `HeaderMap` en fusionnant `http_headers` (statiques) et `env_http_headers` (résolus depuis l'environnement). Ignore silencieusement les noms ou valeurs d'en-tête invalides. |
| `ModelProviderInfo::to_api_provider(&self, auth_mode: Option<AuthMode>) -> CoderResult<ApiProvider>` | **pub** | racine | Convertit en `coder_api::Provider` consommable par la couche réseau. Choisit `AILIANCE_CODER_BASE_URL` pour les modes ChatGPT/AgentIdentity, sinon `https://api.openai.com/v1`. |
| `ModelProviderInfo::api_key(&self) -> CoderResult<Option<String>>` | **pub** | racine | Lit la clé d'API depuis la variable d'environnement `env_key`. Retourne `Err(CoderErr::EnvVar)` si la variable est absente ou vide, `Ok(None)` si `env_key` n'est pas configuré. |
| `ModelProviderInfo::request_max_retries(&self) -> u64` | **pub** | racine | Retourne `request_max_retries` configuré (plafonné à 100) ou `DEFAULT_REQUEST_MAX_RETRIES` (4). |
| `ModelProviderInfo::stream_max_retries(&self) -> u64` | **pub** | racine | Retourne `stream_max_retries` configuré (plafonné à 100) ou `DEFAULT_STREAM_MAX_RETRIES` (5). |
| `ModelProviderInfo::stream_idle_timeout(&self) -> Duration` | **pub** | racine | Retourne `stream_idle_timeout_ms` en `Duration` ou `DEFAULT_STREAM_IDLE_TIMEOUT_MS` (300 000 ms). |
| `ModelProviderInfo::websocket_connect_timeout(&self) -> Duration` | **pub** | racine | Retourne `websocket_connect_timeout_ms` en `Duration` ou `DEFAULT_WEBSOCKET_CONNECT_TIMEOUT_MS` (15 000 ms). |
| `ModelProviderInfo::create_openai_provider(base_url: Option<String>) -> ModelProviderInfo` | **pub** | racine | Construit le fournisseur Ailiance/OpenAI intégré avec les en-têtes `version`, `OpenAI-Organization`, `OpenAI-Project`, `supports_websockets=true`, `requires_openai_auth=false`. |
| `ModelProviderInfo::create_amazon_bedrock_provider(aws: Option<ModelProviderAwsAuthInfo>) -> ModelProviderInfo` | **pub** | racine | Construit le fournisseur Amazon Bedrock intégré avec l'en-tête `x-amzn-mantle-client-agent`, `supports_websockets=false`. |
| `ModelProviderInfo::is_openai(&self) -> bool` | **pub** | racine | Vrai si `name == "Ailiance"`. |
| `ModelProviderInfo::is_amazon_bedrock(&self) -> bool` | **pub** | racine | Vrai si `name == "Amazon Bedrock"`. |
| `ModelProviderInfo::supports_remote_compaction(&self) -> bool` | **pub** | racine | Vrai si le fournisseur est OpenAI ou Azure Responses (via `is_azure_responses_provider`). |
| `ModelProviderInfo::has_command_auth(&self) -> bool` | **pub** | racine | Vrai si `auth` (commande externe) est configuré. |
| `built_in_model_providers(openai_base_url: Option<String>) -> HashMap<String, ModelProviderInfo>` | **pub** | racine | Retourne le catalogue intégré : `ailiance`, `amazon-bedrock`, `ollama`, `lmstudio`. |
| `merge_configured_model_providers(model_providers: HashMap<...>, configured_model_providers: HashMap<...>) -> Result<HashMap<...>, String>` | **pub** | racine | Fusionne les fournisseurs configurés dans les intégrés. `amazon-bedrock` n'accepte que `aws.profile`/`aws.region`. Les nouveaux fournisseurs sont ajoutés, les existants ne sont pas écrasés. |
| `create_oss_provider(default_provider_port: u16, wire_api: WireApi) -> ModelProviderInfo` | **pub** | racine | Construit un fournisseur OSS (ollama/lmstudio) en lisant `AILIANCE_CODER_OSS_PORT` et `AILIANCE_CODER_OSS_BASE_URL` depuis l'environnement. |
| `create_oss_provider_with_base_url(base_url: &str, wire_api: WireApi) -> ModelProviderInfo` | **pub** | racine | Construit un fournisseur OSS avec une URL de base explicite (nom `"gpt-oss"`). |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DEFAULT_STREAM_IDLE_TIMEOUT_MS` | privé `const u64` | racine | `300_000` — timeout d'inactivité streaming par défaut (5 min). |
| `DEFAULT_STREAM_MAX_RETRIES` | privé `const u64` | racine | `5` — reconnexions streaming par défaut. |
| `DEFAULT_REQUEST_MAX_RETRIES` | privé `const u64` | racine | `4` — tentatives de requête HTTP par défaut. |
| `DEFAULT_WEBSOCKET_CONNECT_TIMEOUT_MS` | **pub** `const u64` | racine | `15_000` — timeout de connexion WebSocket par défaut (15 s). |
| `MAX_STREAM_MAX_RETRIES` | privé `const u64` | racine | `100` — plafond dur des reconnexions streaming configurables. |
| `MAX_REQUEST_MAX_RETRIES` | privé `const u64` | racine | `100` — plafond dur des tentatives de requête configurables. |
| `OPENAI_PROVIDER_NAME` | privé `const &str` | racine | `"Ailiance"` — nom d'affichage du fournisseur OpenAI/Ailiance. |
| `OPENAI_PROVIDER_ID` | **pub** `const &str` | racine | `"ailiance"` — identifiant de catalogue du fournisseur OpenAI/Ailiance. |
| `AILIANCE_CODER_BASE_URL` | **pub** `const &str` | racine | `"https://chatgpt.com/backend-api/coder"` — URL ChatGPT pour les modes auth ChatGPT/AgentIdentity. |
| `AMAZON_BEDROCK_PROVIDER_NAME` | privé `const &str` | racine | `"Amazon Bedrock"`. |
| `AMAZON_BEDROCK_PROVIDER_ID` | **pub** `const &str` | racine | `"amazon-bedrock"`. |
| `AMAZON_BEDROCK_GPT_5_5_MODEL_ID` | **pub** `const &str` | racine | `"openai.gpt-5.5"`. |
| `AMAZON_BEDROCK_GPT_5_4_MODEL_ID` | **pub** `const &str` | racine | `"openai.gpt-5.4"`. |
| `AMAZON_BEDROCK_DEFAULT_BASE_URL` | **pub** `const &str` | racine | `"https://bedrock-mantle.us-east-1.api.aws/openai/v1"`. |
| `AMAZON_BEDROCK_MANTLE_CLIENT_AGENT_HEADER` | privé `const &str` | racine | `"x-amzn-mantle-client-agent"`. |
| `AMAZON_BEDROCK_MANTLE_CLIENT_AGENT_VALUE` | privé `const &str` | racine | `"coder"`. |
| `CHAT_WIRE_API_REMOVED_ERROR` | privé `const &str` | racine | Message d'erreur affiché quand `wire_api = "chat"` est détecté à la désérialisation. |
| `LEGACY_OLLAMA_CHAT_PROVIDER_ID` | **pub** `const &str` | racine | `"ollama-chat"` — ancien identifiant supprimé. |
| `OLLAMA_CHAT_PROVIDER_REMOVED_ERROR` | **pub** `const &str` | racine | Message d'erreur pour `ollama-chat`. |
| `DEFAULT_LMSTUDIO_PORT` | **pub** `const u16` | racine | `1234`. |
| `DEFAULT_OLLAMA_PORT` | **pub** `const u16` | racine | `11434`. |
| `LMSTUDIO_OSS_PROVIDER_ID` | **pub** `const &str` | racine | `"lmstudio"`. |
| `OLLAMA_OSS_PROVIDER_ID` | **pub** `const &str` | racine | `"ollama"`. |

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` : tous les symboles publics sont définis directement dans `lib.rs`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_model_provider_info (lib.rs)"]
        MPI["ModelProviderInfo"]
        AWS["ModelProviderAwsAuthInfo"]
        WIRE["WireApi"]
        BLTNS["built_in_model_providers()"]
        MERGE["merge_configured_model_providers()"]
        OSS["create_oss_provider()"]
        MPI --> AWS
        MPI --> WIRE
        BLTNS --> MPI
        MERGE --> MPI
        OSS --> MPI
    end

    crate -->|"Provider, RetryConfig"| CAPI["coder-api"]
    crate -->|"AuthMode"| CASP["coder-app-server-protocol"]
    crate -->|"ModelProviderAuthInfo, CoderErr"| CPROT["coder-protocol"]
    crate -.->|"HeaderMap"| HTTP["http"]
    crate -.->|"JsonSchema"| SCHEMARS["schemars"]
```

## 6. Diagramme de flux (construction d'un ApiProvider)

```mermaid
flowchart TD
    A["to_api_provider(auth_mode)"] --> B{"auth_mode ChatGPT\nou AgentIdentity ?"}
    B -->|oui| C["base_url = AILIANCE_CODER_BASE_URL"]
    B -->|non| D["base_url = config ou https://api.openai.com/v1"]
    C --> E["build_header_map()"]
    D --> E
    E --> F{"http_headers\npresents ?"}
    F -->|oui| G["Insere headers statiques"]
    F -->|non| H["Passe"]
    G --> I{"env_http_headers\npresents ?"}
    H --> I
    I -->|oui| J["Resout vars env, insere si non vide"]
    I -->|non| K["Passe"]
    J --> L["Construit ApiRetryConfig\nmax_attempts, base_delay=200ms"]
    K --> L
    L --> M["Retourne ApiProvider"]
```

## 7. Diagramme de séquence (fusion du catalogue de fournisseurs)

```mermaid
sequenceDiagram
    participant Config as coder-config
    participant F as built_in_model_providers
    participant M as merge_configured_model_providers
    participant Cat as Catalogue final

    Config->>F: built_in_model_providers(openai_base_url)
    F-->>Config: HashMap ailiance, amazon-bedrock, ollama, lmstudio
    Config->>M: merge(built_ins, configured_providers)
    loop pour chaque fournisseur configuré
        alt key == amazon-bedrock
            M->>M: Valide champs = default (hors aws)
            M->>M: Fusionne aws.profile et aws.region
        else nouveau fournisseur
            M->>Cat: entry(key).or_insert(provider)
        end
    end
    M-->>Config: Ok(catalogue fusionné) ou Err(message)
```

## 8. Points d'attention

- **Fork `ailiance_coder`** : la constante `OPENAI_PROVIDER_NAME` vaut `"Ailiance"`
  (et non `"OpenAI"`), `OPENAI_PROVIDER_ID` vaut `"ailiance"`, et
  `requires_openai_auth` est à `false` par défaut — comportement inversé par
  rapport au dépôt OpenAI d'origine. Des commentaires `// Fork ailiance_coder`
  dans les tests le documentent explicitement.
- **`wire_api = "chat"` retiré** : la désérialisation rejette activement cette
  valeur avec `CHAT_WIRE_API_REMOVED_ERROR`. La crate ne propose qu'une seule
  variante fonctionnelle (`Responses`), mais l'enum reste non-exhaustif pour les
  extensions futures.
- **`build_header_map` ignore silencieusement les en-têtes invalides** : si un
  nom ou une valeur d'en-tête configuré est mal formé, il est simplement omis
  sans erreur. Cela peut masquer des fautes de configuration.
- **`create_oss_provider` lit l'environnement à l'appel** : les variables
  `AILIANCE_CODER_OSS_PORT` et `AILIANCE_CODER_OSS_BASE_URL` sont lues au
  moment de la construction du catalogue, pas à chaque requête.
- **`merge_configured_model_providers` ne remplace pas les fournisseurs
  existants** (sauf Bedrock) : `entry(key).or_insert(provider)` signifie qu'un
  fournisseur configuré avec le même identifiant qu'un intégré sera ignoré.
- **Aucun `unsafe`** ; aucun `unwrap` / `expect` dans le code de production.
  Les `unwrap` dans les tests sont volontaires et couverts par les assertions.
- **`AMAZON_BEDROCK_GPT_5_5_MODEL_ID` et `AMAZON_BEDROCK_GPT_5_4_MODEL_ID`**
  sont exportées mais non utilisées dans cette crate — elles servent de
  constantes de référence partagées pour les crates dépendantes.
