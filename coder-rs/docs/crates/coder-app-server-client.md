# coder-app-server-client

> Façade client unifiée pour les surfaces CLI (TUI, exec) vers le runtime
> app-server : orchestre le démarrage in-process, la connexion WebSocket/UDS
> distante, et expose le même modèle requête/notification/événement dans les
> deux cas.

| | |
|---|---|
| **Couche** | 23 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-app-server-client` est la **couche d'isolation** entre les surfaces
consommatrices (`coder-exec`, `coder-tui`) et le runtime app-server. Elle
fournit deux transports interchangeables :

1. **In-process** (`InProcessAppServerClient`) : démarre un runtime
   `coder-app-server` dans le même processus via
   `coder_app_server::in_process::start`, câble des canaux `mpsc` bornés entre
   la tâche worker et l'appelant.
2. **Distant** (`RemoteAppServerClient`, module `remote`) : se connecte à un
   app-server externe via WebSocket TCP ou socket Unix, effectue le handshake
   initialize/initialized, route les messages JSON-RPC.

Les deux transports sont unifiés derrière les enums `AppServerClient` et
`AppServerRequestHandle`, de sorte que les surfaces n'ont pas à distinguer le
chemin in-process du chemin réseau.

Responsabilités précises :
- Handshake initialize/initialized avec les paramètres client (`client_name`,
  `client_version`, `experimental_api`, `opt_out_notification_methods`).
- Dispatch requêtes `ClientRequest` → `RequestResult` avec réponse typée
  (`request_typed<T>`).
- Envoi de notifications `ClientNotification`.
- Résolution et rejet de `ServerRequest` reçus du serveur.
- Gestion de la **backpressure** lossless/best-effort : les événements de
  transcription (`AgentMessageDelta`, `ItemCompleted`, `TurnCompleted`,
  `PlanDelta`, `ReasoningSummaryTextDelta`, `ReasoningTextDelta`,
  `ThreadSettingsUpdated`) bloquent l'envoi pour garantir la livraison ; les
  autres sont abandonnés sous charge avec émission d'un marker `Lagged`.
- Shutdown borné (timeout 5 s) avec abort fallback.
- Module `legacy_core` : réexports transitionnels de `coder-core` pour les
  clients qui n'ont pas encore migré vers des RPCs app-server.

**Ce que la crate ne fait PAS** :
- Elle n'implémente pas les handlers de requêtes côté serveur.
- Elle ne définit pas le protocole JSON-RPC (délégué à
  `coder-app-server-protocol`).
- Elle ne gère pas l'authentification ni la configuration (passées via
  `InProcessClientStartArgs`).

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-app-server` — `in_process::start`, `InProcessStartArgs`,
    `InProcessClientHandle`, `InProcessServerEvent`, `StateDbHandle`,
    `LogDbLayer`, `app_server_control_socket_path`,
    `DEFAULT_IN_PROCESS_CHANNEL_CAPACITY`.
  - `coder-app-server-protocol` — `ClientRequest`, `ClientNotification`,
    `ServerNotification`, `ServerRequest`, `InitializeParams`,
    `InitializeCapabilities`, `ClientInfo`, `RequestId`, `JSONRPCMessage`,
    `JSONRPCRequest`, `JSONRPCResponse`, `JSONRPCError`, `JSONRPCErrorError`,
    `JSONRPCNotification`, `Result as JsonRpcResult`,
    `ConfigWarningNotification`.
  - `coder-arg0` — `Arg0DispatchPaths`.
  - `coder-config` — `Config`, `CloudConfigBundleLoader`, `LoaderOverrides`,
    `NoopThreadConfigLoader`, `RemoteThreadConfigLoader`, `ThreadConfigLoader`.
  - `coder-core` — réexportés dans `legacy_core` + `init_state_db`.
  - `coder-exec-server` — `EnvironmentManager`, `ExecServerRuntimePaths`.
  - `coder-feedback` — `CoderFeedback`.
  - `coder-protocol` — `protocol::SessionSource`.
  - `coder-uds` — `UnixListener`, `UnixStream` (socket Unix).
  - `coder-utils-absolute-path` — `AbsolutePathBuf` (chemin socket Unix).
  - `coder-utils-rustls-provider` — `ensure_rustls_crypto_provider`.
