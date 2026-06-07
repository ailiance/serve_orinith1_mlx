# coder-login

> Gère l'authentification complète du CLI Coder : connexion OAuth PKCE via
> navigateur, device-code, clé API, access-token AgentIdentity, stockage
> persistant/éphémère des credentials, rafraîchissement proactif des tokens
> et révocation lors de la déconnexion.

| | |
|---|---|
| **Couche** | 9 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-login` est la couche d'authentification du CLI. Elle couvre cinq
responsabilités distinctes :

1. **Connexion interactive OAuth 2.0 PKCE** (`server.rs`) : serveur HTTP local
   (`tiny_http`, ports 1455/1457) recevant le callback OAuth, échangeant le
   code d'autorisation contre des tokens, persistant les credentials et
   révoquant les tokens précédents.

2. **Connexion par device-code** (`device_code_auth.rs`) : variante sans
   navigateur (flux `deviceauth/usercode` + polling `deviceauth/token`).

3. **Gestion du cycle de vie des credentials** (`auth/manager.rs`) : singleton
   `AuthManager` protégé par `RwLock`, rechargement depuis le disque,
   rafraîchissement proactif des tokens ChatGPT via `refresh_token`,
   récupération sur erreur 401 via `UnauthorizedRecovery` (machine à états).

4. **Stockage multi-backend** (`auth/storage.rs`) : quatre implémentations de
   `AuthStorageBackend` — fichier, trousseau de clés système (`keyring`),
   mode automatique (keyring avec repli fichier) et éphémère (mémoire globale).

5. **Client HTTP par défaut** (`auth/default_client.rs`) : construction du
   `reqwest::Client` avec `User-Agent`, en-tête `originator`, politique de
   proxy sandbox et CA personnalisée.

**Ce que la crate ne fait pas** : elle ne construit pas les requêtes vers les
modèles IA, ne gère pas les sessions SSH, ne définit pas les types de protocole
(délégués à `coder-protocol`), et ne valide pas la cryptographie des clés
agents (délégué à `coder-agent-identity`).

---

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-agent-identity` — génération de clés, signature d'assertions,
    décodage/vérification de JWT d'identité, enregistrement de tâches.
  - `coder-protocol` — types `SessionSource`, `PlanType`, `RefreshTokenFailedError`,
    `ForcedLoginMethod`, `ModelProviderAuthInfo`.
  - `coder-app-server-protocol` — enum `AuthMode` (ApiKey, Chatgpt,
    ChatgptAuthTokens, AgentIdentity).
  - `coder-client` — `CoderHttpClient`, `build_reqwest_client_with_custom_ca`,
    `BuildCustomCaTransportError`.
  - `coder-config` — `AuthCredentialsStoreMode`, `ResidencyRequirement`.
  - `coder-keyring-store` — trait `KeyringStore`, `DefaultKeyringStore`.
  - `coder-model-provider-info` — `ModelProviderInfo`, `WireApi`.
  - `coder-otel` — `AuthEnvTelemetryMetadata`.
  - `coder-terminal-detection` — `user_agent()`.
  - `coder-utils-template` — `Template` (page d'erreur HTML).

- **Dépendances externes notables** :
  - `tokio` (features `io-std`, `macros`, `process`, `rt-multi-thread`, `signal`)
    — runtime asynchrone.
  - `tiny_http` — serveur HTTP synchrone pour le callback OAuth local.
  - `reqwest` (features `json`, `blocking`) — client HTTP.
  - `async-trait` — trait `ExternalAuth` asynchrone.
  - `chrono` (feature `serde`) — horodatages RFC 3339, calcul d'expiration.
  - `serde` + `serde_json` — sérialisation des structs auth.
  - `base64` — encodage/décodage des tokens et payloads JWT.
  - `sha2` — SHA-256 pour la clé keyring (hash du `coder_home`).
  - `rand` — génération de l'état OAuth et du code PKCE.
  - `url` + `urlencoding` — construction et encodage des URL OAuth.
  - `webbrowser` — ouverture du navigateur système.
  - `once_cell` — store éphémère global (`Lazy<Mutex<HashMap>>`).
  - `os_info` — informations OS pour le `User-Agent`.
  - `tracing` — logs structurés.
  - `thiserror` — dérivation de `RefreshTokenError`.
  - (dev) `wiremock`, `tempfile`, `serial_test`, `regex-lite`,
    `pretty_assertions`, `anyhow`, `jsonwebtoken`, `keyring`,
    `core_test_support`.

- **Crates dépendantes** (23 crates utilisent `coder-login`) :
  `coder-analytics`, `coder-app-server`, `coder-app-server-transport`,
  `coder-backend-client`, `coder-cli`, `coder-cloud-config`,
  `coder-cloud-tasks`, `coder-core`, `coder-core-api`,
  `coder-core-plugins`, `coder-core-skills`, `coder-exec`,
  `coder-feedback`, `coder-image-generation-extension`, `coder-mcp`,
  `coder-mcp-server`, `coder-memories-write`, `coder-model-provider`,
  `coder-models-manager`, `coder-rollout`, `coder-tui`,
  `coder-utils-plugins`, `coder-web-search-extension`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | pub | Façade : déclare les sous-modules, `pub use` de l'API publique plate. Aucune logique propre. |
| `auth/mod.rs` | **pub** | Réexporte `manager::*`, `error::RefreshTokenFailedError/Reason`, et expose `revoke_auth_tokens`/`should_revoke_auth_tokens` en `pub(crate)`. |
| `auth/manager.rs` | **pub** (via mod) | Cœur : `CoderAuth`, `AuthManager`, `UnauthorizedRecovery`, logique de chargement/rafraîchissement/logout, enregistrement de l'identité agent. |
| `auth/storage.rs` | **pub** (types), `pub(super)` (internals) | `AuthDotJson`, `AgentIdentityAuthRecord`, quatre implémentations de `AuthStorageBackend`, `create_auth_storage`. |
| `auth/agent_identity.rs` | privé (via `pub use` dans manager) | `AgentIdentityAuth` : chargement depuis un `AgentIdentityAuthRecord`, enregistrement de la tâche, accesseurs. |
| `auth/error.rs` | **pub** | Réexports de `coder_protocol::auth::{RefreshTokenFailedError, RefreshTokenFailedReason}`. |
| `auth/external_bearer.rs` | `pub(crate)` | `BearerTokenRefresher` : impl `ExternalAuth` pour les model-providers avec commande `auth`. Cache en mémoire avec TTL. |
| `auth/revoke.rs` | `pub(crate)` | Révocation best-effort des tokens OAuth (refresh ou access) via HTTP POST. |
| `auth/util.rs` | privé | `try_parse_error_message` : extraction du message d'erreur depuis un JSON d'erreur OpenAI. |
| `auth_env_telemetry.rs` | **pub** | `AuthEnvTelemetry`, `collect_auth_env_telemetry` : collecte des variables d'env auth pour l'OTEL. |
| `device_code_auth.rs` | privé (réexports via lib.rs) | Flux device-code : `DeviceCode`, `request_device_code`, `complete_device_code_login`, `run_device_code_login`. |
| `pkce.rs` | privé | `PkceCodes`, `generate_pkce` : génération du verifier et du challenge PKCE S256. |
| `server.rs` | privé (réexports via lib.rs) | Serveur callback OAuth local (`LoginServer`, `ShutdownHandle`, `ServerOptions`), échange de code, persistence, révocation. |
| `token_data.rs` | **pub** | `TokenData`, `IdTokenInfo`, décodage des claims JWT ChatGPT, erreurs `IdTokenInfoError`. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum CoderAuth` | **pub** | `auth/manager` | Variante d'authentification active : `ApiKey(ApiKeyAuth)`, `Chatgpt(ChatgptAuth)`, `ChatgptAuthTokens(ChatgptAuthTokens)`, `AgentIdentity(AgentIdentityAuth)`. Impl `PartialEq` (compare par `api_auth_mode`). |
| `struct ApiKeyAuth` | **pub** | `auth/manager` | Clé API stockée en mémoire (`api_key: String`). |
| `struct ChatgptAuth` | **pub** | `auth/manager` | Auth ChatGPT managée : `state: ChatgptAuthState` + `storage: Arc<dyn AuthStorageBackend>`. |
| `struct ChatgptAuthTokens` | **pub** | `auth/manager` | Auth ChatGPT externe (tokens gérés par l'app parente) : `state: ChatgptAuthState` sans storage. |
| `struct ChatgptAuthState` | privé | `auth/manager` | État partagé ChatGPT : `auth_dot_json: Arc<Mutex<Option<AuthDotJson>>>` + `client: CoderHttpClient`. |
| `struct ExternalAuthTokens` | **pub** | `auth/manager` | Tokens retournés par un provider externe : `access_token: String` + `chatgpt_metadata: Option<ExternalAuthChatgptMetadata>`. |
| `struct ExternalAuthChatgptMetadata` | **pub** | `auth/manager` | Métadonnées ChatGPT d'un token externe : `account_id: String`, `plan_type: Option<String>`. |
| `enum ExternalAuthRefreshReason` | **pub** | `auth/manager` | Raison d'un rafraîchissement externe. Variante : `Unauthorized`. |
| `struct ExternalAuthRefreshContext` | **pub** | `auth/manager` | Contexte passé à `ExternalAuth::refresh` : `reason`, `previous_account_id`. |
| `trait ExternalAuth` | **pub** | `auth/manager` | Interface async pour les providers d'auth externes : `auth_mode()`, `resolve()` (impl par défaut → `Ok(None)`), `refresh()`. Dérive `async_trait`. |
| `enum RefreshTokenError` | **pub** | `auth/manager` | Erreur de rafraîchissement : `Permanent(RefreshTokenFailedError)` ou `Transient(io::Error)`. Impl `From<RefreshTokenFailedError>` et `From<RefreshTokenError> for io::Error`. |
| `struct AuthManager` | **pub** | `auth/manager` | Singleton d'auth : `coder_home`, `inner: RwLock<CachedAuth>`, `auth_change_tx: watch::Sender<u64>`, `enable_coder_api_key_env: bool`, `auth_credentials_store_mode: AuthCredentialsStoreMode`, `forced_chatgpt_workspace_id: RwLock<Option<Vec<String>>>`, `chatgpt_base_url: Option<String>`, `refresh_lock: Semaphore`, `external_auth: RwLock<Option<Arc<dyn ExternalAuth>>>`. |
| `trait AuthManagerConfig` | **pub** | `auth/manager` | Interface de configuration pour construire un `AuthManager` : `coder_home() -> PathBuf`, `cli_auth_credentials_store_mode() -> AuthCredentialsStoreMode`, `forced_chatgpt_workspace_id() -> Option<Vec<String>>`, `chatgpt_base_url() -> String`. |
| `struct UnauthorizedRecovery` | **pub** | `auth/manager` | Machine à états pour la récupération sur 401 : `manager: Arc<AuthManager>`, `step: UnauthorizedRecoveryStep`, `expected_account_id`, `mode`. |
| `struct UnauthorizedRecoveryStepResult` | **pub** | `auth/manager` | Résultat d'une étape de recovery : `auth_state_changed: Option<bool>`. |
| `struct AuthConfig` | **pub** | `auth/manager` | Config de restrictions d'accès : `coder_home`, `auth_credentials_store_mode`, `forced_login_method`, `chatgpt_base_url`, `forced_chatgpt_workspace_id`. |
| `struct CachedAuth` | privé | `auth/manager` | Cache interne : `auth: Option<CoderAuth>` + `permanent_refresh_failure: Option<AuthScopedRefreshFailure>`. |
| `struct AuthScopedRefreshFailure` | privé | `auth/manager` | Échec permanent de refresh associé à un snapshot d'auth : `auth: CoderAuth` + `error: RefreshTokenFailedError`. |
| `enum UnauthorizedRecoveryStep` | privé | `auth/manager` | Étapes de la machine à états : `Reload`, `RefreshToken`, `ExternalRefresh`, `Done`. |
| `enum ReloadOutcome` | privé | `auth/manager` | Résultat d'un rechargement : `ReloadedChanged`, `ReloadedNoChange`, `Skipped`. |
| `enum UnauthorizedRecoveryMode` | privé | `auth/manager` | Mode de recovery : `Managed` ou `External`. |
| `struct RefreshRequest` | privé | `auth/manager` | Corps de la requête POST de rafraîchissement OAuth : `client_id`, `grant_type`, `refresh_token`. Dérive `Serialize`. |
| `struct RefreshResponse` | privé | `auth/manager` | Réponse du serveur OAuth : `id_token`, `access_token`, `refresh_token` (tous `Option<String>`). Dérive `Deserialize`, `Clone`. |
| `struct AuthDotJson` | **pub** | `auth/storage` | Contenu du fichier `auth.json` : `auth_mode: Option<AuthMode>`, `openai_api_key: Option<String>` (sérialisé comme `OPENAI_API_KEY`), `tokens: Option<TokenData>`, `last_refresh: Option<DateTime<Utc>>`, `agent_identity: Option<String>`. |
| `struct AgentIdentityAuthRecord` | **pub** | `auth/storage` | Record extrait du JWT agent : `agent_runtime_id`, `agent_private_key`, `account_id`, `chatgpt_user_id`, `email`, `plan_type: AccountPlanType`, `chatgpt_account_is_fedramp: bool`. Impl `From<AgentIdentityJwtClaims>`. |
| `trait AuthStorageBackend` | `pub(super)` | `auth/storage` | Interface de stockage : `load()`, `save()`, `delete()`. Dérive `Debug + Send + Sync`. |
| `struct FileAuthStorage` | `pub(super)` | `auth/storage` | Backend fichier : écrit `auth.json` avec permissions 0o600 (Unix). |
| `struct KeyringAuthStorage` | privé | `auth/storage` | Backend trousseau système : clé = `"cli|<sha256_hex_tronqué_16>"`. |
| `struct AutoAuthStorage` | privé | `auth/storage` | Backend automatique : keyring en priorité, repli sur fichier en cas d'erreur. |
| `struct EphemeralAuthStorage` | privé | `auth/storage` | Backend mémoire : table de hachage globale `EPHEMERAL_AUTH_STORE`. |
| `struct AgentIdentityAuth` | **pub** | `auth/agent_identity` | Auth agent chargée : `record: AgentIdentityAuthRecord` + `process_task_id: String`. |
| `struct BearerTokenRefresher` | `pub(crate)` | `auth/external_bearer` | Impl `ExternalAuth` pour les model-providers : lance une commande système et cache le token avec TTL optionnel. |
| `struct ExternalBearerAuthState` | privé | `auth/external_bearer` | État interne : `config: ModelProviderAuthInfo` + `cached_token: Mutex<Option<CachedExternalBearerToken>>`. |
| `struct CachedExternalBearerToken` | privé | `auth/external_bearer` | Token mis en cache : `access_token: String` + `fetched_at: Instant`. |
| `enum RevokeTokenKind` | privé | `auth/revoke` | Type de token à révoquer : `Access` ou `Refresh`. |
| `struct RevokeTokenRequest<'a>` | privé | `auth/revoke` | Corps de la requête de révocation : `token`, `token_type_hint`, `client_id (Option)`. Dérive `Serialize`. |
| `struct AuthEnvTelemetry` | **pub** | `auth_env_telemetry` | État des variables d'env auth observées : booléens de présence et noms de clés. |
| `struct DeviceCode` | **pub** | `device_code_auth` | Résultat de la demande de code appareil : `verification_url`, `user_code`, `device_auth_id` (privé), `interval` (privé). |
| `struct UserCodeResp` | privé | `device_code_auth` | Réponse de l'endpoint `deviceauth/usercode`. Dérive `Deserialize` (alias `user_code`/`usercode`). |
| `struct UserCodeReq` | privé | `device_code_auth` | Corps de la requête usercode. Dérive `Serialize`. |
| `struct TokenPollReq` | privé | `device_code_auth` | Corps de la requête de polling. Dérive `Serialize`. |
| `struct CodeSuccessResp` | privé | `device_code_auth` | Réponse du polling réussi : `authorization_code`, `code_challenge`, `code_verifier`. Dérive `Deserialize`. |
| `struct PkceCodes` | **pub** | `pkce` | Paire verifier/challenge PKCE S256 : `code_verifier: String`, `code_challenge: String`. |
| `struct ServerOptions` | **pub** | `server` | Config du serveur callback : `coder_home`, `client_id`, `issuer`, `port`, `open_browser`, `force_state`, `forced_chatgpt_workspace_id`, `coder_streamlined_login`, `cli_auth_credentials_store_mode`. |
| `struct LoginServer` | **pub** | `server` | Handle d'un serveur callback démarré : `auth_url`, `actual_port`, `server_handle`, `shutdown_handle`. |
| `struct ShutdownHandle` | **pub** | `server` | Handle de fermeture du serveur login : `shutdown_notify: Arc<Notify>`. Clone. |
| `enum HandledRequest` | privé | `server` | Issue d'un callback HTTP : `Response`, `RedirectWithHeader`, `ResponseAndExit`. |
| `struct ExchangedTokens` | `pub(crate)` | `server` | Tokens issus d'un échange OAuth : `id_token`, `access_token`, `refresh_token`. |
| `struct TokenEndpointErrorDetail` | privé | `server` | Détail d'erreur de l'endpoint token : `error_code`, `error_message`, `display_message`. |
| `struct TokenData` | **pub** | `token_data` | Données de token ChatGPT : `id_token: IdTokenInfo`, `access_token`, `refresh_token`, `account_id: Option<String>`. Custom ser/deser de `id_token`. |
| `struct IdTokenInfo` | **pub** | `token_data` | Claims utiles d'un id_token : `email`, `chatgpt_plan_type`, `chatgpt_user_id`, `chatgpt_account_id`, `chatgpt_account_is_fedramp`, `raw_jwt`. |
| `enum IdTokenInfoError` | **pub** | `token_data` | Erreurs de décodage JWT : `InvalidFormat`, `Base64`, `Json`. |
| `struct IdClaims` | privé | `token_data` | Claims bruts d'un id_token. Dérive `Deserialize`. |
| `struct ProfileClaims` | privé | `token_data` | Sous-claims `https://api.openai.com/profile`. Dérive `Deserialize`. |
| `struct AuthClaims` | privé | `token_data` | Sous-claims `https://api.openai.com/auth`. Dérive `Deserialize`. |
| `struct StandardJwtClaims` | privé | `token_data` | Claims standards JWT : `exp: Option<i64>`. Dérive `Deserialize`. |
| `struct Originator` | **pub** | `auth/default_client` | Valeur d'originator et sa `HeaderValue` correspondante : `value: String`, `header_value: HeaderValue`. |
| `enum SetOriginatorError` | **pub** | `auth/default_client` | Erreurs de configuration de l'originator : `InvalidHeaderValue`, `AlreadyInitialized`. |
| `type CoderRequestBuilder` | **pub** (réexport) | `auth/default_client` | Réexport de `coder_client::CoderRequestBuilder`. |
| `type ResidencyRequirement` | **pub** (réexport) | `auth/default_client` | Réexport de `coder_config::ResidencyRequirement`. |

### 4.2 Fonctions et méthodes

**`auth/manager.rs` — `CoderAuth`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `CoderAuth::from_auth_dot_json(coder_home, auth_dot_json, mode, chatgpt_base_url) -> io::Result<Self>` | privé async | Construit la variante d'auth appropriée depuis `AuthDotJson`. |
| `CoderAuth::from_auth_storage(coder_home, mode, chatgpt_base_url) -> io::Result<Option<Self>>` | **pub** async | Charge depuis le stockage sans env override. |
| `CoderAuth::from_agent_identity_jwt(jwt, chatgpt_base_url) -> io::Result<Self>` | **pub** async | Vérifie le JWT via JWKS, charge l'identité agent. |
| `CoderAuth::auth_mode(&self) -> AuthMode` | **pub** | Mode d'auth simplifié (ApiKey, Chatgpt, AgentIdentity). |
| `CoderAuth::api_auth_mode(&self) -> ApiAuthMode` | **pub** | Mode d'auth précis (ApiKey, Chatgpt, ChatgptAuthTokens, AgentIdentity). |
| `CoderAuth::is_api_key_auth(&self) -> bool` | **pub** | Vrai si mode ApiKey. |
| `CoderAuth::is_chatgpt_auth(&self) -> bool` | **pub** | Vrai si Chatgpt ou ChatgptAuthTokens. |
| `CoderAuth::uses_coder_backend(&self) -> bool` | **pub** | Vrai si Chatgpt, ChatgptAuthTokens ou AgentIdentity. |
| `CoderAuth::is_external_chatgpt_tokens(&self) -> bool` | **pub** | Vrai si ChatgptAuthTokens. |
| `CoderAuth::api_key(&self) -> Option<&str>` | **pub** | Retourne la clé API si mode ApiKey. |
| `CoderAuth::get_token_data(&self) -> Result<TokenData, io::Error>` | **pub** | Retourne les données de token ChatGPT ou erreur. |
| `CoderAuth::get_token(&self) -> Result<String, io::Error>` | **pub** | Retourne le bearer token (API key ou access token ChatGPT). |
| `CoderAuth::get_account_id(&self) -> Option<String>` | **pub** | Retourne l'account id selon le mode d'auth. |
| `CoderAuth::is_fedramp_account(&self) -> bool` | **pub** | Retourne le flag FedRAMP. |
| `CoderAuth::get_account_email(&self) -> Option<String>` | **pub** | Retourne l'email selon le mode. |
| `CoderAuth::get_chatgpt_user_id(&self) -> Option<String>` | **pub** | Retourne le ChatGPT user id. |
| `CoderAuth::account_plan_type(&self) -> Option<AccountPlanType>` | **pub** | Retourne le type de plan. |
| `CoderAuth::is_workspace_account(&self) -> bool` | **pub** | Vrai si le plan est un compte workspace. |
| `CoderAuth::get_current_auth_json(&self) -> Option<AuthDotJson>` | privé | Retourne le snapshot courant de `AuthDotJson`. |
| `CoderAuth::get_current_token_data(&self) -> Option<TokenData>` | privé | Retourne les données de token depuis le snapshot. |
| `CoderAuth::create_dummy_chatgpt_auth_for_testing() -> Self` | **pub** | Crée une auth factice pour les tests. |
| `CoderAuth::from_api_key(api_key: &str) -> Self` | **pub** | Crée une auth ApiKey. |

**`auth/manager.rs` — `AuthDotJson`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `AuthDotJson::from_external_tokens(external: &ExternalAuthTokens) -> io::Result<Self>` | privé | Construit depuis des tokens externes (requiert metadata ChatGPT). |
| `AuthDotJson::from_external_access_token(access_token, account_id, plan_type) -> io::Result<Self>` | privé | Construit depuis un access token externe et des métadonnées. |
| `AuthDotJson::resolved_mode(&self) -> ApiAuthMode` | privé | Résout le mode d'auth (heuristique si `auth_mode` absent). |
| `AuthDotJson::storage_mode(&self, mode) -> AuthCredentialsStoreMode` | privé | Retourne `Ephemeral` pour `ChatgptAuthTokens`, sinon `mode`. |

**`auth/manager.rs` — `ExternalAuthTokens`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `ExternalAuthTokens::access_token_only(access_token) -> Self` | **pub** | Construit sans metadata. |
| `ExternalAuthTokens::chatgpt(access_token, account_id, plan_type) -> Self` | **pub** | Construit avec metadata ChatGPT. |
| `ExternalAuthTokens::chatgpt_metadata(&self) -> Option<&ExternalAuthChatgptMetadata>` | **pub** | Accesseur. |

**`auth/manager.rs` — `RefreshTokenError`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `RefreshTokenError::failed_reason(&self) -> Option<RefreshTokenFailedReason>` | **pub** | Retourne la raison si permanente. |

**`auth/manager.rs` — `UnauthorizedRecovery`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `UnauthorizedRecovery::new(manager: Arc<AuthManager>) -> Self` | privé | Construit la machine à états. |
| `UnauthorizedRecovery::has_next(&self) -> bool` | **pub** | Vrai s'il reste des étapes. |
| `UnauthorizedRecovery::unavailable_reason(&self) -> &'static str` | **pub** | Raison de l'indisponibilité. |
| `UnauthorizedRecovery::mode_name(&self) -> &'static str` | **pub** | Nom du mode courant. |
| `UnauthorizedRecovery::step_name(&self) -> &'static str` | **pub** | Nom de l'étape courante. |
| `UnauthorizedRecovery::next(&mut self) -> Result<UnauthorizedRecoveryStepResult, RefreshTokenError>` | **pub** async | Exécute la prochaine étape de récupération. |
| `UnauthorizedRecoveryStepResult::auth_state_changed(&self) -> Option<bool>` | **pub** | Indique si l'auth a changé. |

**`auth/manager.rs` — `AuthManager`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `AuthManager::new(coder_home, enable_coder_api_key_env, auth_credentials_store_mode, chatgpt_base_url) -> Self` | **pub** async | Construit et charge l'auth initiale. Erreurs de chargement ignorées. |
| `AuthManager::from_auth_for_testing(auth) -> Arc<Self>` | **pub** | Crée un manager avec auth fixe pour les tests. |
| `AuthManager::from_auth_for_testing_with_home(auth, coder_home) -> Arc<Self>` | **pub** | Idem avec `coder_home` spécifié. |
| `AuthManager::external_bearer_only(config) -> Arc<Self>` | **pub** | Manager sans auth stockée, uniquement external bearer. |
| `AuthManager::auth_cached(&self) -> Option<CoderAuth>` | **pub** | Snapshot d'auth en cache sans refresh. |
| `AuthManager::auth_change_receiver(&self) -> watch::Receiver<u64>` | **pub** | Souscription aux changements d'auth. |
| `AuthManager::refresh_failure_for_auth(&self, auth) -> Option<RefreshTokenFailedError>` | **pub** | Retourne l'échec permanent mis en cache pour ce snapshot. |
| `AuthManager::auth(&self) -> Option<CoderAuth>` | **pub** async | Auth courante avec rafraîchissement proactif si nécessaire. |
| `AuthManager::reload(&self) -> bool` | **pub** async | Force un rechargement depuis le stockage. |
| `AuthManager::reload_if_account_id_matches(&self, expected) -> ReloadOutcome` | privé async | Rechargement conditionnel si l'account id correspond. |
| `AuthManager::auths_equal_for_refresh(a, b) -> bool` | privé | Compare deux auths pour décider si le refresh est redondant. |
| `AuthManager::auths_equal(a, b) -> bool` | privé | Comparaison d'égalité stricte. |
| `AuthManager::record_permanent_refresh_failure_if_unchanged(&self, auth, error)` | privé | Met en cache l'échec si l'auth n'a pas changé. |
| `AuthManager::load_auth_from_storage(&self) -> Option<CoderAuth>` | privé async | Charge depuis le stockage. |
| `AuthManager::set_cached_auth(&self, new_auth) -> bool` | privé | Met à jour le cache et notifie les watchers. |
| `AuthManager::set_external_auth(&self, external_auth)` | **pub** | Définit le provider externe. |
| `AuthManager::clear_external_auth(&self)` | **pub** | Supprime le provider externe. |
| `AuthManager::set_forced_chatgpt_workspace_id(&self, workspace_id)` | **pub** | Définit la restriction de workspace. |
| `AuthManager::forced_chatgpt_workspace_id(&self) -> Option<Vec<String>>` | **pub** | Retourne la restriction courante. |
| `AuthManager::has_external_auth(&self) -> bool` | **pub** | Vrai si un provider externe est configuré. |
| `AuthManager::is_external_chatgpt_auth_active(&self) -> bool` | **pub** | Vrai si l'auth active est `ChatgptAuthTokens`. |
| `AuthManager::coder_api_key_env_enabled(&self) -> bool` | **pub** | Vrai si la variable d'env API key est activée. |
| `AuthManager::shared(coder_home, ...) -> Arc<Self>` | **pub** async | Constructeur pratique retournant un `Arc`. |
| `AuthManager::shared_from_config(config, enable_coder_api_key_env) -> Arc<Self>` | **pub** async | Constructeur depuis `impl AuthManagerConfig`. |
| `AuthManager::unauthorized_recovery(self: &Arc<Self>) -> UnauthorizedRecovery` | **pub** | Crée une machine de recovery pour cette instance. |
| `AuthManager::external_auth(&self) -> Option<Arc<dyn ExternalAuth>>` | privé | Retourne le provider externe courant. |
| `AuthManager::external_auth_mode(&self) -> Option<AuthMode>` | privé | Mode du provider externe. |
| `AuthManager::has_external_api_key_auth(&self) -> bool` | privé | Vrai si le provider externe est en mode ApiKey. |
| `AuthManager::resolve_external_api_key_auth(&self) -> Option<CoderAuth>` | privé async | Résout un token depuis le provider externe ApiKey. |
| `AuthManager::refresh_token(&self) -> Result<(), RefreshTokenError>` | **pub** async | Refresh avec rechargement préalable conditionnel. |
| `AuthManager::refresh_token_from_authority(&self) -> Result<(), RefreshTokenError>` | **pub** async | Refresh directement depuis l'autorité (sans rechargement préalable). |
| `AuthManager::refresh_token_from_authority_impl(&self) -> Result<(), RefreshTokenError>` | privé async | Implémentation commune des deux méthodes de refresh. |
| `AuthManager::logout(&self) -> io::Result<bool>` | **pub** async | Supprime l'auth et recharge. |
| `AuthManager::logout_with_revoke(&self) -> io::Result<bool>` | **pub** async | Révoque les tokens puis supprime l'auth. |
| `AuthManager::get_api_auth_mode(&self) -> Option<ApiAuthMode>` | **pub** | Mode d'auth API courant. |
| `AuthManager::auth_mode(&self) -> Option<AuthMode>` | **pub** | Mode d'auth simplifié courant. |
| `AuthManager::current_auth_uses_coder_backend(&self) -> bool` | **pub** | Vrai si l'auth utilise le backend Coder. |
| `AuthManager::should_refresh_proactively(auth) -> bool` | privé | Vrai si l'access token expire dans moins de 5 min ou si le dernier refresh date de plus de 8 jours. |
| `AuthManager::refresh_external_auth(&self, reason) -> Result<(), RefreshTokenError>` | privé async | Rafraîchit via le provider externe et persiste. |
| `AuthManager::refresh_and_persist_chatgpt_token(&self, auth, refresh_token) -> Result<()>` | privé async | Rafraîchit le token OAuth ChatGPT et persiste. |

**`auth/manager.rs` — fonctions libres**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `enforce_login_restrictions(config: &AuthConfig) -> io::Result<()>` | **pub** async | Vérifie les contraintes de méthode de login et de workspace ; déconnecte si violation. |
| `logout(coder_home, mode) -> io::Result<bool>` | **pub** | Supprime l'auth stockée. |
| `logout_with_revoke(coder_home, mode) -> io::Result<bool>` | **pub** async | Révoque puis supprime. |
| `login_with_api_key(coder_home, api_key, mode) -> io::Result<()>` | **pub** | Persiste une auth ApiKey. |
| `login_with_access_token(coder_home, access_token, mode, chatgpt_base_url) -> io::Result<()>` | **pub** async | Vérifie et persiste un JWT AgentIdentity. |
| `login_with_chatgpt_auth_tokens(coder_home, access_token, account_id, plan_type) -> io::Result<()>` | **pub** | Persiste des tokens ChatGPT externes (éphémère). |
| `save_auth(coder_home, auth, mode) -> io::Result<()>` | **pub** | Persiste un `AuthDotJson`. |
| `load_auth_dot_json(coder_home, mode) -> io::Result<Option<AuthDotJson>>` | **pub** | Charge le payload brut sans override d'env. |
| `read_openai_api_key_from_env() -> Option<String>` | **pub** | Lit `OPENAI_API_KEY`. |
| `read_coder_api_key_from_env() -> Option<String>` | **pub** | Lit `AILIANCE_CODER_API_KEY` (trim + filtre vide). |
| `read_coder_access_token_from_env() -> Option<String>` | **pub** | Lit `AILIANCE_CODER_ACCESS_TOKEN`. |
| `verified_agent_identity_record(jwt, chatgpt_base_url) -> io::Result<AgentIdentityAuthRecord>` | privé async | Decode sans vérif, puis vérifie via JWKS. |
| `load_auth(coder_home, enable_api_key_env, mode, chatgpt_base_url) -> io::Result<Option<CoderAuth>>` | privé async | Logique de chargement par priorité (env → éphémère → env access-token → persistant). |
| `persist_tokens(storage, id_token, access_token, refresh_token) -> io::Result<AuthDotJson>` | privé | Met à jour les tokens dans le storage et le `last_refresh`. |
| `request_chatgpt_token_refresh(refresh_token, client) -> Result<RefreshResponse, RefreshTokenError>` | privé async | POST vers l'endpoint de refresh OAuth. |
| `classify_refresh_token_failure(body) -> RefreshTokenFailedError` | privé | Classe l'erreur de refresh selon le code JSON. |
| `extract_refresh_token_error_code(body) -> Option<String>` | privé | Extrait le code d'erreur depuis un JSON ou une chaîne. |
| `refresh_token_endpoint() -> String` | privé | Retourne l'URL de refresh (override env ou URL de prod). |
| `logout_with_message(coder_home, message, mode) -> io::Result<()>` | privé | Supprime l'auth et retourne `Err` avec message. |
| `logout_all_stores(coder_home, mode) -> io::Result<bool>` | privé | Supprime éphémère et persistant. |
| `read_non_empty_env_var(key) -> Option<String>` | privé | Lit une variable d'env non vide. |

**`auth/storage.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `AgentIdentityAuthRecord::from_agent_identity_jwt(jwt) -> io::Result<Self>` | `pub(crate)` | Décode un JWT (sans vérif JWKS) et extrait le record. |
| `get_auth_file(coder_home) -> PathBuf` | `pub(super)` | Retourne le chemin de `auth.json`. |
| `delete_file_if_exists(coder_home) -> io::Result<bool>` | `pub(super)` | Supprime `auth.json` si présent. |
| `FileAuthStorage::new(coder_home) -> Self` | `pub(super)` | Constructeur. |
| `FileAuthStorage::try_read_auth_json(&self, auth_file) -> io::Result<AuthDotJson>` | `pub(super)` | Lit et parse `auth.json`. |
| `KeyringAuthStorage::new(coder_home, keyring_store) -> Self` | privé | Constructeur. |
| `KeyringAuthStorage::load_from_keyring(&self, key) -> io::Result<Option<AuthDotJson>>` | privé | Charge depuis le keyring. |
| `KeyringAuthStorage::save_to_keyring(&self, key, value) -> io::Result<()>` | privé | Persiste dans le keyring. |
| `AutoAuthStorage::new(coder_home, keyring_store) -> Self` | privé | Constructeur. |
| `EphemeralAuthStorage::new(coder_home) -> Self` | privé | Constructeur. |
| `EphemeralAuthStorage::with_store<F, T>(&self, action) -> io::Result<T>` | privé | Accès verrouillé à `EPHEMERAL_AUTH_STORE`. |
| `create_auth_storage(coder_home, mode) -> Arc<dyn AuthStorageBackend>` | `pub(super)` | Fabrique selon `AuthCredentialsStoreMode`. |
| `create_auth_storage_with_keyring_store(coder_home, mode, keyring_store) -> Arc<dyn AuthStorageBackend>` | privé | Fabrique interne avec keyring custom (tests). |
| `compute_store_key(coder_home) -> io::Result<String>` | privé | Calcule la clé keyring : `"cli|<sha256[:16]>"`. |

**`auth/agent_identity.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `AgentIdentityAuth::load(record: AgentIdentityAuthRecord) -> io::Result<Self>` | **pub** async | Enregistre la tâche process auprès du backend et stocke le `process_task_id`. |
| `AgentIdentityAuth::record(&self) -> &AgentIdentityAuthRecord` | **pub** | Accesseur au record. |
| `AgentIdentityAuth::process_task_id(&self) -> &str` | **pub** | Accesseur au task id. |
| `AgentIdentityAuth::account_id(&self) -> &str` | **pub** | Accesseur account id. |
| `AgentIdentityAuth::chatgpt_user_id(&self) -> &str` | **pub** | Accesseur ChatGPT user id. |
| `AgentIdentityAuth::email(&self) -> &str` | **pub** | Accesseur email. |
| `AgentIdentityAuth::plan_type(&self) -> AccountPlanType` | **pub** | Accesseur type de plan. |
| `AgentIdentityAuth::is_fedramp_account(&self) -> bool` | **pub** | Accesseur FedRAMP. |
| `agent_identity_authapi_base_url() -> String` | privé | URL de l'API d'auth agent (prod ou override env). |
| `key(record) -> AgentIdentityKey<'_>` | privé | Convertit un record en `AgentIdentityKey`. |

**`auth/external_bearer.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `BearerTokenRefresher::new(config) -> Self` | `pub(crate)` | Constructeur. |
| `run_provider_auth_command(config) -> io::Result<String>` | **privé** async | Exécute la commande auth avec timeout, capture stdout. |
| `resolve_provider_auth_program(command, cwd) -> io::Result<PathBuf>` | privé | Résout le chemin du programme (absolu, relatif à cwd, ou PATH). |

**`auth/revoke.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `revoke_auth_tokens(auth_dot_json) -> Result<(), io::Error>` | `pub(crate)` async | Révoque le token OAuth (refresh en priorité, sinon access). |
| `should_revoke_auth_tokens(current, replacement) -> bool` | `pub(crate)` | Détermine si les tokens courants doivent être révoqués. |
| `revocable_token(auth_dot_json) -> Option<(&str, RevokeTokenKind)>` | privé | Trouve le token à révoquer. |
| `managed_chatgpt_tokens(auth_dot_json) -> Option<&TokenData>` | privé | Retourne les tokens si mode Chatgpt managé. |
| `resolved_auth_mode(auth_dot_json) -> ApiAuthMode` | privé | Résout le mode d'auth du payload. |
| `revoke_oauth_token(client, endpoint, token, kind, timeout) -> Result<(), io::Error>` | privé async | Effectue le POST de révocation avec timeout. |
| `revoke_token_endpoint() -> String` | privé | URL de révocation (override env ou dérivée du refresh endpoint). |
| `derive_revoke_token_endpoint(refresh_endpoint) -> Option<String>` | privé | Dérive `/oauth/revoke` depuis une URL de refresh. |

**`auth/util.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `try_parse_error_message(text) -> String` | `pub(crate)` | Extrait `error.message` depuis un JSON d'erreur OpenAI, sinon retourne le texte brut. |

**`auth_env_telemetry.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `AuthEnvTelemetry::to_otel_metadata(&self) -> AuthEnvTelemetryMetadata` | **pub** | Convertit en type OTEL. |
| `collect_auth_env_telemetry(provider, coder_api_key_env_enabled) -> AuthEnvTelemetry` | **pub** | Collecte l'état des variables d'env auth. |
| `env_var_present(name) -> bool` | privé | Vrai si la variable d'env est définie et non vide. |

**`device_code_auth.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `request_device_code(opts) -> io::Result<DeviceCode>` | **pub** async | Demande un code appareil à l'endpoint `deviceauth/usercode`. |
| `complete_device_code_login(opts, device_code) -> io::Result<()>` | **pub** async | Poll, échange le code et persiste les tokens. |
| `run_device_code_login(opts) -> io::Result<()>` | **pub** async | Enchaîne les deux étapes et affiche le prompt. |
| `request_user_code(client, auth_base_url, client_id) -> io::Result<UserCodeResp>` | privé async | POST `deviceauth/usercode`. |
| `poll_for_token(client, auth_base_url, device_auth_id, user_code, interval) -> io::Result<CodeSuccessResp>` | privé async | Polling `deviceauth/token` jusqu'à succès ou timeout (15 min). |
| `print_device_code_prompt(verification_url, code)` | privé | Affiche le prompt ANSI sur stdout. |
| `deserialize_interval<D>(deserializer) -> Result<u64, D::Error>` | privé | Désérialise `interval` depuis une chaîne. |

**`pkce.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `generate_pkce() -> PkceCodes` | **pub** | Génère 64 octets aléatoires, encode en base64url (verifier), calcule SHA-256 (challenge S256). |

**`server.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `ServerOptions::new(coder_home, client_id, forced_workspace_id, mode) -> Self` | **pub** | Constructeur avec valeurs par défaut (issuer, port 1455). |
| `LoginServer::block_until_done(self) -> io::Result<()>` | **pub** async | Attend la fin du serveur. |
| `LoginServer::cancel(&self)` | **pub** | Envoie le signal d'arrêt. |
| `LoginServer::cancel_handle(&self) -> ShutdownHandle` | **pub** | Retourne un handle cloneable. |
| `ShutdownHandle::shutdown(&self)` | **pub** | Notifie l'arrêt. |
| `run_login_server(opts) -> io::Result<LoginServer>` | **pub** | Lance le serveur PKCE, ouvre le navigateur, retourne le handle. |
| `process_request(url_raw, opts, redirect_uri, pkce, actual_port, state) -> HandledRequest` | privé async | Dispatch des routes `/auth/callback`, `/success`, `/cancel`. |
| `send_response_with_disconnect(req, headers, body) -> io::Result<()>` | privé | Contourne `tiny_http` pour forcer `Connection: close`. |
| `build_authorize_url(issuer, client_id, redirect_uri, pkce, state, workspace_ids) -> String` | privé | Construit l'URL OAuth avec PKCE et paramètres Coder. |
| `generate_state() -> String` | privé | Génère 32 octets aléatoires encodés en base64url. |
| `send_cancel_request(port) -> io::Result<()>` | privé | Envoie `GET /cancel` en TCP brut pour arrêter une instance précédente. |
| `bind_server(port) -> io::Result<Server>` | privé | Lie le serveur avec retry (10 tentatives), repli sur port 1457. |
| `exchange_code_for_tokens(issuer, client_id, redirect_uri, pkce, code) -> io::Result<ExchangedTokens>` | `pub(crate)` async | POST `oauth/token` (authorization_code). Logs redactés. |
| `persist_tokens_async(coder_home, api_key, id_token, access_token, refresh_token, mode) -> io::Result<()>` | `pub(crate)` async | Persiste les tokens et révoque les précédents si différents. |
| `compose_success_url(port, issuer, id_token, access_token, streamlined) -> String` | privé | Construit l'URL de redirection post-login. |
| `jwt_auth_claims(jwt) -> serde_json::Map<String, Value>` | privé | Extrait les claims `https://api.openai.com/auth` d'un JWT. |
| `ensure_workspace_allowed(expected, id_token) -> Result<(), String>` | `pub(crate)` | Vérifie que le `chatgpt_account_id` est autorisé. |
| `login_error_response(message, kind, error_code, error_description) -> HandledRequest` | privé | Construit une réponse d'erreur HTML terminale. |
| `is_missing_coder_entitlement_error(error_code, error_description) -> bool` | privé | Détecte le code `access_denied` + `missing_coder_entitlement`. |
| `oauth_callback_error_message(error_code, error_description) -> String` | privé | Traduit un code OAuth en message utilisateur. |
| `parse_token_endpoint_error(body) -> TokenEndpointErrorDetail` | privé | Parse le JSON d'erreur de l'endpoint token. |
| `render_login_error_page(message, error_code, error_description) -> Vec<u8>` | privé | Rend la page d'erreur HTML via `Template`. |
| `html_escape(input) -> String` | privé | Échappe `&`, `<`, `>`, `"`, `'` pour HTML. |
| `obtain_api_key(issuer, client_id, id_token) -> io::Result<String>` | `pub(crate)` async | Échange un id_token contre une API key via token-exchange. |
| `redact_sensitive_query_value(key, value) -> String` | privé | Remplace par `<redacted>` les valeurs de paramètres sensibles. |
| `redact_sensitive_url_parts(url: &mut Url)` | privé | Supprime credentials, fragment, redacte les params sensibles. |
| `redact_sensitive_error_url(err: reqwest::Error) -> reqwest::Error` | privé | Redacte l'URL d'une erreur reqwest. |
| `sanitize_url_for_logging(url) -> String` | privé | Redacte une URL pour les logs structurés. |

**`token_data.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `IdTokenInfo::get_chatgpt_plan_type(&self) -> Option<String>` | **pub** | Retourne le nom affiché du plan. |
| `IdTokenInfo::get_chatgpt_plan_type_raw(&self) -> Option<String>` | **pub** | Retourne la valeur brute du plan. |
| `IdTokenInfo::is_workspace_account(&self) -> bool` | **pub** | Vrai si le plan est un compte workspace. |
| `IdTokenInfo::is_fedramp_account(&self) -> bool` | **pub** | Vrai si flag FedRAMP. |
| `parse_jwt_expiration(jwt) -> Result<Option<DateTime<Utc>>, IdTokenInfoError>` | **pub** | Extrait `exp` du payload JWT. |
| `parse_chatgpt_jwt_claims(jwt) -> Result<IdTokenInfo, IdTokenInfoError>` | **pub** | Décode et extrait les claims ChatGPT d'un id_token. |
| `decode_jwt_payload<T: DeserializeOwned>(jwt) -> Result<T, IdTokenInfoError>` | privé | Décode le payload base64url d'un JWT. |
| `deserialize_id_token<D>(deserializer) -> Result<IdTokenInfo, D::Error>` | privé | Serde custom : chaîne → `IdTokenInfo`. |
| `serialize_id_token<S>(id_token, serializer) -> Result<S::Ok, S::Error>` | privé | Serde custom : `IdTokenInfo` → `raw_jwt`. |

**`auth/default_client.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `set_default_originator(value: String) -> Result<(), SetOriginatorError>` | **pub** | Initialise l'originator global (une seule fois). |
| `set_default_client_residency_requirement(enforce_residency: Option<ResidencyRequirement>)` | **pub** | Définit l'en-tête de résidency global. |
| `originator() -> Originator` | **pub** | Retourne l'originator courant (singleton avec fallback env). |
| `is_first_party_originator(originator_value) -> bool` | **pub** | Vrai si l'originator est un client Coder first-party. |
| `is_first_party_chat_originator(originator_value) -> bool` | **pub** | Vrai si l'originator est `coder_atlas` ou `coder_chatgpt_desktop`. |
| `get_coder_user_agent() -> String` | **pub** | Construit le `User-Agent` avec version, OS, originator et suffix. |
| `create_client() -> CoderHttpClient` | **pub** | Construit un `CoderHttpClient` avec les en-têtes par défaut. |
| `build_reqwest_client() -> reqwest::Client` | **pub** | Construit le client reqwest avec CA custom, logging d'erreur si échec. |
| `try_build_reqwest_client() -> Result<reqwest::Client, BuildCustomCaTransportError>` | **pub** | Version faillible de `build_reqwest_client`. |
| `default_headers() -> HeaderMap` | **pub** | Retourne les en-têtes par défaut (originator, User-Agent, résidency). |
| `get_originator_value(provided: Option<String>) -> Originator` | privé | Résout l'originator (env override → fourni → défaut). |
| `sanitize_user_agent(candidate, fallback) -> String` | privé | Sanitize le User-Agent en remplaçant les chars invalides. |
| `is_sandboxed() -> bool` | privé | Vrai si `AILIANCE_CODER_SANDBOX=seatbelt`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `TOKEN_REFRESH_INTERVAL` | privé `const i64` | `auth/manager` | `8` jours — durée avant rafraîchissement proactif par âge. |
| `CHATGPT_ACCESS_TOKEN_REFRESH_WINDOW_MINUTES` | privé `const i64` | `auth/manager` | `5` — fenêtre avant expiration déclenchant le refresh proactif. |
| `REFRESH_TOKEN_EXPIRED_MESSAGE` | privé `const &str` | `auth/manager` | Message utilisateur pour token expiré. |
| `REFRESH_TOKEN_REUSED_MESSAGE` | privé `const &str` | `auth/manager` | Message pour token déjà utilisé. |
| `REFRESH_TOKEN_INVALIDATED_MESSAGE` | privé `const &str` | `auth/manager` | Message pour token révoqué. |
| `REFRESH_TOKEN_UNKNOWN_MESSAGE` | privé `const &str` | `auth/manager` | Message pour échec inconnu. |
| `REFRESH_TOKEN_ACCOUNT_MISMATCH_MESSAGE` | privé `const &str` | `auth/manager` | Message pour mismatch de compte. |
| `DEFAULT_CHATGPT_BACKEND_BASE_URL` | privé `const &str` | `auth/manager` | `"https://chatgpt.com/backend-api"`. |
| `REFRESH_TOKEN_URL` | privé `const &str` | `auth/manager` | `"https://auth.openai.com/oauth/token"`. |
| `REVOKE_TOKEN_URL` | `pub(super) const &str` | `auth/manager` | `"https://auth.openai.com/oauth/revoke"`. |
| `REFRESH_TOKEN_URL_OVERRIDE_ENV_VAR` | **pub** `const &str` | `auth/manager` | `"AILIANCE_CODER_REFRESH_TOKEN_URL_OVERRIDE"`. |
| `REVOKE_TOKEN_URL_OVERRIDE_ENV_VAR` | **pub** `const &str` | `auth/manager` | `"AILIANCE_CODER_REVOKE_TOKEN_URL_OVERRIDE"`. |
| `CLIENT_ID` | **pub** `const &str` | `auth/manager` | `"app_EMoamEEZ73f0CkXaXp7hrann"` — OAuth client id. |
| `OPENAI_API_KEY_ENV_VAR` | **pub** `const &str` | `auth/manager` | `"OPENAI_API_KEY"`. |
| `AILIANCE_CODER_API_KEY_ENV_VAR` | **pub** `const &str` | `auth/manager` | `"AILIANCE_CODER_API_KEY"`. |
| `AILIANCE_CODER_ACCESS_TOKEN_ENV_VAR` | **pub** `const &str` | `auth/manager` | `"AILIANCE_CODER_ACCESS_TOKEN"`. |
| `NEXT_DUMMY_AUTH_ID` | privé `static AtomicU64` | `auth/manager` | Compteur pour les auths factices de test. |
| `KEYRING_SERVICE` | privé `const &str` | `auth/storage` | `"Coder Auth"` — nom du service dans le trousseau. |
| `EPHEMERAL_AUTH_STORE` | privé `static Lazy<Mutex<HashMap<String, AuthDotJson>>>` | `auth/storage` | Store mémoire global pour l'auth éphémère. |
| `PROD_AGENT_IDENTITY_AUTHAPI_BASE_URL` | privé `const &str` | `auth/agent_identity` | `"https://auth.openai.com/api/accounts"`. |
| `AILIANCE_CODER_AGENT_IDENTITY_AUTHAPI_BASE_URL_ENV_VAR` | privé `const &str` | `auth/agent_identity` | `"AILIANCE_CODER_AGENT_IDENTITY_AUTHAPI_BASE_URL"`. |
| `REVOKE_HTTP_TIMEOUT` | privé `const Duration` | `auth/revoke` | `Duration::from_secs(10)` — timeout de révocation. |
| `DEFAULT_ORIGINATOR` | **pub** `const &str` | `auth/default_client` | `"coder_cli_rs"`. |
| `AILIANCE_CODER_INTERNAL_ORIGINATOR_OVERRIDE_ENV_VAR` | **pub** `const &str` | `auth/default_client` | `"AILIANCE_CODER_INTERNAL_ORIGINATOR_OVERRIDE"`. |
| `RESIDENCY_HEADER_NAME` | **pub** `const &str` | `auth/default_client` | `"x-openai-internal-coder-residency"`. |
| `USER_AGENT_SUFFIX` | **pub** `static LazyLock<Mutex<Option<String>>>` | `auth/default_client` | Suffix global du User-Agent (ex. MCP client). |
| `ORIGINATOR` | privé `static LazyLock<RwLock<Option<Originator>>>` | `auth/default_client` | Originator global initialisé une seule fois. |
| `REQUIREMENTS_RESIDENCY` | privé `static LazyLock<RwLock<Option<ResidencyRequirement>>>` | `auth/default_client` | Requirement de résidency global. |
| `DEFAULT_ISSUER` | privé `const &str` | `server` | `"https://auth.openai.com"`. |
| `DEFAULT_PORT` | privé `const u16` | `server` | `1455`. |
| `FALLBACK_PORT` | privé `const u16` | `server` | `1457`. |
| `LOGIN_ERROR_PAGE_TEMPLATE` | privé `static LazyLock<Template>` | `server` | Template HTML de la page d'erreur (compilé depuis `assets/error.html`). |
| `REDACTED_URL_VALUE` | privé `const &str` | `server` | `"<redacted>"`. |
| `SENSITIVE_URL_QUERY_KEYS` | privé `const &[&str]` | `server` | Liste des paramètres URL à redacter. |
| `ANSI_BLUE`, `ANSI_GRAY`, `ANSI_RESET` | privés `const &str` | `device_code_auth` | Codes couleur ANSI pour le prompt device code. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `BuildLoginHttpClientError` | `coder_client::BuildCustomCaTransportError` |
| `AuthCredentialsStoreMode` | `coder_config::types::AuthCredentialsStoreMode` |
| `DeviceCode` | `device_code_auth::DeviceCode` |
| `complete_device_code_login` | `device_code_auth::complete_device_code_login` |
| `request_device_code` | `device_code_auth::request_device_code` |
| `run_device_code_login` | `device_code_auth::run_device_code_login` |
| `LoginServer` | `server::LoginServer` |
| `ServerOptions` | `server::ServerOptions` |
| `ShutdownHandle` | `server::ShutdownHandle` |
| `run_login_server` | `server::run_login_server` |
| `AuthConfig` | `auth::AuthConfig` |
| `AuthDotJson` | `auth::AuthDotJson` |
| `AuthManager` | `auth::AuthManager` |
| `AuthManagerConfig` | `auth::AuthManagerConfig` |
| `CLIENT_ID` | `auth::CLIENT_ID` |
| `AILIANCE_CODER_ACCESS_TOKEN_ENV_VAR` | `auth::AILIANCE_CODER_ACCESS_TOKEN_ENV_VAR` |
| `AILIANCE_CODER_API_KEY_ENV_VAR` | `auth::AILIANCE_CODER_API_KEY_ENV_VAR` |
| `CoderAuth` | `auth::CoderAuth` |
| `ExternalAuth` | `auth::ExternalAuth` |
| `ExternalAuthChatgptMetadata` | `auth::ExternalAuthChatgptMetadata` |
| `ExternalAuthRefreshContext` | `auth::ExternalAuthRefreshContext` |
| `ExternalAuthRefreshReason` | `auth::ExternalAuthRefreshReason` |
| `ExternalAuthTokens` | `auth::ExternalAuthTokens` |
| `OPENAI_API_KEY_ENV_VAR` | `auth::OPENAI_API_KEY_ENV_VAR` |
| `REFRESH_TOKEN_URL_OVERRIDE_ENV_VAR` | `auth::REFRESH_TOKEN_URL_OVERRIDE_ENV_VAR` |
| `REVOKE_TOKEN_URL_OVERRIDE_ENV_VAR` | `auth::REVOKE_TOKEN_URL_OVERRIDE_ENV_VAR` |
| `RefreshTokenError` | `auth::RefreshTokenError` |
| `UnauthorizedRecovery` | `auth::UnauthorizedRecovery` |
| `default_client` | `auth::default_client` (module) |
| `CoderRequestBuilder` | `coder_client::CoderRequestBuilder` (via `default_client`) |
| `ResidencyRequirement` | `coder_config::ResidencyRequirement` (via `default_client`) |
| `enforce_login_restrictions` | `auth::enforce_login_restrictions` |
| `load_auth_dot_json` | `auth::load_auth_dot_json` |
| `login_with_access_token` | `auth::login_with_access_token` |
| `login_with_api_key` | `auth::login_with_api_key` |
| `logout` | `auth::logout` |
| `logout_with_revoke` | `auth::logout_with_revoke` |
| `read_coder_access_token_from_env` | `auth::read_coder_access_token_from_env` |
| `read_openai_api_key_from_env` | `auth::read_openai_api_key_from_env` |
| `save_auth` | `auth::save_auth` |
| `AuthEnvTelemetry` | `auth_env_telemetry::AuthEnvTelemetry` |
| `collect_auth_env_telemetry` | `auth_env_telemetry::collect_auth_env_telemetry` |
| `TokenData` | `token_data::TokenData` |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_login"]
        LIB["lib.rs\n(façade pub use)"]

        subgraph auth_mod["mod auth (pub)"]
            MANAGER["manager.rs\nCoderAuth · AuthManager\nUnauthorizedRecovery"]
            STORAGE["storage.rs\nAuthDotJson · AuthStorageBackend\nFileAuth · KeyringAuth · AutoAuth · EphemeralAuth"]
            AGENT_ID["agent_identity.rs\nAgentIdentityAuth"]
            EXT_BEARER["external_bearer.rs\nBearerTokenRefresher"]
            REVOKE["revoke.rs\nrevoke_auth_tokens"]
            ERR["error.rs\n(réexports protocol)"]
            UTIL["util.rs\ntry_parse_error_message"]
        end

        subgraph default_client_mod["mod default_client (pub)"]
            DC["originator · User-Agent\nbuild_reqwest_client\ncreate_client"]
        end

        TELEMETRY["auth_env_telemetry.rs\nAuthEnvTelemetry"]
        DEVICE["device_code_auth.rs\nDeviceCode · run_device_code_login"]
        PKCE["pkce.rs\nPkceCodes · generate_pkce"]
        SERVER["server.rs\nLoginServer · run_login_server\nexchange_code_for_tokens"]
        TOKEN_DATA["token_data.rs\nTokenData · IdTokenInfo"]

        MANAGER --> STORAGE
        MANAGER --> AGENT_ID
        MANAGER --> EXT_BEARER
        MANAGER --> REVOKE
        MANAGER --> UTIL
        MANAGER --> TOKEN_DATA
        MANAGER --> DC
        AGENT_ID --> STORAGE
        SERVER --> PKCE
        SERVER --> TOKEN_DATA
        SERVER --> DC
        DEVICE --> PKCE
        DEVICE --> SERVER
        LIB --> MANAGER
        LIB --> TELEMETRY
        LIB --> DEVICE
        LIB --> SERVER
    end

    PROTO["coder-protocol\nSessionSource · PlanType\nRefreshTokenFailedError"]
    AI["coder-agent-identity\nregister_agent_task\ndecode_agent_identity_jwt\nfetch_agent_identity_jwks"]
    CLIENT_CRATE["coder-client\nCoderHttpClient\nbuild_reqwest_client_with_custom_ca"]

    MANAGER -.->|"utilise"| AI
    STORAGE -.->|"utilise"| AI
    MANAGER -.->|"utilise"| PROTO
    DC -.->|"utilise"| CLIENT_CRATE
    DC -.->|"utilise"| SERVER
```

---

## 6. Diagramme de flux (chargement de l'auth par priorité)

```mermaid
flowchart TD
    A["load_auth(coder_home, enable_api_key_env, mode, chatgpt_base_url)"] --> B{"enable_api_key_env\net AILIANCE_CODER_API_KEY présent ?"}
    B -->|oui| Z1["CoderAuth::from_api_key(api_key)"]
    B -->|non| C["Charge AuthDotJson depuis EphemeralAuthStorage"]
    C --> D{"Auth éphémère\ntrouvée ?"}
    D -->|oui| E["CoderAuth::from_auth_dot_json\n(mode Ephemeral)"]
    E --> Z2["Retourne Ok(Some(auth))"]
    D -->|non| F{"mode == Ephemeral ?"}
    F -->|oui| Z3["Retourne Ok(None)"]
    F -->|non| G{"AILIANCE_CODER_ACCESS_TOKEN\nprésent ?"}
    G -->|oui| H["fetch_agent_identity_jwks\ndecode_agent_identity_jwt (avec JWKS)\nAgentIdentityAuth::load (register_agent_task)"]
    H --> Z4["CoderAuth::AgentIdentity"]
    G -->|non| I["Charge AuthDotJson depuis storage persistant\n(File / Keyring / Auto)"]
    I --> J{"Auth persistante\ntrouvée ?"}
    J -->|non| Z3
    J -->|oui| K["CoderAuth::from_auth_dot_json\n(mode configuré)"]
    K --> Z2
```

---

## 7. Diagramme de séquence (connexion OAuth PKCE interactive)

```mermaid
sequenceDiagram
    participant CLI as "coder (binaire)"
    participant SRV as "run_login_server"
    participant Browser as "Navigateur"
    participant Auth as "auth.openai.com"
    participant CB as "process_request /auth/callback"
    participant Store as "AuthStorageBackend"
    participant Revoke as "revoke_auth_tokens"

    CLI->>SRV: run_login_server(opts)
    SRV->>SRV: generate_pkce() + generate_state()
    SRV->>SRV: bind_server(port 1455 / 1457)
    SRV->>Browser: open(authorize_url avec PKCE S256 + state)
    Browser->>Auth: GET /oauth/authorize?...
    Auth->>Browser: redirect → localhost:1455/auth/callback?code=X&state=Y
    Browser->>SRV: GET /auth/callback?code=X&state=Y
    SRV->>CB: process_request
    CB->>CB: valide state
    CB->>Auth: POST /oauth/token (authorization_code, code_verifier)
    Auth-->>CB: {id_token, access_token, refresh_token}
    CB->>CB: ensure_workspace_allowed
    CB->>Auth: POST /oauth/token (token-exchange → api_key) [best effort]
    CB->>Store: load_auth_dot_json (auth précédente)
    CB->>Store: save_auth (nouvelle auth, mode=Chatgpt)
    CB->>Revoke: revoke_auth_tokens(auth précédente) [best effort, background]
    CB-->>Browser: 302 → localhost:1455/success?id_token=...
    Browser->>SRV: GET /success
    SRV-->>Browser: 200 HTML (Connection: close)
    SRV-->>CLI: Ok(())
```

---

## 8. Points d'attention

- **Priorité de chargement de l'auth** : la fonction `load_auth` applique une
  cascade stricte (clé API env → éphémère → access-token env → persistant).
  Si `ChatgptAuthTokens` est actif en éphémère, il prend toujours la priorité
  sur toute auth persistante, même plus récente. Ce comportement est
  intentionnel (auth externe = prioritaire), mais peut surprendre lors du
  debug.

- **Machine à états `UnauthorizedRecovery`** : le nombre de tentatives de
  recovery est fixe (1 Reload → 1 RefreshToken pour managed, ou 1
  ExternalRefresh pour external). Le mode est déterminé à la construction ;
  si l'auth change entre la construction et `next()`, le mode peut être
  incohérent. Le `Semaphore` de `refresh_lock` empêche les refreshes
  concurrents mais pas la construction simultanée de plusieurs
  `UnauthorizedRecovery`.

- **Révocation best-effort** : `revoke_auth_tokens` est appelée de manière
  non-bloquante dans `persist_tokens_async` et `logout_with_revoke`. Un échec
  est loggé en warning mais n'empêche pas le login ni le logout. Le timeout
  est de 10 secondes. Si le `REVOKE_TOKEN_URL_OVERRIDE_ENV_VAR` pointe vers
  un endpoint différent de `REFRESH_TOKEN_URL_OVERRIDE_ENV_VAR`, la dérivation
  automatique dans `derive_revoke_token_endpoint` peut échouer silencieusement
  et utiliser l'URL de production.

- **Port du serveur callback** : `bind_server` essaie le port 1455, envoie
  `GET /cancel` à une instance précédente si le port est occupé, attend
  200 ms entre tentatives (10 max), puis bascule sur le port 1457. Les deux
  ports doivent être enregistrés dans la liste d'autorisation des redirect URIs
  Hydra. Un firewall bloquant 1455 et 1457 rend le login interactif impossible.

- **`send_response_with_disconnect`** : contourne un bug `tiny_http` où les
  connexions keep-alive ne sont pas fermées correctement. La réponse est écrite
  manuellement en TCP brut avec `Connection: close`. Toute mise à jour de
  `tiny_http` doit vérifier que ce comportement n'est pas devenu redondant.

- **Store éphémère global** : `EPHEMERAL_AUTH_STORE` est une `Mutex<HashMap>`
  globale scopée par un hash du `coder_home`. Dans les tests en parallèle,
  deux tests utilisant le même `coder_home` pourraient interférer. D'où
  l'usage de `serial_test` sur les tests concernant l'auth.

- **Originator singleton** : `ORIGINATOR` ne peut être initialisé qu'une seule
  fois (`AlreadyInitialized` sinon). L'env var
  `AILIANCE_CODER_INTERNAL_ORIGINATOR_OVERRIDE` prend toujours la priorité,
  même après initialisation via `set_default_originator`. Les tests modifiant
  `USER_AGENT_SUFFIX` doivent restaurer la valeur en sortie.

- **`unsafe` dans les tests** : plusieurs modules de test utilisent
  `env::set_var`/`remove_var` dans des blocs `unsafe` avec `serial_test` pour
  l'isolation. C'est la pratique acceptée pour les tests de variables d'env
  sous Rust stable, mais une migration vers des approches sans `unsafe` serait
  bénéfique si le projet adopte `std::env::set_var` stabilisé en safe Rust.
