# coder-rmcp-client

> Couche client MCP complète du workspace : initialise des connexions MCP vers
> des serveurs stdio, HTTP Streamable ou in-process, gère l'authentification
> OAuth (keyring + fichier de repli), le login interactif et le cycle de vie
> des processus stdio.

| | |
|---|---|
| **Couche** | 9 |
| **Type** | lib + bins |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-rmcp-client` est le **seul endroit du workspace** qui instancie un
client MCP côté orchestrateur. Il s'appuie sur le crate officiel `rmcp`
(rust-sdk du Model Context Protocol) et ajoute :

- **Trois modes de transport** : in-process (duplex stream Tokio), stdio (local
  ou via exécuteur distant), et HTTP Streamable (avec ou sans OAuth).
- **Gestion complète du cycle OAuth** : découverte des métadonnées
  (`/.well-known/oauth-authorization-server`), flux PKCE, callback HTTP local,
  persistance dans le keyring OS (avec repli vers
  `AILIANCE_CODER_HOME/.credentials.json`), rafraîchissement automatique avant
  expiration, suppression.
- **Service d'élicitation côté client** : le client peut recevoir des requêtes
  `elicitations/create` du serveur MCP et les transmettre à l'UI.
- **Récupération de session** : quand un serveur HTTP Streamable répond 404
  (session expirée), le client se re-initialise automatiquement une fois.
- **Lancement de processus stdio** : résolution de chemin portable
  (Windows/Unix), transmission des variables d'environnement, terminaison du
  groupe de processus (SIGTERM → SIGKILL avec délai de grâce sur Unix,
  `taskkill /T /F` sur Windows).

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas la logique MCP côté serveur (sauf dans les binaires de
  test).
- Elle n'expose pas de routes HTTP ni d'interface CLI.
- Elle n'implémente pas l'agent ni les outils Coder.

---

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-api` — `SharedAuthProvider` (en-tête d'autorisation Coder injectée
    dans les requêtes HTTP streamable).
  - `coder-client` — `maybe_build_rustls_client_config_with_custom_ca` (TLS
    personnalisé pour le client OAuth metadata).
  - `coder-config` — types `McpServerEnvVar`, `OAuthCredentialsStoreMode`.
  - `coder-exec-server` — traits `HttpClient`, `ExecBackend`, `ExecProcess`,
    `ExecParams`, types de streaming HTTP et d'événements de processus.
  - `coder-keyring-store` — `DefaultKeyringStore`, `KeyringStore` (abstraction
    du trousseau OS).
  - `coder-protocol` — `McpAuthStatus`, `ShellEnvironmentPolicyInherit`,
    variables d'environnement core Windows.
  - `coder-utils-home-dir` — `find_coder_home` (chemin du fichier de repli
    `.credentials.json`).
  - `coder-utils-pty` — `kill_process_group`, `terminate_process_group`
    (terminaison de groupe de processus Unix).

- **Dépendances internes (dev uniquement)** :
  - `coder-utils-cargo-bin` — localisation des binaires de test compilés.

- **Dépendances externes notables** :
  - `rmcp` (features `auth`, `client`, `server`, `transport-child-process`,
    `transport-streamable-http-client-reqwest`, `transport-async-rw`, `macros`,
    `schemars`, `base64`) — SDK MCP officiel Rust.
  - `oauth2` v5 — flux PKCE, types `AccessToken`, `RefreshToken`, `Scope`.
  - `keyring` (features selon la plateforme) — macOS Keychain, Windows
    Credential Manager, DBus Secret Service Linux/BSD.
  - `reqwest` v0.13 — client HTTP pour les transports streamable et OAuth.
  - `tiny_http` — serveur HTTP local de callback OAuth.
  - `sha2` — empreinte SHA-256 pour la clé de stockage OAuth et l'identifiant
    de callback.
  - `base64` — encodage URL-safe de l'identifiant de callback.
  - `sse-stream` — parsing du flux SSE dans l'adaptateur HTTP.
  - `axum` — serveur HTTP dans les binaires de test.
  - `webbrowser` — ouverture du navigateur lors du login OAuth interactif.
  - `which` — résolution d'extension `.cmd`/`.bat` sur Windows.
  - `urlencoding`, `serde`, `serde_json`, `tokio`, `tracing`, `thiserror`,
    `futures`, `anyhow`, `bytes`.

- **Crates dépendantes** (qui utilisent `coder-rmcp-client`) :
  - `coder-app-server` — gestion de serveurs MCP distants depuis l'app-server.
  - `coder-cli` — commandes `mcp login`, `mcp logout`, `mcp list`, etc.
  - `coder-core` — orchestration des sessions MCP dans le cœur agent.
  - `coder-mcp` — bibliothèque MCP de plus haut niveau.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare tous les modules ; réexporte l'API publique. |