- **Dépendances externes notables** :
  - `tokio` (features `sync`, `time`, `rt`) — canaux `mpsc`/`oneshot`, timeout.
  - `tokio-tungstenite` — WebSocket TCP + TLS (`MaybeTlsStream`) et socket Unix.
  - `futures` — `SinkExt`, `StreamExt` pour les streams WebSocket.
  - `serde` + `serde_json` — sérialisation JSON-RPC.
  - `url` — validation et analyse des URLs WebSocket.
  - `toml` — `Value as TomlValue` pour les overrides CLI de config.
  - `tracing` — logging des événements abandonnés et erreurs de transport.
- **Crates dépendantes** :
  - `coder-exec` — utilise `InProcessAppServerClient` / `AppServerClient`.
  - `coder-tui` — utilise `InProcessAppServerClient` / `RemoteAppServerClient` /
    `AppServerClient`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Types publics, façade in-process, logique de backpressure, `legacy_core`, tests d'intégration. |
| `remote` | pub(crate) | Transport WebSocket/UDS : `RemoteAppServerClient`, `RemoteAppServerRequestHandle`, handshake initialize, routing JSON-RPC. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

**`lib.rs`**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `pub mod legacy_core` | pub | `lib.rs` | Réexports transitionnels de `coder-core` : `McpManager`, config, connectors, otel_init, personality_migration, review_format, review_prompts, test_support, util, windows_sandbox. |
| `pub type RequestResult` | pub | `lib.rs` | `Result<JsonRpcResult, JSONRPCErrorError>` — résultat brut JSON-RPC d'une requête. |
| `pub enum AppServerEvent` | pub | `lib.rs` | `Lagged { skipped }`, `ServerNotification(ServerNotification)`, `ServerRequest(ServerRequest)`, `Disconnected { message }`. |
| `pub enum TypedRequestError` | pub | `lib.rs` | `Transport { method, source: IoError }`, `Server { method, source: JSONRPCErrorError }`, `Deserialize { method, source: serde_json::Error }`. |
| `pub struct InProcessClientStartArgs` | pub | `lib.rs` | Arguments de démarrage : `arg0_paths`, `config`, `cli_overrides`, `loader_overrides`, `strict_config`, `cloud_config_bundle`, `feedback`, `log_db?`, `state_db?`, `environment_manager`, `config_warnings`, `session_source`, `enable_coder_api_key_env`, `client_name`, `client_version`, `experimental_api`, `opt_out_notification_methods`, `channel_capacity`. |
| `pub struct InProcessAppServerClient` | pub | `lib.rs` | Façade in-process : `command_tx`, `event_rx`, `worker_handle`. |
| `pub struct InProcessAppServerRequestHandle` | pub | `lib.rs` | Handle clonable pour envoyer des requêtes depuis plusieurs tâches (sans accès à `event_rx`). |
| `pub enum AppServerRequestHandle` | pub | `lib.rs` | `InProcess(InProcessAppServerRequestHandle)`, `Remote(RemoteAppServerRequestHandle)`. |
| `pub enum AppServerClient` | pub | `lib.rs` | `InProcess(InProcessAppServerClient)`, `Remote(RemoteAppServerClient)`. |
| `enum ClientCommand` | privé | `lib.rs` | Messages internes worker : `Request`, `Notify`, `ResolveServerRequest`, `RejectServerRequest`, `Shutdown`. |
| `enum ForwardEventResult` | privé | `lib.rs` | `Continue`, `DisableStream` — résultat du forwarding d'un événement in-process. |
| `struct TestClient` (test) | privé | `lib.rs` | Wrapper de test autour de `InProcessAppServerClient` + `TempDir`. |

