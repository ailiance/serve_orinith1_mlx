# coder-exec-server

> Crate centrale du système d'exécution distribué : implémente le serveur
> JSON-RPC d'exécution de processus et d'accès au système de fichiers
> (`exec-server`), le client correspondant (`ExecServerClient`), et le
> gestionnaire d'environnements (`EnvironmentManager` / `Environment`) qui
> aiguille les opérations vers un backend local ou distant.

| | |
|---|---|
| **Couche** | 18 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-exec-server` est la **couche d'abstraction d'exécution** du runtime
Coder. Elle remplit trois rôles distincts mais couplés :

1. **Serveur exec-server** : un serveur JSON-RPC (WebSocket ou stdio) qui
   expose des méthodes `process/*` (démarrage, lecture, écriture, terminaison
   de processus) et `fs/*` (lecture, écriture, métadonnées, copie, etc.) ainsi
   qu'une méthode `http/request` pour les requêtes HTTP côté exécuteur. Le
   serveur est lancé via `run_main(listen_url, runtime_paths)`.

2. **Client exec-server** : `ExecServerClient` (et sa variante paresseuse
   `LazyRemoteExecServerClient`) pour appeler un serveur distant via WebSocket
   ou via un processus stdio, avec gestion des reconnexions, des sessions de
   processus ordonnées par séquence, et des flux HTTP streamés.

3. **Gestion d'environnements** : `EnvironmentManager` maintient un registre
   nommé d'environnements (`Environment`) ; chaque environnement combine un
   backend d'exécution (`ExecBackend`), un système de fichiers
   (`ExecutorFileSystem`) et un client HTTP (`HttpClient`). Un environnement
   peut être local (processus et FS natifs) ou distant (accès via exec-server
   WebSocket).

**Ce que la crate ne fait PAS** :

- Elle ne contient pas de logique d'agent ni de définition d'outils Claude.
- Elle ne gère pas le sandboxing en profondeur (délégué à
  `coder-sandboxing` et au binaire helper `--coder-run-as-fs-helper`).
- Elle ne définit pas les types de session SQ/EQ du protocole de haut
  niveau (dans `coder-protocol`).
- Elle n'implémente pas le client Relay Coder Cloud (délégué à
  `coder-app-server-client`).

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-api` — types d'API partagés.
  - `coder-app-server-protocol` — `JSONRPCMessage`, `JSONRPCNotification`,
    `JSONRPCErrorError` utilisés dans la couche RPC.
  - `coder-client` — client HTTP de bas niveau.
  - `coder-file-system` — traits `ExecutorFileSystem`, `FileSystemSandboxContext`,
    `CopyOptions`, `CreateDirectoryOptions`, `RemoveOptions`, `FileMetadata`,
    `ReadDirectoryEntry`, `FileSystemResult`.
  - `coder-protocol` — `ShellEnvironmentPolicyInherit` (via `ExecEnvPolicy`),
    `FileSystemSandboxPolicy` (dans `fs_sandbox`), types de permissions.
  - `coder-sandboxing` — helper de sandboxing FS appelé en sous-processus.
  - `coder-utils-absolute-path` — `AbsolutePathBuf` omniprésent.
  - `coder-utils-pty` — allocation de PTY pour les processus tty.
  - `coder-utils-rustls-provider` — configuration TLS pour les WebSockets.

- **Dépendances externes notables** :
  - `axum` (features `http1`, `tokio`, `ws`) — serveur HTTP/WebSocket.
  - `arc-swap` — lecture bon marché de la table de sessions sur le chemin
    critique des notifications.
  - `prost` — désérialisation Protobuf du protocole relay.
  - `reqwest` (features `json`, `rustls-tls`, `stream`) — requêtes HTTP côté
    exécuteur et client.
  - `tokio` (features complètes) — runtime async, canaux, timers.
  - `tokio-tungstenite` — client WebSocket.
  - `toml` — lecture de `environments.toml`.
  - `thiserror`, `serde`, `serde_json`, `uuid`, `tracing`, `futures`, `bytes`.

- **Crates dépendantes** (consomment cette crate) :
  - `coder-app-server`, `coder-app-server-client`, `coder-apply-patch`,
    `coder-arg0`, `coder-cli`, `coder-core`, `coder-core-api`,
    `coder-core-plugins`, `coder-core-skills`, `coder-mcp`,
    `coder-mcp-server`, `coder-rmcp-client`, `coder-tui`,
    `coder-utils-plugins`.

---

## 3. Structure interne (modules)

> **Note §4** : Les fonctions et méthodes privées nombreuses sont regroupées
> par module avec indication du nombre et du rôle collectif. Chaque item
> `pub` ou `pub(crate)` est inventorié individuellement.

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` | — | Déclare tous les modules ; façade `pub use` vers l'extérieur. |
| `protocol` | privé (réexporte tout) | Constantes de méthodes JSON-RPC + tous les types Params/Response du protocole (`ExecParams`, `FsReadFileParams`…). |
| `client` | privé (réexporte `ExecServerClient`, `ExecServerError`) | Client JSON-RPC principal : sessions ordonnées, flux HTTP, reconnexion. |
| `client::http_client` | `pub(crate)` | Réexports HTTP : `ReqwestHttpClient`, `HttpResponseBodyStream`, helpers internes. |
| `client::reqwest_http_client` | `pub(crate)` | Implémentation `HttpClient` via `reqwest` direct (non exec-server). |
| `client::rpc_http_client` | `pub(crate)` | Implémentation `HttpClient` via appel JSON-RPC `http/request` sur `ExecServerClient`. |
| `client::http_response_body_stream` | `pub(crate)` | Flux de corps HTTP streamé via notifications `http/request/bodyDelta`. |
| `client_api` | privé (réexporte certains types) | Structs de connexion (`ExecServerClientConnectOptions`, `RemoteExecServerConnectArgs`), trait `HttpClient`, enum `ExecServerTransportParams`. |
| `client_transport` | privé | Construction des `ExecServerClient` depuis différents transports (WebSocket, stdio). |
| `connection` | privé | `JsonRpcConnection` : canaux mpsc bidirectionnels + gestion du transport (stdio / WebSocket / axum WebSocket). Supervision du processus stdio enfant. |
| `rpc` | privé | `RpcClient`, `RpcRouter`, `RpcNotificationSender` : couche JSON-RPC 2.0 sans dépendance de framework externe. |
| `environment` | privé (réexporte 6 symboles) | `EnvironmentManager` (registre nommé) + `Environment` (bundle backend + FS + HTTP). |
| `environment_path` | privé (réexporte `EnvironmentPathRef`) | `EnvironmentPathRef` : chemin absolu + `ExecutorFileSystem` associé ; opérations async sur le chemin. |
| `environment_provider` | privé | Trait `EnvironmentProvider`, `DefaultEnvironmentProvider` (var. env), `EnvironmentProviderSnapshot`. |
| `environment_toml` | privé | Lecture de `$AILIANCE_CODER_HOME/environments.toml` → `TomlEnvironmentProvider`. |
| `process` | privé (réexporte 5 symboles) | Traits `ExecProcess`, `ExecBackend` + `ExecProcessEvent` + `ExecProcessEventLog` (replay borné). |
| `process_id` | privé (réexporte `ProcessId`) | Newtype `ProcessId(String)` : handle logique de processus. |
| `local_process` | privé | `LocalProcess` : backend d'exécution local (via `tokio::process::Command`). |
| `remote_process` | privé | `RemoteProcess` : backend délégué via `LazyRemoteExecServerClient`. |
| `local_file_system` | privé (réexporte `LOCAL_FS`, `LocalFileSystem`) | FS local natif + sandboxé via helper. `DirectFileSystem`, `UnsandboxedFileSystem`. |
| `remote_file_system` | privé | `RemoteFileSystem` : `ExecutorFileSystem` via appels JSON-RPC `fs/*`. |
| `sandboxed_file_system` | privé | `SandboxedFileSystem` : délègue au helper sandboxé. |
| `fs_helper` | privé (réexporte `AILIANCE_CODER_FS_HELPER_ARG1`, `run_fs_helper_main`) | Protocole du sous-processus fs-helper (`FsHelperRequest/Response/Payload`). |
| `fs_helper_main` | privé (réexporte `run_fs_helper_main`) | Point d'entrée `main` du fs-helper embarqué. |
| `fs_sandbox` | privé | `FileSystemSandboxRunner` : lance le helper avec les permissions sandbox. |
| `server` | privé (réexporte `run_main`, `DEFAULT_LISTEN_URL`, `ExecServerListenUrlParseError`) | Sous-modules serveur : transport, handler, processor, registry. |
| `server::transport` | `pub(crate)` | Parsing de l'URL d'écoute, boucle accept WebSocket, routage vers `ConnectionProcessor`. |
| `server::handler` | `pub(crate)` | `ExecServerHandler` : implémente chaque méthode JSON-RPC côté serveur. |
| `server::processor` | `pub(crate)` | `ConnectionProcessor` : construit le routeur RPC et exécute une connexion. |
| `server::registry` | `pub(crate)` | `build_router()` : câble les routes méthodes → handler. |
| `server::file_system_handler` | `pub(crate)` | `FileSystemHandler` : délègue les appels `fs/*` à `LocalFileSystem`/`SandboxedFileSystem`. |
| `server::process_handler` | `pub(crate)` | `ProcessHandler` : délègue les appels `process/*` à `LocalProcess`. |
| `server::session_registry` | `pub(crate)` | `SessionRegistry` : gestion des sessions attach/detach multi-connexions. |
| `relay` | privé | Protocole relay Coder Cloud : framing binaire (Protobuf `RelayMessageFrame`), multiplexage de streams virtuels. |
| `relay_proto` | privé | Réexports des types Protobuf générés depuis `proto/coder.exec_server.relay.v1.rs`. |
| `remote` | privé (réexporte `RemoteEnvironmentConfig`, `run_remote_environment`) | Client du registre d'environnements Coder Cloud (REST) + boucle de connexion relay. |
| `runtime_paths` | privé (réexporte `ExecServerRuntimePaths`) | `ExecServerRuntimePaths` : chemins vers l'exe courant et le binaire sandbox Linux. |

---

## 4. Inventaire complet (pub + privé)

> **Convention de regroupement** : les fonctions et méthodes privées denses
> (>5 fns) sont regroupées en une ligne « + N fns privées : rôle ».
> Chaque item `pub` et `pub(crate)` est listé individuellement.

### 4.1 Types (structs / enums / traits)

**`protocol`** — types JSON-RPC

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ByteChunk(Vec<u8>)` | pub | Octets sérialisés en base64 dans les messages JSON. |
| `struct InitializeParams` | pub | `client_name`, `resume_session_id?`. |
| `struct InitializeResponse` | pub | `session_id: String`. |
| `struct ExecParams` | pub | Commande à exécuter : `process_id`, `argv`, `cwd`, `env_policy?`, `env`, `tty`, `pipe_stdin`, `arg0?`. |
| `struct ExecEnvPolicy` | pub | Politique de variables d'environnement : `inherit`, `ignore_default_excludes`, `exclude`, `set`, `include_only`. |
| `struct ExecResponse` | pub | `process_id: ProcessId`. |
| `struct ReadParams` | pub | `process_id`, `after_seq?`, `max_bytes?`, `wait_ms?`. |
| `struct ProcessOutputChunk` | pub | `seq: u64`, `stream: ExecOutputStream`, `chunk: ByteChunk`. |
| `struct ReadResponse` | pub | `chunks`, `next_seq`, `exited`, `exit_code?`, `closed`, `failure?`. |
| `struct WriteParams` | pub | `process_id`, `chunk: ByteChunk`. |
| `enum WriteStatus` | pub | `Accepted`, `UnknownProcess`, `StdinClosed`, `Starting`. |
| `struct WriteResponse` | pub | `status: WriteStatus`. |
| `struct TerminateParams` | pub | `process_id`. |
| `struct TerminateResponse` | pub | `running: bool`. |
| `struct FsReadFileParams` | pub | `path`, `sandbox?`. |
| `struct FsReadFileResponse` | pub | `data_base64: String`. |
| `struct FsWriteFileParams` | pub | `path`, `data_base64`, `sandbox?`. |
| `struct FsWriteFileResponse` | pub | (vide). |
| `struct FsCreateDirectoryParams` | pub | `path`, `recursive?`, `sandbox?`. |
| `struct FsCreateDirectoryResponse` | pub | (vide). |
| `struct FsGetMetadataParams` | pub | `path`, `sandbox?`. |
| `struct FsGetMetadataResponse` | pub | `is_directory`, `is_file`, `is_symlink`, `created_at_ms`, `modified_at_ms`. |
| `struct FsCanonicalizeParams` | pub | `path`, `sandbox?`. |
| `struct FsCanonicalizeResponse` | pub | `path: AbsolutePathBuf`. |
| `struct FsJoinParams` | pub | `base_path`, `path: PathBuf`. |
| `struct FsJoinResponse` | pub | `path: AbsolutePathBuf`. |
| `struct FsParentParams` | pub | `path`. |
| `struct FsParentResponse` | pub | `path: Option<AbsolutePathBuf>`. |
| `struct FsReadDirectoryParams` | pub | `path`, `sandbox?`. |
| `struct FsReadDirectoryEntry` | pub | `file_name`, `is_directory`, `is_file`. |
| `struct FsReadDirectoryResponse` | pub | `entries: Vec<FsReadDirectoryEntry>`. |
| `struct FsRemoveParams` | pub | `path`, `recursive?`, `force?`, `sandbox?`. |
| `struct FsRemoveResponse` | pub | (vide). |
| `struct FsCopyParams` | pub | `source_path`, `destination_path`, `recursive`, `sandbox?`. |
| `struct FsCopyResponse` | pub | (vide). |
| `struct HttpHeader` | pub | `name: String`, `value: String`. |
| `struct HttpRequestParams` | pub | `method`, `url`, `headers`, `body?`, `timeout_ms?`, `request_id`, `stream_response`. |
| `struct HttpRequestResponse` | pub | `status: u16`, `headers`, `body: ByteChunk`. |
| `struct HttpRequestBodyDeltaNotification` | pub | `request_id`, `seq`, `delta: ByteChunk`, `done: bool`. |
| `struct ExecOutputDeltaNotification` | pub | Notification push : `process_id`, `seq`, `stream`, `chunk`. |
| `struct ExecExitedNotification` | pub | `process_id`, `seq`, `exit_code`. |
| `struct ExecClosedNotification` | pub | `process_id`, `seq`. |
| `enum ExecOutputStream` | pub | `Stdout`, `Stderr`, `Tty`. |

**`client`** — client JSON-RPC

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ExecServerClient` | pub | Client JSON-RPC clonable ; gère les sessions de processus et flux HTTP. |
| `enum ExecServerError` | pub | 14 variantes : `Spawn`, `WebSocketConnectTimeout`, `WebSocketConnect`, `InitializeTimedOut`, `Closed`, `Disconnected`, `Json`, `HttpRequest`, `Protocol`, `Server`, `EnvironmentRegistryHttp`, `EnvironmentRegistryConfig`, `EnvironmentRegistryAuth`, `EnvironmentRegistryRequest`. |
| `struct(crate) LazyRemoteExecServerClient` | pub(crate) | Connexion paresseuse : reconnecte automatiquement après déconnexion WebSocket. |
| `struct(crate) SessionState` | pub(crate) | État d'une session de processus : wake channel, log d'événements, file ordonnée. |
| `struct(crate) Session` | pub(crate) | Handle de session : `client`, `process_id`, `state`. |
| `struct Inner` | privé | Noyau interne du client : `RpcClient`, `ArcSwap<sessions>`, `OnceLock<disconnected>`, table des flux HTTP. |
| `struct OrderedSessionEvents` | privé | File de réordonnancement des notifications (`BTreeMap<u64, ExecProcessEvent>`). |

**`client::http_client`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ReqwestHttpClient` | pub | Implémentation `HttpClient` locale via `reqwest` (pas de délégation exec-server). |
| `struct HttpResponseBodyStream` | pub | Flux asynchrone du corps HTTP streamé via notifications `bodyDelta`. |
| `struct(crate) PendingReqwestHttpBodyStream` | pub(crate) | Corps `reqwest::Response` en attente de streaming côté serveur. |
| `struct(crate) ReqwestHttpRequestRunner` | pub(crate) | Exécute une requête `reqwest` avec timeout et streaming. |
| `struct(super) HttpBodyStreamRegistration` | pub(super) | Enregistrement d'un flux HTTP actif dans `Inner`. |

**`client_api`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ExecServerClientConnectOptions` | pub | `client_name`, `initialize_timeout`, `resume_session_id?`. |
| `struct RemoteExecServerConnectArgs` | pub | Args WebSocket : `websocket_url`, `client_name`, `connect_timeout`, `initialize_timeout`, `resume_session_id?`. |
| `struct(crate) StdioExecServerConnectArgs` | pub(crate) | Args stdio : `command`, `client_name`, `initialize_timeout`, `resume_session_id?`. |
| `struct(crate) StdioExecServerCommand` | pub(crate) | `program`, `args`, `env`, `cwd?`. |
| `enum(crate) ExecServerTransportParams` | pub(crate) | `WebSocketUrl { websocket_url, connect_timeout, initialize_timeout }` ou `StdioCommand { command, initialize_timeout }`. |
| `trait HttpClient` | pub | `http_request(params) -> BoxFuture<Result<HttpRequestResponse, ExecServerError>>` + `http_request_stream(…) -> BoxFuture<…>`. |

**`connection`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum(crate) JsonRpcConnectionEvent` | pub(crate) | `Message(JSONRPCMessage)`, `Disconnected { reason? }`. |
| `enum(crate) JsonRpcTransport` | pub(crate) | `Stdio(StdioTransport)`, `WebSocket`. |
| `struct(crate) StdioTransport` | pub(crate) | Handle vers le processus stdio enfant. |
| `struct(crate) JsonRpcConnection` | pub(crate) | `outgoing_tx`, `incoming_rx`, `disconnected_rx`, `task_handles`, `transport`. |
| + 10 fns privées | privé | Supervision du processus stdio enfant, gestion des frames WebSocket (axum + tungstenite), sérialisation JSON-RPC. |

**`rpc`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum(crate) RpcCallError` | pub(crate) | `Closed`, `Json(serde_json::Error)`, `Server(JSONRPCErrorError)`. |
| `enum(crate) RpcClientEvent` | pub(crate) | `Notification(JSONRPCNotification)`, `Disconnected { reason? }`. |
| `enum(crate) RpcServerOutboundMessage` | pub(crate) | Réponse ou notification sortante du serveur. |
| `struct(crate) RpcNotificationSender` | pub(crate) | Envoie des réponses et notifications JSON-RPC depuis le serveur. |
| `struct(crate) RpcRouter<S>` | pub(crate) | Table de routage méthode → handler (`request`, `request_with_id`, `notification`). |
| `struct(crate) RpcClient` | pub(crate) | Client JSON-RPC : `call`, `notify`, `is_disconnected`, `pending_request_count`. |
| + 6 fns publiques(crate) | pub(crate) | `encode_server_message`, `invalid_request`, `method_not_found`, `invalid_params`, `not_found`, `internal_error`. |
| + 3 fns privées | privé | Décodage des params requêtes/notifications. |

**`environment`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct EnvironmentManager` | pub | Registre nommé d'environnements avec sélection du défaut et lock RwLock. |
| `struct Environment` | pub | Bundle `exec_backend + filesystem + http_client + local_runtime_paths`. Clone bon marché (Arc internes). |

**`environment_provider`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `trait EnvironmentProvider` | pub | `snapshot() -> Result<EnvironmentProviderSnapshot, ExecServerError>`. |
| `struct EnvironmentProviderSnapshot` | pub | `environments: Vec<(String, Environment)>`, `default: EnvironmentDefault`, `include_local: bool`. |
| `enum EnvironmentDefault` | pub | `Disabled`, `EnvironmentId(String)`. |
| `struct DefaultEnvironmentProvider` | pub | Lit `AILIANCE_CODER_EXEC_SERVER_URL` ; convertit `""` et `None` en local, `"none"` en désactivé. |

**`process`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum ExecProcessEvent` | pub | `Output(ProcessOutputChunk)`, `Exited { seq, exit_code }`, `Closed { seq }`, `Failed(String)`. |
| `struct ExecProcessEventReceiver` | pub | Receiver hybride replay + live broadcast. |
| `struct(crate) ExecProcessEventLog` | pub(crate) | Buffer replay borné (capacity en événements et en octets) + fan-out broadcast. |
| `struct StartedExecProcess` | pub | `process: Arc<dyn ExecProcess>`. |
| `trait ExecProcess` | pub | `process_id`, `subscribe_wake`, `subscribe_events`, `read`, `write`, `terminate`. |
| `trait ExecBackend` | pub | `start(ExecParams) -> Result<StartedExecProcess, ExecServerError>`. |

**`process_id`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ProcessId(String)` | pub | Newtype handle logique de processus ; `Deref<Target=str>`, `Display`, `From<String>`, `From<&str>`. |

**`environment_path`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct EnvironmentPathRef` | pub | `file_system: Arc<dyn ExecutorFileSystem>` + `path: AbsolutePathBuf`. Opérations async : `read_to_string`, `metadata`, `read_directory`, `canonicalize`, `join`, `parent`, `with_path`. |

**`local_process`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct(crate) LocalProcess` | pub(crate) | `impl ExecBackend` : lance des processus natifs via `tokio::process::Command`, maintient un registre interne de processus en cours. |
| `struct LocalExecProcess` | privé | `impl ExecProcess` pour un processus local. |
| + 10 fns privées | privé | Gestion des chunks de sortie retenus, environnement shell, notification RPC, arbre de processus. |

**`remote_process`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct(crate) RemoteProcess` | pub(crate) | `impl ExecBackend` via `LazyRemoteExecServerClient`. |
| `struct RemoteExecProcess` | privé | `impl ExecProcess` ; appels `exec_read`/`exec_write`/`terminate` sur le client distant ; unregister au `Drop`. |

**`local_file_system`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `static LOCAL_FS` | pub | Instance globale `LazyLock<Arc<dyn ExecutorFileSystem>>` (non sandboxée). |
| `struct LocalFileSystem` | pub | `impl ExecutorFileSystem` : route vers `DirectFileSystem`, `UnsandboxedFileSystem` ou `SandboxedFileSystem` selon les runtime_paths et le contexte sandbox. |
| `struct(crate) UnsandboxedFileSystem` | pub(crate) | FS direct sans sandbox, rejette les `FileSystemSandboxContext` non nuls. |
| `struct(crate) DirectFileSystem` | pub(crate) | FS brut sans aucune vérification de sandbox. |
| + 8 fns privées | privé | Copie récursive, résolution de chemin existant, cwd sandbox, symlinks. |

**`remote_file_system`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct(crate) RemoteFileSystem` | pub(crate) | `impl ExecutorFileSystem` : tous les appels `fs/*` passent par `LazyRemoteExecServerClient`. |

**`sandboxed_file_system`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SandboxedFileSystem` | pub | `impl ExecutorFileSystem` : délègue à `FileSystemSandboxRunner`. |

**`fs_helper`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `const AILIANCE_CODER_FS_HELPER_ARG1` | pub | `"--coder-run-as-fs-helper"` : argument sentinelle pour détecter le mode helper. |
| `enum(crate) FsHelperRequest` | pub(crate) | Requêtes envoyées au sous-processus helper (ReadFile, WriteFile, CreateDirectory, GetMetadata, Canonicalize, ReadDirectory, Remove, Copy). |
| `enum(crate) FsHelperResponse` | pub(crate) | `Success(FsHelperPayload)` ou `Error(JSONRPCErrorError)`. |
| `enum(crate) FsHelperPayload` | pub(crate) | Variante par opération avec méthodes `expect_*`. |

**`fs_sandbox`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct(crate) FileSystemSandboxRunner` | pub(crate) | Lance le helper en sous-processus avec les permissions sandbox calculées. |
| + 10 fns privées | privé | Calcul des racines, permissions runtime, normalisation de la politique FS, environnement du helper, spawn. |

**`server`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `const DEFAULT_LISTEN_URL` | pub | `"ws://127.0.0.1:0"`. |
| `enum ExecServerListenUrlParseError` | pub | Erreurs de parsing d'URL d'écoute. |
| `fn run_main(listen_url, runtime_paths) -> Result<…>` | pub | Point d'entrée du serveur. |

**`server::transport`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum(crate) ExecServerListenTransport` | pub(crate) | `WebSocket { listener: TcpListener }`. |
| `fn(crate) parse_listen_url(url) -> Result<…>` | pub(crate) | Parse `ws://host:port` en `ExecServerListenTransport`. |
| `fn(crate) run_transport(…) -> Result<…>` | pub(crate) | Boucle accept : pour chaque connexion WebSocket, crée une `JsonRpcConnection` et lance `ConnectionProcessor::run_connection`. |

**`server::processor`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct(crate) ConnectionProcessor` | pub(crate) | Construit le routeur RPC, instancie `ExecServerHandler`, exécute la boucle de traitement d'une connexion. |

**`server::registry`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `fn(crate) build_router() -> RpcRouter<ExecServerHandler>` | pub(crate) | Câble chaque méthode (`initialize`, `process/*`, `fs/*`, `http/request`) vers la méthode handler correspondante. |

**`server::handler`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct(crate) ExecServerHandler` | pub(crate) | Agrège `ProcessHandler`, `FileSystemHandler`, `SessionRegistry` ; implémente toutes les méthodes JSON-RPC. |
| + méthodes(crate) | pub(crate) | `initialize`, `initialized`, `exec`, `exec_read`, `exec_write`, `terminate`, `http_request`, `fs_read_file`, `fs_write_file`, `fs_create_directory`, `fs_get_metadata`, `fs_canonicalize`, `fs_join`, `fs_parent`, `fs_read_directory`, `fs_remove`, `fs_copy`, `shutdown`, `is_session_attached`. |

**`server::file_system_handler`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct(crate) FileSystemHandler` | pub(crate) | Délègue chaque opération `fs/*` vers `LocalFileSystem` ou `SandboxedFileSystem`. |

**`server::process_handler`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct(crate) ProcessHandler` | pub(crate) | Façade fine autour de `LocalProcess` ; expose `exec`, `exec_read`, `exec_write`, `terminate`, `shutdown`. |

**`server::session_registry`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct(crate) SessionRegistry` | pub(crate) | Gère les sessions attach/detach multi-connexions ; associe `session_id` → `SessionEntry`. |
| `struct(crate) SessionHandle` | pub(crate) | `session_id`, `connection_id`, `is_session_attached`, `process()`, `detach()`. |

**`relay`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `fn(crate) harness_connection_from_websocket<T,E>(…)` | pub(crate) | Construit une `JsonRpcConnection` avec framing relay (Protobuf + multiplexage). |
| `fn(crate) run_multiplexed_environment<S>(…)` | pub(crate) | Boucle de multiplexage des streams virtuels sur le WebSocket relay. |
| `struct VirtualStream` | privé | Stream virtuel avec identifiant et canaux mpsc. |
| + 6 fns privées | privé | Encodage/décodage des frames relay, sérialisation JSON-RPC dans Protobuf. |

**`remote`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RemoteEnvironmentConfig` | pub | `base_url`, `environment_id`, `name`. |
| `fn run_remote_environment(…) -> Result<…>` | pub | Boucle de connexion relay : appelle le registre REST, récupère l'URL WebSocket, connecte le relay. |
| `struct EnvironmentRegistryClient` | privé | Client REST du registre d'environnements Coder Cloud. |
| + 8 fns privées | privé | Normalisation URL, détection erreurs HTTP, extraction message d'erreur. |

**`runtime_paths`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ExecServerRuntimePaths` | pub | `coder_self_exe: AbsolutePathBuf`, `coder_linux_sandbox_exe: Option<AbsolutePathBuf>`. |

### 4.2 Fonctions et méthodes publiques sélectionnées

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `run_main(listen_url, runtime_paths) -> Result<()>` | pub | `server` | Démarre le serveur exec-server sur l'URL donnée. |
| `run_remote_environment(config, …) -> Result<()>` | pub | `remote` | Connecte le relay Coder Cloud et expose l'environnement via WebSocket multiplexé. |
| `run_fs_helper_main() -> !` | pub | `fs_helper_main` | Point d'entrée du mode helper FS embarqué. |
| `ExecServerClient::connect_websocket(url, opts)` | pub | `client_transport` | Connexion WebSocket directe avec timeout configurable. |
| `ExecServerClient::initialize(opts) -> Result<InitializeResponse>` | pub | `client` | Handshake JSON-RPC `initialize` → `initialized`. |
| `ExecServerClient::exec(params) -> Result<ExecResponse>` | pub | `client` | Lance un processus distant (`process/start`). |
| `ExecServerClient::read(params) -> Result<ReadResponse>` | pub | `client` | Lit la sortie bufférisée d'un processus. |
| `ExecServerClient::write(process_id, chunk) -> Result<WriteResponse>` | pub | `client` | Envoie des octets sur stdin. |
| `ExecServerClient::terminate(process_id) -> Result<TerminateResponse>` | pub | `client` | Termine un processus. |
| `ExecServerClient::fs_read_file / fs_write_file / …` | pub | `client` | 10 méthodes FS miroir du protocole. |
| `ExecServerClient::session_id() -> Option<String>` | pub | `client` | Session id négocié lors du handshake. |
| `ExecServerClient::http_request(params) -> Result<HttpRequestResponse>` | pub | `client::rpc_http_client` | Requête HTTP exécutée côté exécuteur (buffered). |
| `ExecServerClient::http_request_stream(params) -> Result<(Response, Stream)>` | pub | `client::rpc_http_client` | Idem, corps streamé via notifications `bodyDelta`. |
| `EnvironmentManager::from_coder_home(home, paths)` | pub | `environment` | Construit depuis `environments.toml` ou la variable d'env fallback. |
| `EnvironmentManager::from_env(paths)` | pub | `environment` | Construit depuis `AILIANCE_CODER_EXEC_SERVER_URL` uniquement. |
| `EnvironmentManager::default_environment()` | pub | `environment` | Retourne l'environnement par défaut. |
| `EnvironmentManager::upsert_environment(id, url)` | pub | `environment` | Ajoute ou remplace un environnement distant nommé à chaud. |
| `EnvironmentManager::default_environment_ids() -> Vec<String>` | pub | `environment` | Ids ordonnés pour le démarrage de thread (défaut en premier). |
| `Environment::get_exec_backend() -> Arc<dyn ExecBackend>` | pub | `environment` | Retourne le backend d'exécution (local ou distant). |
| `Environment::get_filesystem() -> Arc<dyn ExecutorFileSystem>` | pub | `environment` | Retourne le FS de l'environnement. |
| `Environment::get_http_client() -> Arc<dyn HttpClient>` | pub | `environment` | Retourne le client HTTP de l'environnement. |
| `EnvironmentPathRef::join / parent / canonicalize / read_to_string / metadata / read_directory` | pub | `environment_path` | Opérations async sur un chemin absolu dans son FS. |
| `ExecProcessEventReceiver::recv() -> Result<ExecProcessEvent>` | pub | `process` | Reçoit un événement en replay d'abord, puis live. |
| `ExecServerRuntimePaths::new(self_exe, sandbox_exe?)` | pub | `runtime_paths` | Construit les chemins runtime en validant l'absoluité. |
| `normalize_exec_server_url(url) -> (Option<String>, bool)` | pub(crate) | `environment_provider` | `""` / `None` → local, `"none"` → désactivé, WebSocket → distant. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `AILIANCE_CODER_EXEC_SERVER_URL_ENV_VAR` | pub `const &str` | `environment` | `"AILIANCE_CODER_EXEC_SERVER_URL"` |
| `LOCAL_ENVIRONMENT_ID` | pub `const &str` | `environment` | `"local"` |
| `REMOTE_ENVIRONMENT_ID` | pub `const &str` | `environment` | `"remote"` |
| `AILIANCE_CODER_FS_HELPER_ARG1` | pub `const &str` | `fs_helper` | `"--coder-run-as-fs-helper"` |
| `DEFAULT_LISTEN_URL` | pub `const &str` | `server::transport` | `"ws://127.0.0.1:0"` (port 0 = OS alloue) |
| `INITIALIZE_METHOD` | pub `const &str` | `protocol` | `"initialize"` |
| `INITIALIZED_METHOD` | pub `const &str` | `protocol` | `"initialized"` |
| `EXEC_METHOD` | pub `const &str` | `protocol` | `"process/start"` |
| `EXEC_READ_METHOD` | pub `const &str` | `protocol` | `"process/read"` |
| `EXEC_WRITE_METHOD` | pub `const &str` | `protocol` | `"process/write"` |
| `EXEC_TERMINATE_METHOD` | pub `const &str` | `protocol` | `"process/terminate"` |
| `EXEC_OUTPUT_DELTA_METHOD` | pub `const &str` | `protocol` | `"process/output"` |
| `EXEC_EXITED_METHOD` | pub `const &str` | `protocol` | `"process/exited"` |
| `EXEC_CLOSED_METHOD` | pub `const &str` | `protocol` | `"process/closed"` |
| `FS_READ_FILE_METHOD` | pub `const &str` | `protocol` | `"fs/readFile"` |
| `FS_WRITE_FILE_METHOD` | pub `const &str` | `protocol` | `"fs/writeFile"` |
| `FS_CREATE_DIRECTORY_METHOD` | pub `const &str` | `protocol` | `"fs/createDirectory"` |
| `FS_GET_METADATA_METHOD` | pub `const &str` | `protocol` | `"fs/getMetadata"` |
| `FS_CANONICALIZE_METHOD` | pub `const &str` | `protocol` | `"fs/canonicalize"` |
| `FS_JOIN_METHOD` | pub `const &str` | `protocol` | `"fs/join"` |
| `FS_PARENT_METHOD` | pub `const &str` | `protocol` | `"fs/parent"` |
| `FS_READ_DIRECTORY_METHOD` | pub `const &str` | `protocol` | `"fs/readDirectory"` |
| `FS_REMOVE_METHOD` | pub `const &str` | `protocol` | `"fs/remove"` |
| `FS_COPY_METHOD` | pub `const &str` | `protocol` | `"fs/copy"` |
| `HTTP_REQUEST_METHOD` | pub `const &str` | `protocol` | `"http/request"` |
| `HTTP_REQUEST_BODY_DELTA_METHOD` | pub `const &str` | `protocol` | `"http/request/bodyDelta"` |
| `RELAY_MESSAGE_FRAME_VERSION` | privé `const u32` | `relay` | `1` |
| `CONNECT_TIMEOUT` | privé `const Duration` | `client` | `10 s` |
| `INITIALIZE_TIMEOUT` | privé `const Duration` | `client` | `10 s` |
| `PROCESS_EVENT_CHANNEL_CAPACITY` | privé `const usize` | `client` | `256` |
| `PROCESS_EVENT_RETAINED_BYTES` | privé `const usize` | `client` | `1 MiB` |
| `CHANNEL_CAPACITY` | pub(crate) `const usize` | `connection` | `128` |
| `WEBSOCKET_KEEPALIVE_INTERVAL` | pub(crate) `const Duration` | `connection` | `25 ms` (non-Windows) / `30 s` (Windows) |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `ExecServerClient` | `client::ExecServerClient` |
| `ExecServerError` | `client::ExecServerError` |
| `HttpResponseBodyStream` | `client::http_client::HttpResponseBodyStream` |
| `ReqwestHttpClient` | `client::http_client::ReqwestHttpClient` |
| `ExecServerClientConnectOptions` | `client_api::ExecServerClientConnectOptions` |
| `HttpClient` | `client_api::HttpClient` |
| `RemoteExecServerConnectArgs` | `client_api::RemoteExecServerConnectArgs` |
| `CopyOptions` | `coder_file_system::CopyOptions` |
| `CreateDirectoryOptions` | `coder_file_system::CreateDirectoryOptions` |
| `ExecutorFileSystem` | `coder_file_system::ExecutorFileSystem` |
| `FileMetadata` | `coder_file_system::FileMetadata` |
| `FileSystemResult` | `coder_file_system::FileSystemResult` |
| `FileSystemSandboxContext` | `coder_file_system::FileSystemSandboxContext` |
| `ReadDirectoryEntry` | `coder_file_system::ReadDirectoryEntry` |
| `RemoveOptions` | `coder_file_system::RemoveOptions` |
| `AILIANCE_CODER_EXEC_SERVER_URL_ENV_VAR` | `environment` |
| `Environment` | `environment` |
| `EnvironmentManager` | `environment` |
| `LOCAL_ENVIRONMENT_ID` | `environment` |
| `REMOTE_ENVIRONMENT_ID` | `environment` |
| `EnvironmentPathRef` | `environment_path` |
| `DefaultEnvironmentProvider` | `environment_provider` |
| `EnvironmentProvider` | `environment_provider` |
| `AILIANCE_CODER_FS_HELPER_ARG1` | `fs_helper` |
| `run_fs_helper_main` | `fs_helper_main::main` |
| `LOCAL_FS` | `local_file_system` |
| `LocalFileSystem` | `local_file_system` |
| `ExecBackend` | `process` |
| `ExecProcess` | `process` |
| `ExecProcessEvent` | `process` |
| `ExecProcessEventReceiver` | `process` |
| `StartedExecProcess` | `process` |
| `ProcessId` | `process_id` |
| `ExecClosedNotification` | `protocol` |
| `ExecEnvPolicy` | `protocol` |
| `ExecExitedNotification` | `protocol` |
| `ExecOutputDeltaNotification` | `protocol` |
| `ExecOutputStream` | `protocol` |
| `ExecParams` | `protocol` |
| `ExecResponse` | `protocol` |
| `FsCanonicalizeParams / Response` | `protocol` |
| `FsCopyParams / Response` | `protocol` |
| `FsCreateDirectoryParams / Response` | `protocol` |
| `FsGetMetadataParams / Response` | `protocol` |
| `FsJoinParams / Response` | `protocol` |
| `FsParentParams / Response` | `protocol` |
| `FsReadDirectoryEntry / Params / Response` | `protocol` |
| `FsReadFileParams / Response` | `protocol` |
| `FsRemoveParams / Response` | `protocol` |
| `FsWriteFileParams / Response` | `protocol` |
| `HttpHeader` | `protocol` |
| `HttpRequestBodyDeltaNotification` | `protocol` |
| `HttpRequestParams` | `protocol` |
| `HttpRequestResponse` | `protocol` |
| `InitializeParams / Response` | `protocol` |
| `ProcessOutputChunk` | `protocol` |
| `ReadParams / Response` | `protocol` |
| `TerminateParams / Response` | `protocol` |
| `WriteParams / Response / WriteStatus` | `protocol` |
| `RemoteEnvironmentConfig` | `remote` |
| `run_remote_environment` | `remote` |
| `ExecServerRuntimePaths` | `runtime_paths` |
| `DEFAULT_LISTEN_URL` | `server` |
| `ExecServerListenUrlParseError` | `server` |
| `run_main` | `server` |

---

## 5. Diagramme d'architecture (modules et relations)

```mermaid
graph TD
    subgraph crate["crate coder_exec_server"]
        LIB["lib.rs\n(façade pub use)"]

        subgraph proto_mod["Protocole"]
            PROTO["protocol\nméthodes JSON-RPC\nParams/Response/Notifications"]
            PID["process_id\nProcessId"]
            RTPATHS["runtime_paths\nExecServerRuntimePaths"]
        end

        subgraph env_mod["Environnements"]
            ENV["environment\nEnvironmentManager\nEnvironment"]
            ENVPROV["environment_provider\nEnvironmentProvider\nDefaultEnvironmentProvider"]
            ENVTOML["environment_toml\nTomlEnvironmentProvider"]
            ENVPATH["environment_path\nEnvironmentPathRef"]
        end

        subgraph exec_mod["Exécution"]
            PROC["process\nExecProcess · ExecBackend\nExecProcessEvent · EventLog"]
            LPROC["local_process\nLocalProcess"]
            RPROC["remote_process\nRemoteProcess"]
        end

        subgraph fs_mod["Système de fichiers"]
            LFS["local_file_system\nLocalFileSystem\nDirectFS · UnsandboxedFS"]
            RFS["remote_file_system\nRemoteFileSystem"]
            SFS["sandboxed_file_system\nSandboxedFileSystem"]
            FSHELPER["fs_helper\nFsHelperRequest/Response"]
            FSSANDBOX["fs_sandbox\nFileSystemSandboxRunner"]
        end

        subgraph client_mod["Client"]
            CLI["client\nExecServerClient\nExecServerError\nSessionState · Session"]
            CLAPI["client_api\nHttpClient · ExecServerTransportParams\nRemoteExecServerConnectArgs"]
            CLTRANS["client_transport\nconnect_websocket\nconnect_stdio_command"]
            HTTPCLI["client::http_client\nReqwestHttpClient\nHttpResponseBodyStream"]
        end

        subgraph server_mod["Serveur"]
            SRV["server\nrun_main\nDEFAULT_LISTEN_URL"]
            SRVTRANS["server::transport\nparse_listen_url\nrun_transport"]
            PROC_HDL["server::process_handler\nProcessHandler"]
            FS_HDL["server::file_system_handler\nFileSystemHandler"]
            HANDLER["server::handler\nExecServerHandler"]
            PROC_REG["server::processor\nConnectionProcessor"]
            ROUTER["server::registry\nbuild_router"]
            SESS_REG["server::session_registry\nSessionRegistry · SessionHandle"]
        end

        subgraph infra_mod["Infrastructure JSON-RPC"]
            RPC["rpc\nRpcClient · RpcRouter\nRpcNotificationSender"]
            CONN["connection\nJsonRpcConnection\nStdioTransport"]
        end

        subgraph relay_mod["Relay Coder Cloud"]
            RELAY["relay\nharness_connection_from_websocket\nrun_multiplexed_environment"]
            RELAYPROTO["relay_proto\nRelayMessageFrame (Protobuf)"]
            REMOTE["remote\nRemoteEnvironmentConfig\nrun_remote_environment"]
        end
    end

    LIB --> env_mod & exec_mod & fs_mod & client_mod & server_mod & proto_mod & relay_mod

    CLI --> CLAPI & CLTRANS & RPC & CONN
    CLTRANS --> CONN
    ENV --> ENVPROV & ENVTOML & LPROC & RPROC & LFS & RFS & HTTPCLI
    SRV --> SRVTRANS --> PROC_REG --> HANDLER & ROUTER
    HANDLER --> PROC_HDL & FS_HDL & SESS_REG
    PROC_HDL --> LPROC
    FS_HDL --> LFS & SFS
    SFS --> FSSANDBOX --> FSHELPER
    LFS --> SFS
    RELAY --> RELAYPROTO
    REMOTE --> RELAY

    crate -.->|"ExecutorFileSystem"| CFILE["coder-file-system"]
    crate -.->|"FileSystemSandboxPolicy"| CPROTO["coder-protocol"]
    crate -.->|"AbsolutePathBuf"| CABSPATH["coder-utils-absolute-path"]
    crate -.->|"PTY"| CPTY["coder-utils-pty"]
    crate -.->|"TLS"| CTLS["coder-utils-rustls-provider"]
```

---

## 6. Diagramme de flux (cycle de vie d'un appel exec côté client)

```mermaid
flowchart TD
    A["Appelant\n(coder-core, coder-tools...)"] -->|"Environment::get_exec_backend()"| B["ExecBackend\n(LocalProcess ou RemoteProcess)"]
    B -->|"start(ExecParams)"| C{"Local ou distant ?"}

    C -->|"Local"| D["LocalProcess::exec\nspawn tokio::process::Command\nPTY ou pipe"]
    D --> E["LocalExecProcess\n(retained chunks + broadcast)"]

    C -->|"Distant"| F["LazyRemoteExecServerClient::get()\n→ ExecServerClient connecté"]
    F -->|"process/start JSON-RPC"| G["exec-server distant"]
    G --> H["RemoteExecProcess\n(session dans Inner::sessions)"]

    E & H --> I["StartedExecProcess\n{ process: Arc<dyn ExecProcess> }"]
    I --> J["ExecProcessEventReceiver\n.recv() → Output / Exited / Closed / Failed"]
    I --> K["ExecProcess::read(after_seq, max_bytes, wait_ms)\n→ ReadResponse { chunks, exited, closed }"]

    subgraph "Notifications push (distant uniquement)"
        G -->|"process/output notification"| N1["handle_server_notification"]
        G -->|"process/exited notification"| N1
        G -->|"process/closed notification"| N1
        N1 -->|"publish_ordered_event"| J
    end
```

---

## 7. Diagramme de séquence (connexion client et handshake)

```mermaid
sequenceDiagram
    participant Appelant as "Appelant (coder-core)"
    participant Client as "ExecServerClient"
    participant Transport as "JsonRpcConnection (WebSocket)"
    participant Serveur as "exec-server distant"
    participant SessionReg as "Inner::sessions (ArcSwap)"

    Appelant->>Client: connect_websocket(url, opts)
    Client->>Transport: from_websocket(stream, label)
    Transport->>Serveur: WebSocket upgrade

    Client->>Serveur: initialize { clientName, resumeSessionId? }
    Serveur-->>Client: { sessionId }
    Client->>Serveur: initialized {}
    Client-->>Appelant: ExecServerClient (prêt)

    Appelant->>Client: exec(ExecParams)
    Client->>Serveur: process/start { processId, argv, cwd, ... }
    Serveur-->>Client: { processId }
    Client->>SessionReg: insert_session(processId, SessionState)
    Client-->>Appelant: ExecResponse { processId }

    loop "Sortie process"
        Serveur-)Client: process/output { processId, seq, stream, chunk }
        Client->>SessionReg: get_session(processId)
        SessionReg-->>Client: SessionState
        Client->>Client: publish_ordered_event (réordonnancement par seq)
        Client-)Appelant: ExecProcessEvent::Output
    end

    Serveur-)Client: process/exited { processId, seq, exitCode }
    Client->>Client: publish_ordered_event
    Client-)Appelant: ExecProcessEvent::Exited

    Serveur-)Client: process/closed { processId, seq }
    Client->>Client: publish_ordered_event → published_closed = true
    Client->>SessionReg: remove_session(processId)
    Client-)Appelant: ExecProcessEvent::Closed
```

---

## 8. Points d'attention

- **Réordonnancement des notifications push** : `SessionState::publish_ordered_event`
  utilise un `BTreeMap<seq, event>` pour garantir l'ordre des chunks Output,
  Exited et Closed même si les notifications arrivent dans le désordre sur le
  WebSocket. Un événement `Closed` publié avant sa queue de sortie est mis en
  attente dans `pending` et n'est livré qu'une fois les séquences précédentes
  reçues.

- **ArcSwap pour la table de sessions** : la table `ProcessId → SessionState`
  utilise `arc_swap::ArcSwap` pour que le chemin chaud des notifications
  (lecture de la table) soit sans verrou. Les écritures (insert/remove) sont
  sérialisées via un `Mutex<()>` séparé.

- **Déconnexion propagée à tout le travail en vol** : dès qu'une déconnexion
  est détectée, `record_disconnected` fixe un `OnceLock<String>`. Toutes les
  sessions actives reçoivent un `ExecProcessEvent::Failed` et tous les flux
  HTTP pendants sont terminés avec erreur. Les nouveaux appels `call()` et
  `register_session()` échouent immédiatement.

- **`LazyRemoteExecServerClient`** : reconnexion automatique uniquement pour
  les transports WebSocket. Pour les transports stdio, la connexion existante
  est réutilisée sans reconnexion. La reconnexion est protégée par un
  `Semaphore(1)` pour éviter des connexions simultanées.

- **Protocole relay Coder Cloud** : `relay.rs` implémente un framing binaire
  Protobuf (`RelayMessageFrame`) par-dessus WebSocket, avec multiplexage de
  streams virtuels numérotés. Ce n'est pas du JSON-RPC pur : les messages
  JSON-RPC sont encapsulés dans les frames Protobuf. La version de frame
  `RELAY_MESSAGE_FRAME_VERSION = 1` est vérifiée à la réception.

- **`environments.toml`** : si présent dans `$AILIANCE_CODER_HOME`, ce fichier
  TOML permet de configurer plusieurs environnements nommés (WebSocket ou
  stdio) avec un défaut explicite. En l'absence du fichier, le comportement
  legacy `AILIANCE_CODER_EXEC_SERVER_URL` s'applique. La clé `"none"` désactive
  l'accès à l'environnement d'exécution.

- **FS helper sandboxé** : les opérations FS avec `FileSystemSandboxContext`
  sur l'environnement local passent par un sous-processus séparé lancé avec
  le même binaire (`--coder-run-as-fs-helper`). Ce helper reçoit les requêtes
  en JSON sur stdin et répond sur stdout. La politique de sandbox est appliquée
  dans le sous-processus via `coder-sandboxing`. Cela requiert que
  `ExecServerRuntimePaths` soit configuré ; en son absence, les appels
  sandboxés échouent avec `"sandboxed filesystem operations require configured
  runtime paths"`.

- **Deux modes de lecture de processus** : les consommateurs peuvent soit
  sonder (`ExecProcess::read` avec `after_seq` + `wait_ms`) soit recevoir des
  événements en push (`ExecProcess::subscribe_events`). L'`ExecProcessEventLog`
  maintient un buffer replay borné (256 événements ou 1 MiB) pour les
  abonnés tardifs.

- **`ProcessId` est un handle logique côté protocole**, pas un PID OS. Le
  client le choisit librement ; le serveur le valide pour unicité sur la
  connexion. Côté local, la correspondance avec le PID OS est interne à
  `LocalProcess`.

- **Keepalive WebSocket asymétrique** : l'intervalle de keepalive est de 25 ms
  sur non-Windows et 30 s sur Windows, conditionné par `#[cfg]`.

- **Tests d'intégration** : le dossier `tests/` contient 9 fichiers de tests
  d'intégration couvrant les processus (exec, stdio, PTY), le FS, la santé du
  serveur, le relay, le client HTTP, les WebSockets et la reconnexion. Ils
  utilisent `coder-test-binary-support` pour lancer le binaire compilé comme
  serveur de test.