| `rmcp_client` | `pub(crate)` | `RmcpClient` : état de connexion, opérations MCP, récupération de session, gestion élicitation. |
| `auth_status` | `pub(crate)` | Détermination du statut d'authentification d'un serveur HTTP Streamable ; découverte OAuth RFC 8414. |
| `oauth` | `pub(crate)` | Chargement/sauvegarde/suppression de tokens OAuth (keyring + fichier) ; `OAuthPersistor` (persistance et rafraîchissement automatique). |
| `perform_oauth_login` | `pub(crate)` | Flux OAuth interactif complet (PKCE, callback local, stockage) ; mode URL-retournée (`perform_oauth_login_return_url`). |
| `stdio_server_launcher` | `pub(crate)` | Trait `StdioServerLauncher` ; `LocalStdioServerLauncher` (processus enfant local) ; `ExecutorStdioServerLauncher` (via API `ExecBackend`). |
| `executor_process_transport` | `pub(super)` | `ExecutorProcessTransport` : transport rmcp sur un processus géré par l'exécuteur (push d'événements → JSON-RPC ligne). |
| `http_client_adapter` | `pub(crate)` | `StreamableHttpClientAdapter` : implémente `StreamableHttpClient` sur `Arc<dyn HttpClient>`. |
| `http_client_adapter::www_authenticate` | privé | Parsing RFC 9110/6750 du header `WWW-Authenticate` (challenge Bearer insufficient_scope). |
| `elicitation_client_service` | `pub(crate)` | `ElicitationClientService` : implémente `rmcp::Service<RoleClient>` ; route `elicitations/create` vers le callback UI. |
| `logging_client_handler` | `pub(crate)` | `LoggingClientHandler` : implémente `rmcp::ClientHandler` ; formate les notifications serveur en logs `tracing`. |
| `in_process_transport` | `pub(crate)` | Trait `InProcessTransportFactory` : fabrique de `DuplexStream` pour les serveurs MCP embarqués. |
| `program_resolver` | `pub(crate)` | Résolution d'exécutable portable (no-op Unix, `which` Windows). |
| `utils` | `pub(crate)` | Construction de l'environnement de processus stdio (`DEFAULT_ENV_VARS`) ; construction des en-têtes HTTP par défaut. |
| `bin/rmcp_test_server` | binaire | Serveur MCP minimaliste pour les tests manuels. |
| `bin/test_stdio_server` | binaire | Serveur MCP stdio pour les tests d'intégration (outils `sync`, `echo` ; ressources memo ; fichier PID). |
| `bin/test_streamable_http_server` | binaire | Serveur MCP HTTP Streamable pour les tests d'intégration (injection de pannes HTTP). |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `RmcpClient` | **pub** | `rmcp_client` | Client MCP principal : état de connexion, opérations, récupération OAuth. |
| `Elicitation` | **pub** (type alias) | `rmcp_client` | Alias de `rmcp::model::CreateElicitationRequestParams`. |
| `ElicitationResponse` | **pub** | `rmcp_client` | Réponse à une demande d'élicitation (`action`, `content`, `meta`). |
| `SendElicitation` | **pub** (type alias) | `rmcp_client` | `Box<dyn Fn(RequestId, Elicitation) -> BoxFuture<Result<ElicitationResponse>> + Send + Sync>`. |
| `ToolWithConnectorId` | **pub** | `rmcp_client` | Outil MCP augmenté des métadonnées de connecteur (`connector_id`, `connector_name`, `connector_description`). |
| `ListToolsWithConnectorIdResult` | **pub** | `rmcp_client` | Résultat paginé de `list_tools_with_connector_ids`. |
| `ElicitationPauseState` | `pub(crate)` | `rmcp_client` | Compteur d'élicitations actives ; canal `watch` pour suspendre le timeout. |
| `ElicitationPauseGuard` | `pub(crate)` | `rmcp_client` | Guard RAII : décrémente `ElicitationPauseState` à la destruction. |
| `PendingTransport` | privé | `rmcp_client` | Enum des transports en attente d'initialisation (InProcess, Stdio, StreamableHttp, StreamableHttpWithOAuth). |
| `ClientState` | privé | `rmcp_client` | Enum état machine du client (Connecting, Ready, Closed). |
| `TransportRecipe` | privé | `rmcp_client` | Paramètres de reconstruction d'un transport (clone-able, utilisé pour la récupération de session). |
| `InitializeContext` | privé | `rmcp_client` | Sauvegarde des paramètres d'initialisation pour la re-connexion. |
| `ClientOperationError` | privé | `rmcp_client` | Enum erreur interne (ServiceError, Timeout). |
| `StreamableHttpOAuthDiscovery` | **pub** | `auth_status` | Résultat de la découverte OAuth d'un serveur HTTP Streamable (`scopes_supported`). |
| `OAuthDiscoveryMetadata` | privé | `auth_status` | DTO de désérialisation du document de métadonnées OAuth (`/.well-known/…`). |
| `StoredOAuthTokens` | **pub** | `oauth` | Tokens OAuth persistés (`server_name`, `url`, `client_id`, `token_response`, `expires_at`). |
| `WrappedOAuthTokenResponse` | **pub** | `oauth` | Wrapper autour de `OAuthTokenResponse` (implémente `PartialEq` via JSON). |
| `OAuthPersistor` | `pub(crate)` | `oauth` | Persistance et rafraîchissement automatique des tokens OAuth liés à un `AuthorizationManager`. |
| `OAuthPersistorInner` | privé | `oauth` | Données internes de `OAuthPersistor` (server_name, url, manager, store_mode, last_credentials). |
| `FallbackTokenEntry` | privé | `oauth` | Entrée dans le fichier JSON de repli `.credentials.json`. |
| `OAuthProviderError` | **pub** | `perform_oauth_login` | Erreur retournée par le fournisseur OAuth via le callback (error + error_description). |
| `OauthLoginHandle` | **pub** | `perform_oauth_login` | Handle d'un login OAuth asynchrone : URL d'autorisation + récepteur de complétion. |
| `OauthLoginFlow` | privé | `perform_oauth_login` | Flux OAuth interne (serveur callback, état OAuth, timeout). |
| `OauthHeaders` | privé | `perform_oauth_login` | Regroupement des en-têtes HTTP et des en-têtes lus depuis l'environnement. |
| `CallbackServerGuard` | privé | `perform_oauth_login` | Guard RAII : débloque le serveur HTTP callback à la destruction. |
| `OauthCallbackResult` | privé | `perform_oauth_login` | Code et état CSRF extraits du callback OAuth. |
| `CallbackResult` | privé | `perform_oauth_login` | Enum résultat du callback (Success, Error). |
| `CallbackOutcome` | privé | `perform_oauth_login` | Enum résultat du parsing de l'URL de callback (Success, Error, Invalid). |
| `StdioServerLauncher` | **pub** (trait scellé) | `stdio_server_launcher` | Trait : lance un serveur MCP stdio et retourne un `StdioServerTransport`. |
| `StdioServerCommand` | **pub** | `stdio_server_launcher` | Paramètres de la commande stdio (program, args, env, env_vars, cwd). |
| `StdioServerTransport` | **pub** | `stdio_server_launcher` | Transport rmcp wrappant un processus local ou exécuteur ; implémente `Transport<RoleClient>`. |
| `StdioServerTransportInner` | privé | `stdio_server_launcher` | Enum des variantes de transport (Local/`TokioChildProcess`, Executor/`ExecutorProcessTransport`). |
| `LocalStdioServerLauncher` | **pub** | `stdio_server_launcher` | Lance les serveurs MCP comme processus enfants locaux. |
| `ExecutorStdioServerLauncher` | **pub** | `stdio_server_launcher` | Lance les serveurs MCP via l'API `ExecBackend` de l'exécuteur. |
| `StdioServerProcessHandle` | `pub(crate)` | `stdio_server_launcher` | Référence partagée (`Arc`) vers un processus stdio (local ou exécuteur) ; termine le groupe de processus. |
| `StdioServerProcessHandleInner` | privé | `stdio_server_launcher` | Données internes de `StdioServerProcessHandle` (program_name, kind, terminated). |
| `StdioServerProcessKind` | privé | `stdio_server_launcher` | Enum : Local (`Option<LocalProcessTerminator>`) ou Executor (`Arc<dyn ExecProcess>`). |
| `LocalProcessTerminator` | privé | `stdio_server_launcher` | Terminaison du groupe de processus local (platform-specific : Unix/Windows/autre). |
| `ExecutorProcessTransport` | `pub(super)` | `executor_process_transport` | Transport rmcp sur un processus exécuteur : stdin/stdout JSON-RPC ligne, stderr log-only, récupération de lag. |
| `StreamableHttpClientAdapter` | `pub(crate)` | `http_client_adapter` | Implémente `StreamableHttpClient` sur `Arc<dyn HttpClient>` + en-têtes par défaut + auth Coder. |
| `StreamableHttpClientAdapterError` | `pub(crate)` | `http_client_adapter` | Enum erreur de l'adaptateur (SessionExpired404, HttpRequest, Header). |
| `InsufficientScopeChallenge` | `pub(super)` | `www_authenticate` | Header `WWW-Authenticate` + scope requis extrait du challenge Bearer. |
| `BearerInsufficientScope` | privé | `www_authenticate` | Résultat intermédiaire du parsing (scope requis). |
| `BearerChallenge` | privé | `www_authenticate` | Accumulateur des paramètres du challenge Bearer. |
| `Parameter` | privé | `www_authenticate` | Enum état d'un paramètre d'auth (Missing, Value, Invalid). |
| `ElicitationClientService` | `pub(crate)` | `elicitation_client_service` | Implémente `rmcp::Service<RoleClient>` ; route `elicitations/create` + délègue les autres requêtes à `LoggingClientHandler`. |
| `CreateElicitationResultWithMeta` | privé | `elicitation_client_service` | DTO de sérialisation de la réponse d'élicitation avec support du champ `_meta`. |
| `LoggingClientHandler` | `pub(crate)` | `logging_client_handler` | Implémente `rmcp::ClientHandler` ; traduit les notifications MCP en entrées `tracing`. |
| `InProcessTransportFactory` | **pub** (trait) | `in_process_transport` | Trait : crée un `DuplexStream` côté client pour un serveur MCP embarqué. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `RmcpClient::new_in_process_client(factory) -> io::Result<Self>` | **pub** | `rmcp_client` | Crée un client MCP in-process. |
| `RmcpClient::new_stdio_client(program, args, env, env_vars, cwd, launcher) -> io::Result<Self>` | **pub** | `rmcp_client` | Crée un client MCP stdio. |
| `RmcpClient::new_streamable_http_client(server_name, url, bearer_token, http_headers, env_http_headers, store_mode, http_client, auth_provider) -> Result<Self>` | **pub** | `rmcp_client` | Crée un client MCP HTTP Streamable (avec détection OAuth automatique). |
| `RmcpClient::initialize(params, timeout, send_elicitation) -> Result<InitializeResult>` | **pub** | `rmcp_client` | Effectue le handshake MCP et passe à l'état Ready. |
| `RmcpClient::list_tools(params, timeout) -> Result<ListToolsResult>` | **pub** | `rmcp_client` | Liste les outils MCP disponibles. |
| `RmcpClient::list_tools_with_connector_ids(params, timeout) -> Result<ListToolsWithConnectorIdResult>` | **pub** | `rmcp_client` | Liste les outils avec métadonnées de connecteur extraites du champ `_meta`. |
| `RmcpClient::list_resources(params, timeout) -> Result<ListResourcesResult>` | **pub** | `rmcp_client` | Liste les ressources MCP disponibles. |
| `RmcpClient::list_resource_templates(params, timeout) -> Result<ListResourceTemplatesResult>` | **pub** | `rmcp_client` | Liste les templates de ressources MCP. |
| `RmcpClient::read_resource(params, timeout) -> Result<ReadResourceResult>` | **pub** | `rmcp_client` | Lit le contenu d'une ressource MCP. |
| `RmcpClient::call_tool(name, arguments, meta, timeout) -> Result<CallToolResult>` | **pub** | `rmcp_client` | Appelle un outil MCP avec gestion du `_meta` JSON-RPC. |
| `RmcpClient::send_custom_notification(method, params) -> Result<()>` | **pub** | `rmcp_client` | Envoie une notification JSON-RPC personnalisée. |
| `RmcpClient::send_custom_request(method, params) -> Result<ServerResult>` | **pub** | `rmcp_client` | Envoie une requête JSON-RPC personnalisée. |
| `RmcpClient::shutdown() -> ()` | **pub** | `rmcp_client` | Arrête le transport et le processus stdio éventuel. |
| `RmcpClient::service()` | privé | `rmcp_client` | Retourne le `RunningService` depuis l'état Ready. |
| `RmcpClient::oauth_persistor()` | privé | `rmcp_client` | Retourne l'`OAuthPersistor` depuis l'état Ready. |
| `RmcpClient::persist_oauth_tokens()` | privé | `rmcp_client` | Persiste les tokens OAuth si nécessaire (appelé après chaque opération). |
| `RmcpClient::refresh_oauth_if_needed()` | privé | `rmcp_client` | Rafraîchit les tokens OAuth si proches de l'expiration. |
| `RmcpClient::create_pending_transport(recipe)` | privé | `rmcp_client` | Construit un `PendingTransport` depuis une `TransportRecipe`. |
| `RmcpClient::connect_pending_transport(transport, service, timeout)` | privé | `rmcp_client` | Connecte un `PendingTransport` et retourne le `RunningService`. |
| `RmcpClient::run_service_operation(label, timeout, operation)` | privé | `rmcp_client` | Exécute une opération avec récupération automatique sur 404. |
| `RmcpClient::run_service_operation_once(service, label, timeout, pause_state, operation)` | privé | `rmcp_client` | Exécute une opération une fois avec timeout pausable. |
| `RmcpClient::is_session_expired_404(error) -> bool` | privé | `rmcp_client` | Détecte si une erreur est un `SessionExpired404`. |
| `RmcpClient::reinitialize_after_session_expiry(failed_service)` | privé | `rmcp_client` | Re-initialise le client après expiration de session HTTP. |
| `RmcpClient::meta_string(meta, key) -> Option<String>` | privé | `rmcp_client` | Extrait une chaîne depuis le champ `_meta` rmcp. |
| `active_time_timeout(duration, pause_state, operation)` | privé | `rmcp_client` | Timeout pausable : le temps ne s'écoule pas pendant une élicitation active. |
| `create_oauth_transport_and_runtime(server_name, url, tokens, store_mode, headers, http_client)` | privé | `rmcp_client` | Construit un transport HTTP avec `AuthClient` rmcp + `OAuthPersistor`. |
| `ElicitationPauseState::new()` | `pub(crate)` | `rmcp_client` | Crée un nouvel état de pause. |
| `ElicitationPauseState::enter() -> ElicitationPauseGuard` | `pub(crate)` | `rmcp_client` | Incrémente le compteur et envoie `true` sur le canal watch. |
| `ElicitationPauseState::subscribe() -> watch::Receiver<bool>` | privé | `rmcp_client` | S'abonne aux changements d'état de pause. |
| `determine_streamable_http_auth_status(server_name, url, bearer_token_env_var, http_headers, env_http_headers, store_mode) -> Result<McpAuthStatus>` | **pub** | `auth_status` | Détermine le statut d'auth d'un serveur HTTP Streamable. |
| `supports_oauth_login(url) -> Result<bool>` | **pub** | `auth_status` | Vérifie si un serveur HTTP annonce le support OAuth. |
| `discover_streamable_http_oauth(url, http_headers, env_http_headers) -> Result<Option<StreamableHttpOAuthDiscovery>>` | **pub** | `auth_status` | Interroge `/.well-known/oauth-authorization-server` pour découvrir OAuth. |
| `discover_streamable_http_oauth_with_headers(url, headers)` | privé | `auth_status` | Variante interne avec `HeaderMap` déjà construit. |
| `discovery_paths(base_path) -> Vec<String>` | privé | `auth_status` | Génère les URLs candidates de découverte OAuth (RFC 8414 §3.1). |
| `normalize_scopes(scopes_supported)` | privé | `auth_status` | Déduplique et nettoie les scopes OAuth. |
| `load_oauth_tokens(server_name, url, store_mode) -> Result<Option<StoredOAuthTokens>>` | `pub(crate)` | `oauth` | Charge les tokens OAuth depuis le keyring ou le fichier. |
| `has_oauth_tokens(server_name, url, store_mode) -> Result<bool>` | `pub(crate)` | `oauth` | Vérifie si des tokens existent pour ce serveur. |
| `save_oauth_tokens(server_name, tokens, store_mode) -> Result<()>` | **pub** | `oauth` | Sauvegarde les tokens OAuth. |
| `delete_oauth_tokens(server_name, url, store_mode) -> Result<bool>` | **pub** | `oauth` | Supprime les tokens OAuth (keyring + fichier). |
| `OAuthPersistor::new(server_name, url, auth_manager, store_mode, initial_credentials)` | `pub(crate)` | `oauth` | Crée un persistor lié à un `AuthorizationManager`. |
| `OAuthPersistor::persist_if_needed() -> Result<()>` | `pub(crate)` | `oauth` | Persiste si les credentials ont changé depuis la dernière sauvegarde. |
| `OAuthPersistor::refresh_if_needed() -> Result<()>` | `pub(crate)` | `oauth` | Rafraîchit les tokens si expiration imminente (skew de 30 s). |
| `compute_expires_at_millis(response) -> Option<u64>` | `pub(crate)` | `oauth` | Calcule le timestamp d'expiration absolu en millisecondes. |
| `load_oauth_tokens_from_keyring(store, server_name, url)` | privé | `oauth` | Lit depuis le keyring et désérialise. |
| `load_oauth_tokens_from_file(server_name, url)` | privé | `oauth` | Lit depuis `.credentials.json`. |
| `save_oauth_tokens_to_file(tokens)` | privé | `oauth` | Écrit dans `.credentials.json` (permissions 0o600 sur Unix). |
| `delete_oauth_tokens_from_keyring_and_file(store, store_mode, server_name, url)` | privé | `oauth` | Supprime des deux stockages. |
| `compute_store_key(server_name, url) -> Result<String>` | privé | `oauth` | Clé SHA-256 (16 hex) préfixée du nom de serveur. |
| `token_needs_refresh(expires_at) -> bool` | privé | `oauth` | Vrai si expiration dans moins de 30 s. |
| `perform_oauth_login(server_name, server_url, store_mode, http_headers, env_http_headers, scopes, oauth_client_id, oauth_resource, callback_port, callback_url) -> Result<()>` | **pub** | `perform_oauth_login` | Flux OAuth interactif avec ouverture du navigateur. |
| `perform_oauth_login_silent(…) -> Result<()>` | **pub** | `perform_oauth_login` | Idem sans affichage de l'URL dans stdout. |
| `perform_oauth_login_return_url(…, timeout_secs, …) -> Result<OauthLoginHandle>` | **pub** | `perform_oauth_login` | Retourne l'URL d'autorisation sans bloquer ; complétion via `OauthLoginHandle`. |
| `OauthLoginHandle::authorization_url() -> &str` | **pub** | `perform_oauth_login` | URL d'autorisation OAuth à présenter à l'utilisateur. |
| `OauthLoginHandle::into_parts() -> (String, oneshot::Receiver<Result<()>>)` | **pub** | `perform_oauth_login` | Décompose le handle. |
| `OauthLoginHandle::wait() -> Result<()>` | **pub** | `perform_oauth_login` | Attend la complétion du login. |
| `OauthLoginFlow::new(…)` | privé | `perform_oauth_login` | Démarre le serveur callback, lance l'autorisation, calcule l'URL. |
| `OauthLoginFlow::finish(emit_browser_url) -> Result<()>` | privé | `perform_oauth_login` | Attend le callback, échange le code, stocke les tokens. |
| `OauthLoginFlow::spawn() -> oneshot::Receiver<Result<()>>` | privé | `perform_oauth_login` | Lance `finish` en arrière-plan et retourne un récepteur. |
| `start_authorization(server_url, http_client, scopes, redirect_uri, oauth_client_id) -> Result<OAuthState>` | privé | `perform_oauth_login` | Découverte OAuth + configuration du client (avec ou sans `client_id` explicite). |
| `parse_oauth_callback(path, expected_callback_path) -> CallbackOutcome` | privé | `perform_oauth_login` | Parse l'URL de callback OAuth. |
| `callback_id_from_server_url(server_url) -> Result<String>` | privé | `perform_oauth_login` | Identifiant unique 12-char (SHA-256 base64url) lié à l'URL du serveur. |
| `LocalStdioServerLauncher::new(fallback_cwd) -> Self` | **pub** | `stdio_server_launcher` | Crée le launcher local. |
| `LocalStdioServerLauncher::launch_server(command, fallback_cwd) -> io::Result<StdioServerTransport>` | privé | `stdio_server_launcher` | Lance le processus enfant, redirige stderr vers tracing. |
| `ExecutorStdioServerLauncher::new(exec_backend) -> Self` | **pub** | `stdio_server_launcher` | Crée le launcher via exécuteur. |
| `ExecutorStdioServerLauncher::launch_server(command, exec_backend) -> io::Result<StdioServerTransport>` | privé | `stdio_server_launcher` | Lance via `ExecBackend::start`, construit `ExecutorProcessTransport`. |
| `ExecutorStdioServerLauncher::remote_env_policy(remote_env_vars) -> ExecEnvPolicy` | privé | `stdio_server_launcher` | Construit la politique d'environnement pour le processus distant. |
| `StdioServerProcessHandle::terminate() -> io::Result<()>` | `pub(crate)` | `stdio_server_launcher` | Termine le processus (idempotent, atomic). |
| `StdioServerProcessHandle::executor(program_name, process) -> Self` | `pub(crate)` | `stdio_server_launcher` | Crée un handle pour un processus exécuteur. |
| `ExecutorProcessTransport::new(process, program_name) -> Self` | `pub(super)` | `executor_process_transport` | Crée le transport ; souscrit aux événements avant de retourner. |
| `ExecutorProcessTransport::next_process_id() -> ProcessId` | `pub(super)` | `executor_process_transport` | ID logique monotone `mcp-stdio-N`. |
| `ExecutorProcessTransport::receive_message()` | privé | `executor_process_transport` | Boucle d'événements : accumule stdout, retourne un message JSON-RPC complet. |
| `ExecutorProcessTransport::take_stdout_message(allow_partial)` | privé | `executor_process_transport` | Extrait un message complet du buffer stdout. |
| `ExecutorProcessTransport::push_stderr(bytes)` | privé | `executor_process_transport` | Bufférise stderr et log ligne par ligne. |
| `ExecutorProcessTransport::recover_lagged_events()` | privé | `executor_process_transport` | Récupère les événements manqués via `process.read(cursor)`. |
| `StreamableHttpClientAdapter::new(http_client, default_headers, auth_provider) -> Self` | `pub(crate)` | `http_client_adapter` | Crée l'adaptateur. |
| `StreamableHttpClientAdapter::post_message(…)` | `pub` (impl trait) | `http_client_adapter` | POST JSON-RPC ; gère 404 (session expirée), 401 (auth requise), 403 (scope insuffisant). |
| `StreamableHttpClientAdapter::delete_session(…)` | `pub` (impl trait) | `http_client_adapter` | DELETE de session (ignore 405 METHOD_NOT_ALLOWED). |
| `StreamableHttpClientAdapter::get_stream(…)` | `pub` (impl trait) | `http_client_adapter` | GET SSE ; vérifie le Content-Type. |
| `StreamableHttpClientAdapter::add_auth_headers(headers)` | privé | `http_client_adapter` | Ajoute les en-têtes Coder si `auth_provider` présent. |
| `insufficient_scope_challenge(headers) -> Option<InsufficientScopeChallenge>` | `pub(super)` | `www_authenticate` | Détecte un challenge Bearer `insufficient_scope` parmi les headers `WWW-Authenticate`. |
| `parse_bearer_insufficient_scope(header)` | privé | `www_authenticate` | Parsing complet du challenge Bearer (RFC 9110/6750). |
| `ElicitationClientService::new(client_info, send_elicitation, pause_state) -> Self` | `pub(crate)` | `elicitation_client_service` | Crée le service d'élicitation. |
| `ElicitationClientService::create_elicitation(request, context)` | privé | `elicitation_client_service` | Pause le timeout et appelle `send_elicitation`. |
| `LoggingClientHandler::new(client_info, send_elicitation) -> Self` | `pub(crate)` | `logging_client_handler` | Crée le handler de log. |
| `InProcessTransportFactory::open() -> BoxFuture<io::Result<DuplexStream>>` | **pub** (trait) | `in_process_transport` | Ouvre un nouveau stream duplex. |
| `program_resolver::resolve(program, env, cwd) -> io::Result<OsString>` | `pub(crate)` | `program_resolver` | Unix : retourne tel quel ; Windows : résout via `which`. |
| `utils::create_env_for_mcp_server(extra_env, env_vars) -> Result<HashMap<OsString, OsString>>` | `pub(crate)` | `utils` | Construit l'environnement d'un serveur stdio local (whitelist + overrides). |
| `utils::create_env_overlay_for_remote_mcp_server(extra_env, env_vars) -> HashMap<…>` | `pub(crate)` | `utils` | Construit l'overlay d'environnement pour un serveur stdio distant. |
| `utils::remote_mcp_env_var_names(env_vars) -> Vec<String>` | `pub(crate)` | `utils` | Extrait les noms des variables avec `source = "remote"`. |
| `utils::build_default_headers(http_headers, env_http_headers) -> Result<HeaderMap>` | `pub(crate)` | `utils` | Construit les en-têtes HTTP par défaut (statiques + lus depuis l'environnement). |
| `utils::apply_default_headers(builder, headers) -> ClientBuilder` | `pub(crate)` | `utils` | Applique les en-têtes par défaut à un `reqwest::ClientBuilder`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DISCOVERY_TIMEOUT` | privé | `auth_status` | `Duration::from_secs(5)` — timeout des requêtes de découverte OAuth. |
| `OAUTH_DISCOVERY_HEADER` | privé | `auth_status` | `"MCP-Protocol-Version"` — header envoyé lors de la découverte. |
| `OAUTH_DISCOVERY_VERSION` | privé | `auth_status` | `"2024-11-05"` — version annoncée lors de la découverte. |
| `KEYRING_SERVICE` | privé | `oauth` | `"Coder MCP Credentials"` — nom du service keyring. |
| `REFRESH_SKEW_MILLIS` | privé | `oauth` | `30_000` — délai anticipé de rafraîchissement (30 s). |
| `FALLBACK_FILENAME` | privé | `oauth` | `".credentials.json"` — nom du fichier de repli. |
| `MCP_SERVER_TYPE` | privé | `oauth` | `"http"` — discriminant de type dans la clé de stockage. |
| `DEFAULT_OAUTH_TIMEOUT_SECS` | privé | `perform_oauth_login` | `300` — timeout par défaut du flux OAuth interactif. |
| `EVENT_STREAM_MIME_TYPE` | privé | `http_client_adapter` | `"text/event-stream"` |
| `JSON_MIME_TYPE` | privé | `http_client_adapter` | `"application/json"` |
| `HEADER_SESSION_ID` | privé | `http_client_adapter` | `"Mcp-Session-Id"` |
| `NON_JSON_RESPONSE_BODY_PREVIEW_BYTES` | privé | `http_client_adapter` | `8_192` — limite du preview de réponse non-JSON dans les erreurs. |
| `MCP_PROGRESS_TOKEN_META_KEY` | privé | `elicitation_client_service` | `"progressToken"` — clé filtrée du `_meta` avant transmission à l'UI. |
| `PROCESS_COUNTER` | privé | `executor_process_transport` | `AtomicUsize` — compteur monotone pour les IDs de processus. |
| `PROCESS_GROUP_TERM_GRACE_PERIOD` | privé (unix) | `stdio_server_launcher` | `Duration::from_secs(2)` — délai entre SIGTERM et SIGKILL du groupe. |
| `DEFAULT_ENV_VARS` (unix) | `pub(crate)` | `utils` | `["HOME", "LOGNAME", "PATH", "SHELL", "USER", "__CF_USER_TEXT_ENCODING", "LANG", "LC_ALL", "TERM", "TMPDIR", "TZ"]` |
| `DEFAULT_ENV_VARS` (windows) | `pub(crate)` | `utils` | Réexport de `coder_protocol::shell_environment::WINDOWS_CORE_ENV_VARS`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `StreamableHttpOAuthDiscovery` | `auth_status` |
| `determine_streamable_http_auth_status` | `auth_status` |
| `discover_streamable_http_oauth` | `auth_status` |
| `supports_oauth_login` | `auth_status` |
| `McpAuthStatus` | `coder_protocol::protocol` |
| `InProcessTransportFactory` | `in_process_transport` |
| `StoredOAuthTokens` | `oauth` |
| `WrappedOAuthTokenResponse` | `oauth` |
| `delete_oauth_tokens` | `oauth` |
| `save_oauth_tokens` | `oauth` |
| `OAuthProviderError` | `perform_oauth_login` |
| `OauthLoginHandle` | `perform_oauth_login` |
| `perform_oauth_login` | `perform_oauth_login` |
| `perform_oauth_login_return_url` | `perform_oauth_login` |
| `perform_oauth_login_silent` | `perform_oauth_login` |
| `ElicitationAction` | `rmcp::model` |
| `Elicitation` | `rmcp_client` |
| `ElicitationResponse` | `rmcp_client` |
| `ListToolsWithConnectorIdResult` | `rmcp_client` |
| `RmcpClient` | `rmcp_client` |
| `SendElicitation` | `rmcp_client` |
| `ToolWithConnectorId` | `rmcp_client` |
| `ExecutorStdioServerLauncher` | `stdio_server_launcher` |
| `LocalStdioServerLauncher` | `stdio_server_launcher` |
| `StdioServerLauncher` | `stdio_server_launcher` |

---

## 5. Diagramme d'architecture (modules et relations)

```mermaid
graph TD
    LIB["lib.rs (racine)"]

    subgraph "Client MCP"
        RC["rmcp_client\nRmcpClient"]
        ECS["elicitation_client_service\nElicitationClientService"]
        LCH["logging_client_handler\nLoggingClientHandler"]
    end

    subgraph "Transports"
        IPT["in_process_transport\nInProcessTransportFactory"]
        SSL["stdio_server_launcher\nStdioServerLauncher\nLocalStdioServerLauncher\nExecutorStdioServerLauncher"]
        EPT["executor_process_transport\nExecutorProcessTransport"]
        HCA["http_client_adapter\nStreamableHttpClientAdapter"]
        WWW["www_authenticate\ninsufficientScopeChallenge"]
    end

    subgraph "OAuth"
        AS["auth_status\ndetermine_streamable_http_auth_status\ndiscover_streamable_http_oauth"]
        OA["oauth\nOAuthPersistor\nStoredOAuthTokens"]
        POL["perform_oauth_login\nOauthLoginFlow\nOauthLoginHandle"]
    end

    subgraph "Utilitaires"
        UT["utils\ncreate_env_for_mcp_server\nbuild_default_headers"]
        PR["program_resolver\nresolve"]
    end

    LIB --> RC
    LIB --> AS
    LIB --> OA
    LIB --> POL
    LIB --> SSL
    LIB --> IPT

    RC --> ECS
    RC --> LCH
    RC --> SSL
    RC --> IPT
    RC --> HCA
    RC --> OA

    ECS --> LCH
    SSL --> EPT
    SSL --> PR
    SSL --> UT
    HCA --> WWW
    OA --> UT
    POL --> OA
    AS --> OA

    RC -->|"rmcp::service::serve_client"| RMCP["crate rmcp"]
    HCA -->|"StreamableHttpClient"| RMCP
    ECS -->|"Service RoleClient"| RMCP
    LCH -->|"ClientHandler"| RMCP
    EPT -->|"Transport RoleClient"| RMCP
```

---

## 6. Diagramme de flux (cycle de vie d'un client HTTP Streamable avec OAuth)

```mermaid
flowchart LR
    A["new_streamable_http_client()"] --> B{"Tokens OAuth\nexistants ?"}
    B -->|oui| C["create_oauth_transport_and_runtime()\nAuthClient + OAuthPersistor"]
    B -->|non| D["StreamableHttpClientTransport\nbasique (bearer / aucun)"]
    C --> E["PendingTransport::StreamableHttpWithOAuth"]
    D --> F["PendingTransport::StreamableHttp"]

    E --> G["initialize()\nconnect_pending_transport()"]
    F --> G

    G --> H["rmcp::service::serve_client()\nHandshake MCP"]
    H --> I["ClientState::Ready"]

    I --> J["call_tool / list_tools / …"]
    J --> K["refresh_oauth_if_needed()"]
    K --> L["run_service_operation()"]
    L -->|"OK"| M["persist_oauth_tokens()"]
    L -->|"404 session expirée"| N["reinitialize_after_session_expiry()"]
    N --> O["create_pending_transport() nouveau"]
    O --> H
    N --> L
    M --> P["Résultat retourné"]
```

---

## 7. Diagramme de séquence (flux OAuth interactif via `perform_oauth_login_return_url`)

```mermaid
sequenceDiagram
    participant Appelant as "Appelant (CLI / app-server)"
    participant Flow as "OauthLoginFlow"
    participant CB as "Serveur callback (tiny_http)"
    participant Srv as "Serveur MCP OAuth"
    participant Nav as "Navigateur utilisateur"
    participant KR as "Keyring / fichier"

    Appelant->>Flow: perform_oauth_login_return_url(server_url, scopes, …)
    Flow->>CB: Server::http(bind_addr) — écoute sur port local
    Flow->>Srv: GET /.well-known/oauth-authorization-server (découverte)
    Srv-->>Flow: metadata (authorization_endpoint, token_endpoint)
    Flow->>Flow: OAuthState::start_authorization(scopes, redirect_uri)
    Flow-->>Appelant: OauthLoginHandle (authorization_url)

    Appelant->>Nav: ouvre authorization_url
    Nav->>Srv: GET /oauth/authorize?…
    Srv-->>Nav: page de consentement
    Nav->>CB: GET /callback/{id}?code=CODE&state=STATE
    CB-->>Nav: "Authentication complete"
    CB->>Flow: CallbackResult::Success(code, state)

    Flow->>Srv: POST /oauth/token (échange code → tokens)
    Srv-->>Flow: access_token, refresh_token, expires_in
    Flow->>KR: save_oauth_tokens(StoredOAuthTokens)
    Flow-->>Appelant: OauthLoginHandle::wait() -> Ok(())
```

---

## 8. Points d'attention

**Timeout pausable lors des élicitations.** La fonction `active_time_timeout`
suspend l'écoulement du temps quand `ElicitationPauseState` est actif (un ou
plusieurs `ElicitationPauseGuard` en vie). Cela évite que les outils MCP
timeout pendant que l'utilisateur répond à une question interactive. Le canal
`watch` est créé dans `ElicitationPauseState::new` et les receivers sont
distribués via `subscribe()`.

**Récupération de session HTTP Streamable (404).** Quand `post_message`
reçoit un `SessionExpired404`, `run_service_operation` appelle
`reinitialize_after_session_expiry` qui acquiert un `Semaphore` à un jeton
pour éviter les ré-initialisations concurrentes. La re-connexion ne retente
qu'une seule fois : si la seconde tentative échoue également, l'erreur est
propagée directement. Après récupération, les opérations suivantes retrouvent
un client en état Ready fonctionnel.

**Stockage OAuth multi-niveaux.** La clé keyring est
`"{server_name}|{sha256_prefix}"` (16 hex), calculée à partir d'un objet JSON
`{type, url, headers}`. Le repli fichier `.credentials.json` est un
`BTreeMap<String, FallbackTokenEntry>` JSON sur disque (0o600 Unix). Le champ
`expires_at` stocke un timestamp absolu en millisecondes car les tokens OAuth
re-sérialisés perdent leur `expires_in` relatif.

**Terminaison de groupe de processus (Unix).** `LocalStdioServerLauncher`
démarre les processus enfants avec `command.process_group(0)` pour créer un
nouveau groupe. À la destruction, `LocalProcessTerminator::terminate` envoie
SIGTERM au groupe entier, puis spawn un thread qui attend 2 secondes et envoie
SIGKILL si le groupe persiste. Sur Windows, `taskkill /PID /T /F` est utilisé.

**Parseur `WWW-Authenticate` maison.** Le module `www_authenticate` implémente
le parsing RFC 9110/6750 des challenges Bearer (quoted-string, quoted-pair,
segments séparés par `,` et `;`). rmcp possède une logique similaire mais
privée, d'où la ré-implémentation locale. Les tests couvrent les cas de
scope multiple, dupliqué, malformé, et multi-header.

**Transport exécuteur avec récupération de lag.** `ExecutorProcessTransport`
souscrit au canal `broadcast` d'événements de processus. En cas de lag
(`RecvError::Lagged`), il récupère les chunks manqués via `process.read(cursor)`
avec le dernier numéro de séquence observé (`last_seq`), garantissant qu'aucun
message MCP n'est perdu même si le canal broadcast déborde.

**Variables d'environnement pour stdio.** Les serveurs locaux héritent d'une
whitelist (`DEFAULT_ENV_VARS`) plus les noms listés dans `env_vars`. Les
serveurs distants (exécuteur) n'héritent que des variables explicitement
déclarées avec `source = "local"` ; les variables `source = "remote"` sont
ajoutées à `ExecEnvPolicy::include_only` pour être lues depuis l'environnement
de l'exécuteur.

**Binaires de test.** Les binaires `test_stdio_server` et
`test_streamable_http_server` (dans `src/bin/`) sont des serveurs MCP complets
utilisés par les tests d'intégration. `test_stdio_server` écrit son PID dans
`MCP_TEST_PID_FILE` pour les tests de terminaison de processus. Il implémente
l'outil `sync` (pour les tests de shutdown en cours d'opération) et les
ressources `memo://coder/{slug}`. `test_streamable_http_server` expose un
endpoint `/arm-failure` pour injecter des pannes HTTP avec code et headers
`WWW-Authenticate` configurables.

**TODO observé.** Un commentaire dans `rmcp_client.rs` note :
`// TODO(aibrahim): teach OAuth bootstrap and refresh to use the same shared
HTTP client abstraction instead of always creating the local reqwest metadata
client here.` — le client reqwest OAuth (utilisé pour la découverte de
métadonnées et le rafraîchissement) est créé localement au lieu de réutiliser
`Arc<dyn HttpClient>`.