**`remote`**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `pub enum RemoteAppServerEndpoint` | pub | `remote` | `WebSocket { websocket_url, auth_token? }`, `UnixSocket { socket_path: AbsolutePathBuf }`. |
| `pub struct RemoteAppServerConnectArgs` | pub | `remote` | Arguments de connexion : `endpoint`, `client_name`, `client_version`, `experimental_api`, `opt_out_notification_methods`, `channel_capacity`. |
| `pub struct RemoteAppServerClient` | pub | `remote` | Client distant : `command_tx`, `event_rx: UnboundedReceiver`, `pending_events: VecDeque`, `server_version?`, `worker_handle`. |
| `pub struct RemoteAppServerRequestHandle` | pub | `remote` | Handle clonable pour requêtes distantes concurrentes. |
| `enum RemoteClientCommand` | privé | `remote` | `Request`, `Notify`, `ResolveServerRequest`, `RejectServerRequest`, `Shutdown`. |

### 4.2 Fonctions et méthodes

**`lib.rs` — `InProcessClientStartArgs`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `InProcessClientStartArgs::initialize_params(&self) -> InitializeParams` | pub | `lib.rs` | Construit les paramètres initialize depuis les champs client. |
| `InProcessClientStartArgs::into_runtime_start_args(self) -> InProcessStartArgs` | privé | `lib.rs` | Convertit en arguments de démarrage runtime (ajoute `thread_config_loader`). |

**`lib.rs` — `InProcessAppServerClient`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `InProcessAppServerClient::start(args: InProcessClientStartArgs) -> IoResult<Self>` | pub | `lib.rs` | Démarre le runtime in-process et la tâche worker. |
| `InProcessAppServerClient::request_handle(&self) -> InProcessAppServerRequestHandle` | pub | `lib.rs` | Clone le `command_tx` dans un handle partageable. |
| `InProcessAppServerClient::request(&self, request: ClientRequest) -> IoResult<RequestResult>` | pub | `lib.rs` | Envoie une requête, attend la réponse JSON-RPC brute. |
| `InProcessAppServerClient::request_typed<T>(&self, request: ClientRequest) -> Result<T, TypedRequestError>` | pub | `lib.rs` | Requête typée avec décodage de la réponse. |
| `InProcessAppServerClient::notify(&self, notification: ClientNotification) -> IoResult<()>` | pub | `lib.rs` | Envoie une notification (fire-and-forget côté caller). |
| `InProcessAppServerClient::resolve_server_request(&self, request_id: RequestId, result: JsonRpcResult) -> IoResult<()>` | pub | `lib.rs` | Résout une `ServerRequest` avec succès. |
| `InProcessAppServerClient::reject_server_request(&self, request_id: RequestId, error: JSONRPCErrorError) -> IoResult<()>` | pub | `lib.rs` | Rejette une `ServerRequest` avec erreur. |
| `InProcessAppServerClient::next_event(&mut self) -> Option<InProcessServerEvent>` | pub | `lib.rs` | Consomme le prochain événement (bloquant). |
| `InProcessAppServerClient::shutdown(self) -> IoResult<()>` | pub | `lib.rs` | Shutdown gracieux borné (5 s) avec abort fallback. |

**`lib.rs` — `InProcessAppServerRequestHandle`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `InProcessAppServerRequestHandle::request(&self, request: ClientRequest) -> IoResult<RequestResult>` | pub | `lib.rs` | Même contrat que `InProcessAppServerClient::request`. |
| `InProcessAppServerRequestHandle::request_typed<T>(&self, request: ClientRequest) -> Result<T, TypedRequestError>` | pub | `lib.rs` | Même contrat que `InProcessAppServerClient::request_typed`. |

**`lib.rs` — `AppServerRequestHandle` / `AppServerClient`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `AppServerRequestHandle::request(…)` | pub | `lib.rs` | Dispatch in-process ou distant. |
| `AppServerRequestHandle::request_typed<T>(…)` | pub | `lib.rs` | Dispatch in-process ou distant. |
| `AppServerClient::request(…)` | pub | `lib.rs` | Dispatch in-process ou distant. |
| `AppServerClient::request_typed<T>(…)` | pub | `lib.rs` | Dispatch in-process ou distant. |
| `AppServerClient::notify(…)` | pub | `lib.rs` | Dispatch in-process ou distant. |
| `AppServerClient::resolve_server_request(…)` | pub | `lib.rs` | Dispatch in-process ou distant. |
| `AppServerClient::reject_server_request(…)` | pub | `lib.rs` | Dispatch in-process ou distant. |
| `AppServerClient::next_event(&mut self) -> Option<AppServerEvent>` | pub | `lib.rs` | Consomme le prochain événement (unifié). |
| `AppServerClient::shutdown(self) -> IoResult<()>` | pub | `lib.rs` | Shutdown unifié. |
| `AppServerClient::request_handle(&self) -> AppServerRequestHandle` | pub | `lib.rs` | Handle partageable unifié. |

**`lib.rs` — fonctions libres**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `pub(crate) fn server_notification_requires_delivery(notification: &ServerNotification) -> bool` | pub(crate) | `lib.rs` | Classifie une notification comme lossless (transcription) ou best-effort. |
| `pub(crate) fn request_method_name(request: &ClientRequest) -> String` | pub(crate) | `lib.rs` | Extrait le nom de méthode JSON-RPC pour les messages d'erreur. |
| `fn event_requires_delivery(event: &InProcessServerEvent) -> bool` | privé | `lib.rs` | Wrapping de `server_notification_requires_delivery` pour `InProcessServerEvent`. |
| `async fn forward_in_process_event<F>(event_tx: &Sender<InProcessServerEvent>, skipped_events: &mut usize, event: InProcessServerEvent, reject_server_request: F) -> ForwardEventResult` | privé | `lib.rs` | Logique lossless/best-effort : bloque pour les événements critiques, try_send pour les autres, rejette les `ServerRequest` abandonnées. |
| `fn configured_thread_config_loader(config: &Config) -> Arc<dyn ThreadConfigLoader>` | privé | `lib.rs` | Retourne `RemoteThreadConfigLoader` si `experimental_thread_config_endpoint` est configuré, sinon `NoopThreadConfigLoader`. |

**`remote`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `RemoteAppServerClient::connect(args: RemoteAppServerConnectArgs) -> IoResult<Self>` | pub | `remote` | Connexion WebSocket ou UDS + handshake initialize. |
| `RemoteAppServerClient::server_version(&self) -> Option<&str>` | pub | `remote` | Version du serveur extraite du champ `userAgent` de la réponse initialize. |
| `RemoteAppServerClient::request_handle(&self) -> RemoteAppServerRequestHandle` | pub | `remote` | Handle clonable. |
| `RemoteAppServerClient::request(…) -> IoResult<RequestResult>` | pub | `remote` | Envoie via WebSocket, attend la réponse. |
| `RemoteAppServerClient::request_typed<T>(…) -> Result<T, TypedRequestError>` | pub | `remote` | Requête typée. |
| `RemoteAppServerClient::notify(…) -> IoResult<()>` | pub | `remote` | Envoie une notification. |
| `RemoteAppServerClient::resolve_server_request(…) -> IoResult<()>` | pub | `remote` | Répond à une ServerRequest avec succès. |
| `RemoteAppServerClient::reject_server_request(…) -> IoResult<()>` | pub | `remote` | Répond à une ServerRequest avec erreur. |
| `RemoteAppServerClient::next_event(&mut self) -> Option<AppServerEvent>` | pub | `remote` | Consomme depuis `pending_events` (buffered pendant initialize) puis `event_rx`. |
| `RemoteAppServerClient::shutdown(self) -> IoResult<()>` | pub | `remote` | Ferme le WebSocket et la tâche worker (timeout 5 s). |
| `RemoteAppServerRequestHandle::request(…)` | pub | `remote` | Même contrat que `RemoteAppServerClient::request`. |
| `RemoteAppServerRequestHandle::request_typed<T>(…)` | pub | `remote` | Même contrat. |
| `pub(crate) fn websocket_url_supports_auth_token(url: &Url) -> bool` | pub(crate) | `remote` | Autorise le token Bearer uniquement pour `wss://` ou loopback `ws://`. |
| `async fn connect_websocket_endpoint(websocket_url: String, auth_token: Option<String>) -> IoResult<(String, WebSocketStream<MaybeTlsStream<TcpStream>>)>` | privé | `remote` | Connexion TCP WebSocket avec TLS optionnel et header `Authorization`. |
| `async fn connect_unix_socket_endpoint(socket_path: AbsolutePathBuf) -> IoResult<(String, WebSocketStream<UnixStream>)>` | privé | `remote` | Connexion socket Unix avec upgrade WebSocket. |
| `fn remote_websocket_config() -> WebSocketConfig` | privé | `remote` | Config tungstenite avec `max_frame_size` et `max_message_size` à 128 MiB. |
| `async fn initialize_remote_connection<S>(stream: &mut WebSocketStream<S>, endpoint: &str, params: InitializeParams, initialize_timeout: Duration) -> IoResult<(Vec<AppServerEvent>, Option<String>)>` | privé | `remote` | Effectue le handshake initialize/initialized, met en buffer les événements reçus avant la réponse. |
| `fn app_server_event_from_notification(notification: JSONRPCNotification) -> Option<AppServerEvent>` | privé | `remote` | Convertit une notification JSON-RPC en `AppServerEvent::ServerNotification`. |
| `fn deliver_event(event_tx: &UnboundedSender<AppServerEvent>, event: AppServerEvent) -> IoResult<()>` | privé | `remote` | Envoi non-borné avec erreur BrokenPipe si le canal est fermé. |
| `fn request_id_from_client_request(request: &ClientRequest) -> RequestId` | privé | `remote` | Extrait l'ID via sérialisation JSON-RPC. |
| `fn jsonrpc_request_from_client_request(request: ClientRequest) -> JSONRPCRequest` | privé | `remote` | Convertit un `ClientRequest` en `JSONRPCRequest` via serde. |
| `fn jsonrpc_notification_from_client_notification(notification: ClientNotification) -> JSONRPCNotification` | privé | `remote` | Convertit une `ClientNotification` en `JSONRPCNotification` via serde. |
| `async fn write_jsonrpc_message<S>(stream: &mut WebSocketStream<S>, message: JSONRPCMessage, endpoint: &str) -> IoResult<()>` | privé | `remote` | Sérialise et envoie un message JSON-RPC en frame WebSocket Text. |
| `fn websocket_close_error_is_already_closed(err: &TungsteniteError) -> bool` | privé | `remote` | Détecte si une erreur de fermeture est bénigne (connexion déjà fermée). |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `SHUTDOWN_TIMEOUT: Duration` | privé const | `lib.rs` | `Duration::from_secs(5)` — timeout de shutdown gracieux. |
| `CONNECT_TIMEOUT: Duration` | privé const | `remote` | `Duration::from_secs(10)` — timeout de connexion WebSocket/UDS. |
| `INITIALIZE_TIMEOUT: Duration` | privé const | `remote` | `Duration::from_secs(10)` — timeout du handshake initialize. |
| `REMOTE_APP_SERVER_MAX_WEBSOCKET_MESSAGE_SIZE: usize` | privé const | `remote` | `128 << 20` (128 MiB) — taille maximale des frames WebSocket. |
| `UDS_WEBSOCKET_HANDSHAKE_URL: &str` | privé const | `remote` | `"ws://localhost/rpc"` — URL factice pour le handshake UDS. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `pub use coder_app_server::app_server_control_socket_path` | `coder-app-server` |
| `pub use coder_app_server::in_process::DEFAULT_IN_PROCESS_CHANNEL_CAPACITY` | `coder-app-server` |
| `pub use coder_app_server::in_process::InProcessServerEvent` | `coder-app-server` |
| `pub use coder_app_server::in_process::StateDbHandle` | `coder-app-server` |
| `pub use coder_exec_server::EnvironmentManager` | `coder-exec-server` |
| `pub use coder_exec_server::ExecServerRuntimePaths` | `coder-exec-server` |
| `pub use crate::remote::RemoteAppServerClient` | `remote` |
| `pub use crate::remote::RemoteAppServerConnectArgs` | `remote` |
| `pub use crate::remote::RemoteAppServerEndpoint` | `remote` |
| `legacy_core::config::*` | `coder-core::config` |
| `legacy_core::config::edit::*` | `coder-core::config::edit` |
| `legacy_core::connectors::*` | `coder-core::connectors` |
| `legacy_core::otel_init::*` | `coder-core::otel_init` |
| `legacy_core::personality_migration::*` | `coder-core::personality_migration` |
| `legacy_core::review_format::*` | `coder-core::review_format` |
| `legacy_core::review_prompts::*` | `coder-core::review_prompts` |
| `legacy_core::test_support::*` | `coder-core::test_support` |
| `legacy_core::util::*` | `coder-core::util` |
| `legacy_core::windows_sandbox::*` | `coder-core::windows_sandbox` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_app_server_client"]
        LIB["lib.rs\nInProcessAppServerClient\nInProcessAppServerRequestHandle\nAppServerClient · AppServerRequestHandle\nTypedRequestError · AppServerEvent\nbackpressure lossless/best-effort\nlegacy_core (réexports transitionnels)"]

        REMOTE["remote.rs\nRemoteAppServerClient\nRemoteAppServerRequestHandle\ninitialize_remote_connection\nwebsocket/UDS transport"]
    end

    LIB --> REMOTE

    LIB -.->|"in_process::start"| APP_SRV["coder-app-server"]
    LIB -.->|"ClientRequest/Notif/ServerNotification"| PROTO["coder-app-server-protocol"]
    LIB -.->|"SessionSource"| CODER_PROTO["coder-protocol"]
    LIB -.->|"Config · ThreadConfigLoader"| CFG["coder-config"]
    LIB -.->|"EnvironmentManager"| EXEC_SRV["coder-exec-server"]
    LIB -.->|"CoderFeedback"| FEEDBACK["coder-feedback"]
    LIB -.->|"Arg0DispatchPaths"| ARG0["coder-arg0"]
    LIB -.->|"legacy_core réexports"| CORE["coder-core"]
    REMOTE -.->|"UnixStream/UnixListener"| UDS["coder-uds"]
    REMOTE -.->|"AbsolutePathBuf"| ABS["coder-utils-absolute-path"]
    REMOTE -.->|"ensure_rustls_crypto_provider"| RUSTLS["coder-utils-rustls-provider"]

    EXEC["coder-exec"] -->|"AppServerClient"| LIB
    TUI["coder-tui"] -->|"InProcessAppServerClient\nRemoteAppServerClient"| LIB
```

## 6. Diagramme de flux (gestion de la backpressure in-process)

```mermaid
flowchart TD
    EVT["Événement depuis\nInProcessClientHandle"] --> CHK{"event_requires_delivery?"}

    CHK -->|"non (best-effort)"| TRY["try_send(event)"]
    TRY -->|"Ok"| CONT["Continue"]
    TRY -->|"Full"| SKIP["skipped_events += 1\nlog WARN\nreject si ServerRequest"]
    SKIP --> CONT
    TRY -->|"Closed"| DIS["DisableStream\n(arrêt du forwarding)"]

    CHK -->|"oui (lossless)"| LAG{"skipped_events > 0 ?"}
    LAG -->|"non"| BLOCK["send(event).await\n(bloque jusqu'à capacité)"]
    BLOCK -->|"Ok"| CONT
    BLOCK -->|"Err"| DIS

    LAG -->|"oui"| FLUSH["send(Lagged{skipped}).await\n(bloque : marker jamais perdu)"]
    FLUSH -->|"Ok"| RESET["skipped_events = 0"]
    RESET --> BLOCK
    FLUSH -->|"Err"| DIS
```

## 7. Diagramme de séquence (démarrage in-process et premier tour d'agent)

```mermaid
sequenceDiagram
    participant Caller as "coder-exec ou coder-tui"
    participant Client as "InProcessAppServerClient"
    participant Worker as "Worker task (tokio::spawn)"
    participant Runtime as "coder-app-server\n(InProcessClientHandle)"

    Caller->>Client: start(InProcessClientStartArgs)
    Client->>Runtime: in_process::start(InProcessStartArgs)
    Runtime-->>Client: InProcessClientHandle
    Client->>Worker: tokio::spawn(event + command loop)
    Client-->>Caller: InProcessAppServerClient

    Caller->>Client: request_typed(ThreadStart { params })
    Client->>Worker: ClientCommand::Request { request, response_tx }
    Worker->>Runtime: request_sender.request(ThreadStart)
    Runtime-->>Worker: IoResult<RequestResult>
    Worker-->>Client: response_tx.send(result)
    Client-->>Caller: Ok(ThreadStartResponse)

    Runtime->>Worker: next_event() → TurnStarted
    Worker->>Worker: forward_in_process_event (best-effort)
    Worker->>Client: event_tx.try_send(TurnStarted)

    Runtime->>Worker: next_event() → AgentMessageDelta
    Worker->>Worker: forward_in_process_event (lossless → bloque)
    Worker->>Client: event_tx.send(AgentMessageDelta).await

    Caller->>Client: next_event()
    Client-->>Caller: Some(TurnStarted)
    Caller->>Client: next_event()
    Client-->>Caller: Some(AgentMessageDelta)

    Caller->>Client: shutdown()
    Client->>Worker: ClientCommand::Shutdown
    Worker->>Runtime: handle.shutdown()
    Runtime-->>Worker: Ok(())
    Worker-->>Client: Ok(())
```

## 8. Points d'attention

- **Double canal in-process** : le client utilise deux canaux `mpsc` bornés de
  même capacité (`channel_capacity`) : `command_tx/rx` (commandes appelant →
  worker) et `event_tx/rx` (événements runtime → appelant). La capacité est
  clampée à 1 minimum. Avec `channel_capacity = 1`, le test
  `tiny_channel_capacity_still_supports_request_roundtrip` valide que les
  requêtes passent quand même, car les requêtes sont détachées dans des
  sous-tâches Tokio.

- **Lossless vs best-effort** : la classification est centralisée dans
  `server_notification_requires_delivery` et partagée entre in-process
  (`forward_in_process_event`) et distant (`remote`). Modifier cette liste
  affecte les deux transports. Les notifications de progression (sortie de
  commande, etc.) sont best-effort et peuvent être perdues sans corruption de
  l'affichage.

- **Rejet des `ServerRequest` sous charge** : si une `ServerRequest` est
  abandonnée faute de capacité, le worker appelle automatiquement
  `fail_server_request` avec le code `-32001` pour éviter que des flux
  d'approbation ne restent bloqués côté serveur.

- **`ChatgptAuthTokensRefresh` non supporté in-process** : le worker
  intercepte cette `ServerRequest` et la rejette avec le code `-32000` — le
  refresh de tokens auth ChatGPT n'est pas implémenté pour le chemin
  in-process.

- **Backpressure différente in-process vs distant** : in-process utilise un
  canal borné avec blocage sélectif ; distant utilise un canal non-borné
  (`unbounded_channel`) mais classifie également les événements pour garantir
  la livraison des notifications lossless (même code dans `remote.rs` via
  `server_notification_requires_delivery`).

- **`pending_events` sur le client distant** : les événements (notifications
  et `ServerRequest`) reçus pendant le handshake initialize sont mis en buffer
  dans `Vec<AppServerEvent>`, puis exposés via `pending_events: VecDeque` sur
  le `RemoteAppServerClient`. `next_event` vide ce buffer avant de consommer
  le canal principal.

- **Politique d'auth token Bearer** : `websocket_url_supports_auth_token`
  refuse d'envoyer le token sur un `ws://` non-loopback pour éviter les
  transmissions non-chiffrées. Tout URL `ws://example.com:*` avec token
  retourne `ErrorKind::InvalidInput`.

- **Duplicate request ID** : le worker distant maintient une `HashMap` des
  requêtes en attente. Un doublon de `RequestId` est rejeté immédiatement avec
  `ErrorKind::InvalidInput` sans être transmis au serveur.

- **`legacy_core`** : ce module est explicitement transitoire. Son existence
  permet aux clients (`coder-exec`, `coder-tui`) de supprimer leur dépendance
  directe sur `coder-core` pendant la migration vers les RPCs app-server, sans
  casser le code existant. Il est prévu de le vider progressivement.

- **Shutdown et drop de `event_rx`** : pour éviter un blocage sur les
  `event_tx.send(…).await` lossless du worker, `shutdown` drop le `event_rx`
  **avant** d'envoyer `ClientCommand::Shutdown`. Sans ce drop, le worker
  pourrait être bloqué à attendre que l'appelant consomme une notification,
  empêchant la réception de la commande de shutdown.
