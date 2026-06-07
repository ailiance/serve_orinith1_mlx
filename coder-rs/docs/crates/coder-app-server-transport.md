# coder-app-server-transport

> Couche de transport de l'app-server : gère les connexions entrantes (stdio,
> socket Unix, WebSocket TCP, télécommande via ChatGPT) et unifie leur cycle de
> vie en un flux de `TransportEvent` consommé par la couche applicative.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-app-server-transport` est la **couche réseau basse** de l'app-server. Elle :

- Expose quatre modes de transport interchangeables : **stdio**, **socket Unix**
  (contrôle local), **WebSocket TCP** (accès réseau) et **remote-control**
  (tunnel WebSocket vers ChatGPT/chatgpt.com).
- Parse et valide l'URL `--listen` pour sélectionner le mode (`stdio://`,
  `unix://[PATH]`, `ws://IP:PORT`, `off`).
- Produit un flux de `TransportEvent` (`ConnectionOpened`, `IncomingMessage`,
  `ConnectionClosed`) consommé par `coder-app-server`.
- Gère l'**authentification WebSocket** en deux modes : jeton de capacité
  (SHA-256 constant-time) et JWT signé HS256 (avec vérification `exp`, `nbf`,
  `iss`, `aud`).
- Gère le protocole de télécommande (**remote-control**) : enrollment/refresh
  auprès de l'API ChatGPT, reconnexion avec backoff, segmentation/réassemblage
  des messages dépassant 100 Ko, suivi des clients distants par `ClientId` ×
  `StreamId`, persistance de l'enrollment dans SQLite via `coder-state`.

**Ce que la crate ne fait PAS :**

- Elle n'implémente pas la logique JSON-RPC applicative (c'est `coder-app-server`).
- Elle n'expose pas d'endpoints HTTP au sens fonctionnel (seuls `/readyz` et
  `/healthz` sont fournis comme sondes de santé triviales).
- Elle ne gère pas les sessions agent ni le protocole SQ/EQ de `coder-protocol`.

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-api` — `SharedAuthProvider` pour les en-têtes d'auth remote-control.
  - `coder-app-server-protocol` — types JSON-RPC partagés (`JSONRPCMessage`,
    `ServerRequest`, `ServerNotification`, `RequestId`, `RemoteControl*`…).
  - `coder-core` — `find_coder_home`, `util::backoff`.
  - `coder-login` — `AuthManager`, `UnauthorizedRecovery`, `default_client::build_reqwest_client`.
  - `coder-model-provider` — `auth_provider_from_auth`, `unauthenticated_auth_provider`.
  - `coder-state` — `StateRuntime` (persistence enrollment SQLite).
  - `coder-uds` — `UnixListener`, `UnixStream`, `prepare_private_socket_directory`, `is_stale_socket_path`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf`.
  - `coder-utils-rustls-provider` — `ensure_rustls_crypto_provider` (TLS remote-control).
- **Dépendances externes notables** :
  - `axum` (features `http1`, `json`, `tokio`, `ws`) — serveur WebSocket TCP.
  - `base64` — encodage des chunks remote-control.
  - `clap` — dérivation des arguments CLI d'auth WebSocket (`AppServerWebsocketAuthArgs`).
  - `constant_time_eq` — comparaison SHA-256 résistante aux timing attacks.
  - `futures` — `SinkExt`, `StreamExt` sur les flux WebSocket.
  - `gethostname` — nom du serveur dans l'enrollment remote-control.
  - `hmac` + `sha2` — vérification HS256 des JWT (tests).
  - `jsonwebtoken` — décodage JWT HS256 (auth WebSocket).
  - `owo-colors` — bannière de démarrage WebSocket colorée sur stderr.
  - `serde` / `serde_json` — sérialisation des messages et enveloppes.
  - `time` — validation `exp`/`nbf` JWT, expiry enrollment.
  - `tokio-tungstenite` — client WebSocket outbound (remote-control) et upgrade Unix socket.
  - `tokio-util` — `CancellationToken`.
  - `url` — validation et normalisation des URLs remote-control.
  - `uuid` (v7) — génération de `StreamId`.
- **Crates dépendantes** :
  - `coder-app-server` — consomme `TransportEvent`, démarre les accepteurs.
  - `coder-app-server-daemon` — initialise le transport au démarrage du démon.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` | — | Façade `pub use` : réexporte tout le public de `outgoing_message` et `transport`. |
| `outgoing_message` | privé | Types de messages sortants : `ConnectionId`, `OutgoingMessage`, `OutgoingResponse`, `OutgoingError`, `QueuedOutgoingMessage`. |
| `transport/mod.rs` | privé | Enum `AppServerTransport`, `TransportEvent`, `ConnectionOrigin`, helpers internes (`forward_incoming_message`, `enqueue_incoming_message`, `serialize_outgoing_message`, `next_connection_id`), constantes. |
| `transport/auth` | **pub** (via `pub use transport::auth`) | Auth WebSocket : args CLI, config, politique runtime, validation jeton de capacité et JWT HS256. |
| `transport/stdio` | privé | Connexion stdio : tâche de lecture ligne par ligne + tâche d'écriture stdout. |
| `transport/unix_socket` | privé | Socket Unix de contrôle : `AppServerStartupLock`, `prepare_control_socket_path`, accepteur WebSocket sur socket Unix. |
| `transport/unix_socket_tests` | `#[cfg(test)]` | Tests de l'accepteur Unix socket. |
| `transport/websocket` | privé | Accepteur WebSocket TCP (axum) + boucles inbound/outbound génériques paramétrées par `AppServerWebSocketMessage`. |
| `transport/remote_control/mod.rs` | privé | Orchestrateur remote-control : `RemoteControlHandle`, `start_remote_control`, gestion de l'enrollment courant, de l'enablement watch. |
| `transport/remote_control/auth` | privé | Chargement de l'auth ChatGPT depuis `AuthManager`, récupération après 401. |
| `transport/remote_control/protocol` | privé (pub `ClientId`) | Types de protocole remote-control : `RemoteControlTarget`, enveloppes `ClientEnvelope`/`ServerEnvelope`, events `ClientEvent`/`ServerEvent`, normalisation d'URL. |
| `transport/remote_control/enroll` | privé | Enrollment/refresh serveur, persistance SQLite, preview/redaction de corps de réponse. |
| `transport/remote_control/websocket` | privé | Boucle de connexion WebSocket remote-control : reconnexion avec backoff, writer/reader tasks, `BoundedOutboundBuffer`. |
| `transport/remote_control/client_tracker` | privé | `ClientTracker` : suivi des connexions clients distants par `(ClientId, StreamId)`, timeout idle, tâches outbound par client. |
| `transport/remote_control/segment` | privé | Segmentation/réassemblage des enveloppes serveur > 100 Ko en chunks base64. |
| `transport/remote_control/clients` | privé | API REST de gestion des clients distants (`list`, `revoke`). |
| `transport/remote_control/tests` | `#[cfg(test)]` | Tests d'intégration remote-control (pairing, clients). |
| `transport/remote_control/segment_tests` | `#[cfg(test)]` | Tests unitaires de segmentation. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits)

**`outgoing_message`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ConnectionId(u64)` | pub | Identifiant stable d'une connexion de transport. `Copy`, `Hash`, `Display`. |
| `enum OutgoingMessage` | pub | Message sortant serveur → client : `Request(ServerRequest)`, `AppServerNotification(ServerNotification)`, `Response(OutgoingResponse)`, `Error(OutgoingError)`. `#[serde(untagged)]`. |
| `struct OutgoingResponse` | pub | Réponse JSON-RPC : `id: RequestId`, `result: Result`. |
| `struct OutgoingError` | pub | Erreur JSON-RPC : `error: JSONRPCErrorError`, `id: RequestId`. |
| `struct QueuedOutgoingMessage` | pub | Message sortant avec `write_complete_tx: Option<oneshot::Sender<()>>` pour la signalisation de livraison. |

**`transport/mod.rs`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum AppServerTransport` | pub | Sélecteur de transport : `Stdio`, `UnixSocket { socket_path }`, `WebSocket { bind_address }`, `Off`. Implémente `FromStr`. |
| `enum AppServerTransportParseError` | pub | Erreurs de parsing de l'URL `--listen` : `UnsupportedListenUrl`, `InvalidUnixSocketPath`, `InvalidWebSocketListenUrl`. |
| `enum TransportEvent` | pub | Événements de transport : `ConnectionOpened { connection_id, origin, writer, disconnect_sender? }`, `ConnectionClosed { connection_id }`, `IncomingMessage { connection_id, message }`. |
| `enum ConnectionOrigin` | pub | Origine d'une connexion : `Stdio`, `InProcess`, `WebSocket`, `RemoteControl`. |
| `static CONNECTION_ID_COUNTER: AtomicU64` | privé | Compteur global d'identifiants de connexion. |

**`transport/auth`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct AppServerWebsocketAuthArgs` | pub | Arguments CLI Clap pour l'auth WebSocket (`--ws-auth`, `--ws-token-file`, `--ws-token-sha256`, `--ws-shared-secret-file`, `--ws-issuer`, `--ws-audience`, `--ws-max-clock-skew-seconds`). |
| `enum WebsocketAuthCliMode` | pub | `CapabilityToken`, `SignedBearerToken`. |
| `struct AppServerWebsocketAuthSettings` | pub | Config d'auth résolue : `config: Option<AppServerWebsocketAuthConfig>`. |
| `enum AppServerWebsocketAuthConfig` | pub | `CapabilityToken { source }` ou `SignedBearerToken { shared_secret_file, issuer?, audience?, max_clock_skew_seconds }`. |
| `enum AppServerWebsocketCapabilityTokenSource` | pub | `TokenFile { token_file }` ou `TokenSha256 { token_sha256: [u8; 32] }`. |
| `struct WebsocketAuthPolicy` | pub | Politique d'auth runtime avec `mode: Option<WebsocketAuthMode>`. |
| `enum WebsocketAuthMode` | `pub(crate)` | `CapabilityToken { token_sha256: [u8; 32] }` ou `SignedBearerToken { shared_secret, issuer?, audience?, max_clock_skew_seconds }`. |
| `struct WebsocketAuthError` | `pub(crate)` | Erreur d'auth avec `status_code: StatusCode` et `message: &'static str`. |
| `struct JwtClaims` | privé | Claims JWT décodés : `exp`, `nbf?`, `iss?`, `aud?`. |
| `enum JwtAudienceClaim` | privé | `Single(String)` ou `Multiple(Vec<String>)`. |

**`transport/websocket`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct WebSocketListenerState` | privé | État partagé de l'accepteur axum : `transport_event_tx`, `auth_policy: Arc<WebsocketAuthPolicy>`. |
| `enum IncomingWebSocketMessage` | `pub(crate)` | Surface réduite des messages WebSocket entrants : `Text(String)`, `Binary`, `Ping(Bytes)`, `Pong`, `Close`. |
| `trait AppServerWebSocketMessage` | `pub(crate)` | Abstraction sur les types de messages WebSocket concrets (axum vs tungstenite). Méthodes : `text(String) -> Self`, `pong(Bytes) -> Self`, `into_incoming(self) -> Option<IncomingWebSocketMessage>`. |

**`transport/unix_socket`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct AppServerStartupLock` | pub | Verrou de démarrage par fichier : `_file: std::fs::File` (lock exclusif via `file.lock()`). Libéré au drop. |
| `struct ControlSocketFileGuard` | privé | Supprime le fichier de socket Unix au drop. |

**`transport/remote_control/mod.rs`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RemoteControlStartConfig` | pub | Config de démarrage : `remote_control_url`, `installation_id`. |
| `struct RemoteControlHandle` | pub | Handle de contrôle du remote-control : enable/disable, status, start_pairing, list_clients, revoke_client. |
| `struct RemoteControlUnavailable` | pub | Erreur retournée par `enable()` quand SQLite est absent. |
| `struct QueuedServerEnvelope` | `pub(super)` | Enveloppe serveur en file : `event`, `client_id`, `stream_id`, `write_complete_tx?`. |
| `type CurrentRemoteControlEnrollment` | privé | `Arc<StdMutex<Option<RemoteControlEnrollment>>>`. |

**`transport/remote_control/protocol`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RemoteControlTarget` | `pub(super)` | URLs dérivées de la base : `websocket_url`, `enroll_url`, `refresh_url`, `pair_url`. |
| `struct EnrollRemoteServerRequest` | `pub(super)` | Corps de la requête d'enrollment : `name`, `os`, `arch`, `app_server_version`, `installation_id`. |
| `struct EnrollRemoteServerResponse` | `pub(super)` | Réponse d'enrollment : `server_id`, `environment_id`, `remote_control_token`, `expires_at`. |
| `struct RefreshRemoteServerRequest` | `pub(super)` | Corps du refresh : `server_id`, `installation_id`. |
| `struct StartRemoteControlPairingRequest` | `pub(super)` | `manual_code: bool`. |
| `struct StartRemoteControlPairingResponse` | `pub(super)` | `pairing_code`, `manual_pairing_code?`, `server_id`, `environment_id`, `expires_at`. |
| `struct ClientId(String)` | pub | Identifiant de client distant (transparent, sérialisable). |
| `struct StreamId(String)` | `pub(super)` | Identifiant de stream (UUID v7). Méthode : `new_random()`. |
| `enum ClientEvent` | `pub(super)` | Événements client : `ClientMessage { message }`, `ClientMessageChunk { segment_id, segment_count, message_size_bytes, message_chunk_base64 }`, `Ack { segment_id? }`, `Ping`, `ClientClosed`. |
| `struct ClientEnvelope` | `pub(crate)` | Enveloppe cliente : `event`, `client_id`, `stream_id?`, `seq_id?`, `cursor?`. |
| `enum PongStatus` | `pub(super)` | `Active`, `Unknown`. |
| `enum ServerEvent` | `pub(super)` | Événements serveur : `ServerMessage { message }`, `ServerMessageChunk { … }`, `Ack`, `Pong { status }`. |
| `struct ServerEnvelope` | `pub(crate)` | Enveloppe serveur : `event`, `client_id`, `stream_id`, `seq_id`. |

**`transport/remote_control/enroll`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RemoteControlEnrollment` | `pub(super)` | État d'enrollment : `remote_control_target`, `account_id`, `environment_id`, `server_id`, `server_name`, `remote_control_token?`, `expires_at?`. |

**`transport/remote_control/websocket`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct BoundedOutboundBuffer` | privé | Buffer d'envoi borné par `(ClientId, StreamId)` avec compteur `watch`. |
| `struct WebsocketState` | privé | État par connexion : `outbound_buffer`, `subscribe_cursor?`, `next_seq_id_by_stream`, `last_completed_client_chunk_seq_id_by_stream`, `client_segment_reassembler`. |
| `struct RemoteControlWebsocket` | `pub(crate)` | Machine à états de la boucle de connexion WebSocket remote-control. |
| `struct RemoteControlWebsocketConfig` | `pub(crate)` | Config : `remote_control_url`, `installation_id`, `remote_control_target?`, `server_name`. |
| `struct RemoteControlAuthContext<'a>` | `pub(super)` | Contexte d'auth passé aux fonctions de connexion : `auth_manager`, `auth_recovery`, `auth_change_rx`. |
| `enum ConnectOutcome` | privé | `Connected(Box<WebSocketStream<…>>)`, `Disabled`, `Shutdown`. |
| `enum ConnectionEndReason` | privé | `Shutdown`, `Disabled`, `EnabledWatchClosed`, `ConnectionWorkerStopped`. |
| `struct RemoteControlChannels` | `pub(super)` | Canaux injectés dans la websocket task : `transport_event_tx`, `status_publisher`, `current_enrollment`. |
| `struct RemoteControlStatusPublisher` | `pub(super)` | Publie les changements de statut de connexion via `watch::Sender`. |
| `struct RemoteControlConnectOptions<'a>` | `pub(super)` | Options de connexion : `installation_id`, `server_name`, `subscribe_cursor?`, `app_server_client_name?`. |

**`transport/remote_control/client_tracker`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ClientState` | privé | État d'un client distant : `connection_id`, `disconnect_token`, `last_activity_at`, `last_inbound_seq_id?`, `status_tx`. |
| `struct ClientTracker` | `pub(crate)` | Registre des clients distants actifs : `clients: HashMap<(ClientId, StreamId), ClientState>`, `legacy_stream_ids`, `join_set`, canaux. |
| `struct Stopped` | `pub(crate)` | Erreur de sentinel indiquant que le canal de transport events est fermé. |

**`transport/remote_control/segment`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ClientSegmentAssembly` | privé | Buffer de réassemblage d'un message fragmenté. |
| `struct ClientSegmentMetadata` | privé | Métadonnées d'une séquence de chunks : `seq_id`, `segment_count`, `message_size_bytes`. |
| `struct ClientSegmentReassembler` | `pub(super)` | Réassembleur de chunks clients, un par `ClientId`. |
| `enum ClientSegmentObservation` | `pub(super)` | `Forward(Box<ClientEnvelope>)`, `Pending`, `Dropped`. |
| `enum AssemblyUpdate` | privé | `Pending`, `Ignore`, `Drop`, `Complete(JSONRPCMessage)`. |
| `struct CountingWriter` | privé | `io::Write` qui compte seulement les octets (mesure de taille JSON sans allocation). |

**`transport/remote_control/clients`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ListRemoteControlClientsResponse` | privé | Réponse brute de l'API : `items`, `cursor?`. |
| `struct RemoteControlClientResponse` | privé | Client distant brut (désérialisé) avec champs optionnels device/app. |
| `enum ClientManagementRequest<'a>` | privé | `List { url, params }` ou `Revoke { url }`. |
| `struct ClientManagementResponse` | privé | Réponse HTTP brute : `status`, `headers`, `body`. |

### 4.2 Fonctions et méthodes

**`transport/mod.rs` — API publique**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `app_server_control_socket_path(coder_home: &Path) -> io::Result<AbsolutePathBuf>` | pub | Calcule le chemin du socket Unix de contrôle (`<home>/app-server-control/app-server-control.sock`). |
| `app_server_startup_lock_path(coder_home: &Path) -> io::Result<AbsolutePathBuf>` | pub | Calcule le chemin du verrou de démarrage (`<home>/app-server-control/app-server-startup.lock`). |
| `AppServerTransport::from_listen_url(listen_url: &str) -> Result<Self, AppServerTransportParseError>` | pub | Parse une URL `--listen` en variante de transport. |

**`transport/mod.rs` — fonctions internes**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `next_connection_id() -> ConnectionId` | privé | Incrémente `CONNECTION_ID_COUNTER` et retourne le prochain `ConnectionId`. |
| `forward_incoming_message(tx, writer, connection_id, payload: &str) -> bool` | `async` privé | Désérialise le payload JSON-RPC et l'enqueue. Retourne `false` si le canal est fermé. |
| `enqueue_incoming_message(tx, writer, connection_id, message) -> bool` | `async` privé | Tente `try_send` ; si plein et que c'est une `Request`, renvoie une erreur d'overload. Si pas une requête, bloque sur `send`. |
| `serialize_outgoing_message(msg: OutgoingMessage) -> Option<String>` | privé | Sérialise en JSON, loggue et retourne `None` en cas d'erreur. |

**`transport/auth`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `AppServerWebsocketAuthArgs::try_into_settings(self) -> anyhow::Result<AppServerWebsocketAuthSettings>` | pub | Valide et convertit les args CLI en config d'auth. Vérifie l'exclusivité des flags. |
| `policy_from_settings(settings: &AppServerWebsocketAuthSettings) -> io::Result<WebsocketAuthPolicy>` | pub | Construit la politique runtime : lit le fichier secret si nécessaire, valide la longueur minimale (32 octets). |
| `authorize_upgrade(headers: &HeaderMap, policy: &WebsocketAuthPolicy) -> Result<(), WebsocketAuthError>` | `pub(crate)` | Vérifie le token Bearer contre la politique active. |
| `is_unauthenticated_non_loopback_listener(bind_address, policy) -> bool` | `pub(crate)` | Retourne `true` si l'adresse n'est pas loopback et qu'aucune auth n'est configurée. |

**`transport/stdio`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `start_stdio_connection(transport_event_tx, stdio_handles, initialize_client_name_tx) -> IoResult<()>` | pub | Ouvre la connexion stdio et spawne les deux tâches (reader stdin / writer stdout). |

**`transport/unix_socket`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `start_control_socket_acceptor(socket_path, transport_event_tx, shutdown_token) -> IoResult<JoinHandle<()>>` | pub | Prépare, bind et démarre l'accepteur Unix socket. |
| `prepare_control_socket_path(socket_path: &Path) -> IoResult<()>` | pub | Crée le répertoire parent, vérifie qu'aucune instance n'écoute déjà ; supprime un socket périmé. |
| `acquire_app_server_startup_lock(startup_lock_path) -> IoResult<AppServerStartupLock>` | pub | Crée et verrouille (flock exclusif) le fichier de verrou de démarrage. |

**`transport/websocket`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `start_websocket_acceptor(bind_address, transport_event_tx, shutdown_token, auth_policy) -> IoResult<JoinHandle<()>>` | pub | Refuse si non-loopback sans auth ; bind, démarre axum avec routes `/readyz`, `/healthz` et fallback WebSocket. |
| `run_websocket_connection(writer, reader, transport_event_tx)` | `pub(crate) async` | Démarre les boucles inbound/outbound pour une connexion WebSocket concrète (type paramétré par `AppServerWebSocketMessage`). |

**`transport/remote_control/mod.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `start_remote_control(config, state_db?, auth_manager, transport_event_tx, shutdown_token, app_server_client_name_rx?, initial_enabled) -> io::Result<(JoinHandle<()>, RemoteControlHandle)>` | pub | Démarre la tâche WebSocket remote-control et retourne son handle de contrôle. |
| `RemoteControlHandle::enable(&self) -> Result<RemoteControlStatusChangedNotification, RemoteControlUnavailable>` | pub | Active le remote-control (nécessite SQLite). |
| `RemoteControlHandle::disable(&self) -> RemoteControlStatusChangedNotification` | pub | Désactive et efface l'enrollment courant. |
| `RemoteControlHandle::status(&self) -> RemoteControlStatusChangedNotification` | pub | Retourne le statut actuel. |
| `RemoteControlHandle::status_receiver(&self) -> watch::Receiver<…>` | pub | Abonnement aux changements de statut. |
| `RemoteControlHandle::start_pairing(&self, params) -> io::Result<RemoteControlPairingStartResponse>` | pub async | Lance le protocole de pairing (nécessite un enrollment actif et non expiré). |
| `RemoteControlHandle::list_clients(&self, params) -> io::Result<RemoteControlClientsListResponse>` | pub async | Liste les clients distants paginés. |
| `RemoteControlHandle::revoke_client(&self, params) -> io::Result<RemoteControlClientsRevokeResponse>` | pub async | Révoque un client distant. |

**`transport/remote_control/enroll`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `enroll_remote_control_server(target, auth, installation_id, server_name) -> io::Result<RemoteControlEnrollment>` | `pub(super) async` | POST `/enroll` et construit l'enrollment avec token et expiry. |
| `refresh_remote_control_server(auth, installation_id, enrollment) -> io::Result<()>` | `pub(super) async` | POST `/refresh`, met à jour le token dans l'enrollment existant. |
| `load_persisted_remote_control_enrollment(state_db?, target, account_id, client_name?) -> io::Result<Option<RemoteControlEnrollment>>` | `pub(super) async` | Charge depuis SQLite via `StateRuntime::get_remote_control_enrollment`. |
| `update_persisted_remote_control_enrollment(state_db?, target, account_id, client_name?, enrollment?) -> io::Result<()>` | `pub(super) async` | Upsert ou delete dans SQLite via `StateRuntime`. |
| `preview_remote_control_response_body(body: &[u8]) -> String` | `pub(crate)` | Tronque à 4 096 octets, redacte `remote_control_token`, `pairing_code`, `manual_pairing_code`. |
| `format_headers(headers: &HeaderMap) -> String` | `pub(crate)` | Extrait `x-request-id`/`x-oai-request-id` et `cf-ray` pour les messages d'erreur. |
| `RemoteControlEnrollment::should_refresh_server_token(&self) -> bool` | `pub(super)` | Vrai si le token est absent ou expire dans moins de 30 s. |
| `RemoteControlEnrollment::clear_server_token(&mut self)` | `pub(super)` | Efface le token et l'expiry sans toucher aux autres champs. |
| `RemoteControlEnrollment::start_pairing(&self, request) -> io::Result<RemoteControlPairingStartResponse>` | `pub(super) async` | POST `/pair` avec le token serveur. |

**`transport/remote_control/segment`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `split_server_envelope_for_transport(envelope: ServerEnvelope) -> io::Result<Vec<ServerEnvelope>>` | `pub(super)` | Découpe une enveloppe > 150 Ko en chunks base64. Retourne `vec![envelope]` si sous le seuil. |
| `ClientSegmentReassembler::observe(&mut self, envelope) -> ClientSegmentObservation` | `pub(super)` | Accumule un chunk ; retourne `Forward` quand le message est complet. |
| `ClientSegmentReassembler::invalidate_stream(&mut self, client_id, stream_id)` | `pub(super)` | Supprime l'assemblage en cours pour un stream. |
| `ClientSegmentReassembler::invalidate_client(&mut self, client_id)` | `pub(super)` | Supprime l'assemblage en cours pour un client entier. |
| `ClientSegmentReassembler::should_ignore_chunk(&self, client_id, stream_id, seq_id, segment_id) -> bool` | `pub(super)` | Vrai si le chunk est déjà livré (dédup sur reconnexion). |

**`transport/remote_control/client_tracker`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `ClientTracker::new(server_event_tx, transport_event_tx, shutdown_token) -> Self` | `pub(crate)` | Construit le tracker avec un token enfant. |
| `ClientTracker::handle_message(&mut self, envelope) -> Result<(), Stopped>` | `pub(crate) async` | Dispatche un `ClientEnvelope` : ouvre une connexion si `initialize`, route le message, gère le Ping/Pong, ferme sur `ClientClosed`. |
| `ClientTracker::bookkeep_join_set(&mut self) -> Option<(ClientId, StreamId)>` | `pub(crate) async` | Attend la prochaine tâche outbound terminée et retourne sa clé. |
| `ClientTracker::close_expired_clients(&mut self) -> Result<Vec<(ClientId, StreamId)>, Stopped>` | `pub(crate) async` | Ferme les clients inactifs depuis plus de 10 min. |
| `ClientTracker::close_client(&mut self, key) -> Result<(), Stopped>` | `pub(super) async` | Cancelle le token de déconnexion et envoie `ConnectionClosed`. |
| `ClientTracker::shutdown(&mut self)` | `pub(crate) async` | Cancelle le shutdown token, ferme tous les clients, draine le join set. |

**`transport/remote_control/clients`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `list_remote_control_clients(remote_control_url, auth_manager, params) -> io::Result<RemoteControlClientsListResponse>` | `pub(super) async` | GET `/wham/remote/control/environments/{env_id}/clients` avec pagination. |
| `revoke_remote_control_client(remote_control_url, auth_manager, params) -> io::Result<RemoteControlClientsRevokeResponse>` | `pub(super) async` | DELETE `/wham/remote/control/environments/{env_id}/clients/{client_id}`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `CHANNEL_CAPACITY` | pub `const usize` | `transport/mod` | `128` — capacité des canaux mpsc internes. |
| `APP_SERVER_CONTROL_SOCKET_DIR_NAME` | privé `const &str` | `transport/mod` | `"app-server-control"` |
| `APP_SERVER_CONTROL_SOCKET_FILE_NAME` | privé `const &str` | `transport/mod` | `"app-server-control.sock"` |
| `APP_SERVER_STARTUP_LOCK_FILE_NAME` | privé `const &str` | `transport/mod` | `"app-server-startup.lock"` |
| `OVERLOADED_ERROR_CODE` | privé `const i64` | `transport/mod` | `-32001` — code JSON-RPC d'overload. |
| `WEBSOCKET_OUTBOUND_CHANNEL_CAPACITY` | privé `const usize` | `transport/websocket` | `32 * 1024` — buffer sortant WebSocket plus large que le canal interne. |
| `DEFAULT_MAX_CLOCK_SKEW_SECONDS` | privé `const u64` | `transport/auth` | `30` |
| `MIN_SIGNED_BEARER_SECRET_BYTES` | privé `const usize` | `transport/auth` | `32` |
| `CONTROL_SOCKET_MODE` | privé `const u32` | `transport/unix_socket` | `0o600` (Unix uniquement) |
| `REMOTE_CONTROL_PROTOCOL_VERSION` | `pub(super) const &str` | `transport/remote_control/websocket` | `"3"` |
| `REMOTE_CONTROL_SEGMENT_TARGET_BYTES` | `pub(super) const usize` | `transport/remote_control/segment` | `100 * 1024` |
| `REMOTE_CONTROL_SEGMENT_MAX_BYTES` | `pub(super) const usize` | `transport/remote_control/segment` | `150 * 1024` |
| `REMOTE_CONTROL_REASSEMBLED_MAX_BYTES` | `pub(super) const usize` | `transport/remote_control/segment` | `100 * 1024 * 1024` |
| `REMOTE_CONTROL_SEGMENT_COUNT_MAX` | `pub(super) const usize` | `transport/remote_control/segment` | `1024` |
| `REMOTE_CONTROL_SEGMENT_ASSEMBLY_MAX_COUNT` | privé `const usize` | `transport/remote_control/segment` | `128` |
| `REMOTE_CONTROL_CLIENT_IDLE_TIMEOUT` | privé `const Duration` | `transport/remote_control/client_tracker` | `10 min` |
| `REMOTE_CONTROL_IDLE_SWEEP_INTERVAL` | `pub(crate) const Duration` | `transport/remote_control/client_tracker` | `30 s` |
| `REMOTE_CONTROL_ENROLL_TIMEOUT` | privé `const Duration` | `transport/remote_control/enroll` | `30 s` |
| `REMOTE_CONTROL_PAIRING_TIMEOUT` | privé `const Duration` | `transport/remote_control/enroll` | `30 s` |
| `REMOTE_CONTROL_RESPONSE_BODY_MAX_BYTES` | privé `const usize` | `transport/remote_control/enroll` | `4096` |
| `REMOTE_CONTROL_SERVER_TOKEN_REFRESH_SKEW_SECS` | privé `const i64` | `transport/remote_control/enroll` | `30` |
| `REMOTE_CONTROL_WEBSOCKET_PING_INTERVAL` | privé `const Duration` | `transport/remote_control/websocket` | `10 s` |
| `REMOTE_CONTROL_WEBSOCKET_PONG_TIMEOUT` | privé `const Duration` | `transport/remote_control/websocket` | `60 s` |
| `REMOTE_CONTROL_RECONNECT_BACKOFF_CAP` | privé `const Duration` | `transport/remote_control/websocket` | `30 s` |
| `REMOTE_CONTROL_WEBSOCKET_CONNECT_TIMEOUT` | privé `const Duration` | `transport/remote_control/websocket` | `30 s` |
| `REMOTE_CONTROL_CONNECTION_SHUTDOWN_TIMEOUT` | privé `const Duration` | `transport/remote_control/websocket` | `5 s` |
| `REMOTE_CONTROL_CLIENT_MANAGEMENT_TIMEOUT` | privé `const Duration` | `transport/remote_control/clients` | `30 s` |
| `REMOTE_CONTROL_ACCOUNT_ID_HEADER` | `pub(super) const &str` | `transport/remote_control/enroll` | `"chatgpt-account-id"` |
| `REMOTE_CONTROL_INSTALLATION_ID_HEADER` | `pub(super) const &str` | `transport/remote_control/enroll` | `"x-coder-installation-id"` |

### 4.4 API publique exportée (`pub use` depuis `lib.rs`)

| Réexport | Source |
|----------|--------|
| `ConnectionId` | `outgoing_message::ConnectionId` |
| `OutgoingError` | `outgoing_message::OutgoingError` |
| `OutgoingMessage` | `outgoing_message::OutgoingMessage` |
| `OutgoingResponse` | `outgoing_message::OutgoingResponse` |
| `QueuedOutgoingMessage` | `outgoing_message::QueuedOutgoingMessage` |
| `AppServerStartupLock` | `transport::unix_socket::AppServerStartupLock` |
| `AppServerTransport` | `transport::AppServerTransport` |
| `AppServerTransportParseError` | `transport::AppServerTransportParseError` |
| `CHANNEL_CAPACITY` | `transport::CHANNEL_CAPACITY` |
| `ConnectionOrigin` | `transport::ConnectionOrigin` |
| `RemoteControlHandle` | `transport::remote_control::RemoteControlHandle` |
| `RemoteControlStartConfig` | `transport::remote_control::RemoteControlStartConfig` |
| `RemoteControlUnavailable` | `transport::remote_control::RemoteControlUnavailable` |
| `TransportEvent` | `transport::TransportEvent` |
| `acquire_app_server_startup_lock` | `transport::unix_socket::acquire_app_server_startup_lock` |
| `app_server_control_socket_path` | `transport::app_server_control_socket_path` |
| `app_server_startup_lock_path` | `transport::app_server_startup_lock_path` |
| `auth` | `transport::auth` (module entier) |
| `prepare_control_socket_path` | `transport::unix_socket::prepare_control_socket_path` |
| `start_control_socket_acceptor` | `transport::unix_socket::start_control_socket_acceptor` |
| `start_remote_control` | `transport::remote_control::start_remote_control` |
| `start_stdio_connection` | `transport::stdio::start_stdio_connection` |
| `start_websocket_acceptor` | `transport::websocket::start_websocket_acceptor` |

---

## 5. Diagramme d'architecture (modules et relations)

```mermaid
graph TD
    subgraph crate["crate coder_app_server_transport"]
        LIB["lib.rs\n(façade pub use)"]

        subgraph out["Messages sortants"]
            OM["outgoing_message\nConnectionId · OutgoingMessage\nOutgoingResponse · OutgoingError\nQueuedOutgoingMessage"]
        end

        subgraph tr["transport/mod.rs"]
            CORE["AppServerTransport\nTransportEvent · ConnectionOrigin\nenqueue_incoming_message\nserialize_outgoing_message"]
        end

        subgraph auth_mod["auth"]
            AUTH["AppServerWebsocketAuthArgs\nWebsocketAuthPolicy\nWebsocketAuthMode\nauthorize_upgrade\npolicy_from_settings"]
        end

        subgraph transports["Transports locaux"]
            STDIO["stdio\nstart_stdio_connection"]
            UNIX["unix_socket\nAppServerStartupLock\nstart_control_socket_acceptor\nprepare_control_socket_path"]
            WS["websocket\nstart_websocket_acceptor\nrun_websocket_connection\nAppServerWebSocketMessage"]
        end

        subgraph rc["remote_control"]
            RCMOD["mod.rs\nRemoteControlHandle\nstart_remote_control\nQueuedServerEnvelope"]
            RCAUTH["auth\nRemoteControlConnectionAuth\nload_remote_control_auth\nrecover_remote_control_auth"]
            RCPROTO["protocol\nRemoteControlTarget\nClientEnvelope · ServerEnvelope\nClientEvent · ServerEvent\nClientId · StreamId\nnormalize_remote_control_url"]
            RCENROLL["enroll\nRemoteControlEnrollment\nenroll_remote_control_server\nrefresh_remote_control_server\nload/update_persisted_enrollment"]
            RCWS["websocket\nRemoteControlWebsocket\nBoundedOutboundBuffer\nWebsocketState\nconnect_remote_control_websocket"]
            RCTRACK["client_tracker\nClientTracker\nClientState"]
            RCSEG["segment\nClientSegmentReassembler\nsplit_server_envelope_for_transport"]
            RCCLIENTS["clients\nlist_remote_control_clients\nrevoke_remote_control_client"]
        end
    end

    LIB --> out & tr & auth_mod & transports & rc

    CORE --> OM
    STDIO --> CORE
    UNIX --> WS
    WS --> AUTH
    WS --> CORE

    RCMOD --> RCAUTH
    RCMOD --> RCPROTO
    RCMOD --> RCENROLL
    RCMOD --> RCWS
    RCMOD --> RCCLIENTS
    RCWS --> RCTRACK
    RCWS --> RCSEG
    RCWS --> RCENROLL
    RCWS --> RCAUTH
    RCTRACK --> RCPROTO
    RCSEG --> RCPROTO

    crate -.->|"JSONRPCMessage"| ASP["coder-app-server-protocol"]
    crate -.->|"AuthManager"| LOGIN["coder-login"]
    crate -.->|"StateRuntime"| STATE["coder-state"]
    crate -.->|"UnixListener"| UDS["coder-uds"]
    crate -.->|"AbsolutePathBuf"| ABS["coder-utils-absolute-path"]
    crate -.->|"ensure_rustls_crypto_provider"| RUSTLS["coder-utils-rustls-provider"]
```

---

## 6. Diagramme de flux (cycle de vie d'une connexion WebSocket)

```mermaid
flowchart TD
    A["Appel start_websocket_acceptor\nbind_address, auth_policy"] --> B{"Adresse loopback\nou auth configurée ?"}
    B -->|"non"| ERR["Erreur : listener non-loopback\nsans auth refusé"]
    B -->|"oui"| C["TcpListener::bind\naxum::serve avec graceful shutdown"]

    C --> D["Requête HTTP entrante"]
    D --> E{"En-tête Origin\nprésent ?"}
    E -->|"oui"| F["403 Forbidden\n(CSRF protection)"]
    E -->|"non"| G["authorize_upgrade\n(vérif. Bearer token)"]
    G -->|"401"| H["Rejet avec message"]
    G -->|"ok"| I["WebSocketUpgrade::on_upgrade\nrun_websocket_connection"]

    I --> J["next_connection_id\nmpsc::channel WEBSOCKET_OUTBOUND_CHANNEL_CAPACITY"]
    J --> K["TransportEvent::ConnectionOpened\n→ transport_event_tx"]

    K --> L["Tâche inbound\nrun_websocket_inbound_loop"]
    K --> M["Tâche outbound\nrun_websocket_outbound_loop"]

    L -->|"Text"| N["forward_incoming_message\nTransportEvent::IncomingMessage"]
    L -->|"Ping"| O["Pong via writer_control_tx"]
    L -->|"Close / Err"| P["Fin de boucle"]

    M -->|"writer_rx reçoit"| Q["serialize_outgoing_message\nwebsocket_writer.send"]
    M -->|"writer_control_rx Pong"| Q

    P --> R["disconnect_token.cancel\nAbort tâche opposée"]
    R --> S["TransportEvent::ConnectionClosed\n→ transport_event_tx"]
```

---

## 7. Diagramme de séquence (connexion remote-control avec enrollment)

```mermaid
sequenceDiagram
    participant AppServer as "coder-app-server"
    participant Handle as "RemoteControlHandle"
    participant WsTask as "RemoteControlWebsocket"
    participant EnrollAPI as "ChatGPT /wham/remote/control/server/enroll"
    participant WsAPI as "ChatGPT wss://.../server"
    participant Tracker as "ClientTracker"

    AppServer->>Handle: enable()
    Handle->>WsTask: enabled_tx.send(true)

    WsTask->>WsTask: wait_until_enabled()
    WsTask->>EnrollAPI: POST /enroll (auth, installation_id, server_name)
    EnrollAPI-->>WsTask: { server_id, environment_id, remote_control_token, expires_at }
    WsTask->>WsTask: update_persisted_enrollment (SQLite)

    WsTask->>WsAPI: WebSocket connect (Bearer token, x-coder-server-id, subscribe_cursor?)
    WsAPI-->>WsTask: 101 Switching Protocols

    WsTask->>WsTask: publish_status(Connected)
    WsTask->>WsTask: run_server_writer + run_websocket_reader

    WsAPI-->>WsTask: ClientEnvelope { event: ClientMessage(initialize), client_id, stream_id }
    WsTask->>Tracker: handle_message(initialize_envelope)
    Tracker->>AppServer: TransportEvent::ConnectionOpened { connection_id, origin: RemoteControl }
    Tracker->>AppServer: TransportEvent::IncomingMessage { connection_id, message: initialize }

    AppServer->>Handle: write OutgoingMessage via writer_tx
    Tracker->>WsTask: QueuedServerEnvelope { ServerEvent::ServerMessage }
    WsTask->>WsTask: split_server_envelope_for_transport (segmentation si > 150 Ko)
    WsTask->>WsAPI: ServerEnvelope { server_message / chunks, seq_id }

    WsAPI-->>WsTask: ClientEnvelope { event: Ack, seq_id }
    WsTask->>WsTask: outbound_buffer.ack(client_id, stream_id, seq_id)

    WsAPI-->>WsTask: Pong (réponse au Ping périodique)
    WsTask->>WsTask: reset pong_deadline

    WsAPI-->>WsTask: ClientEnvelope { event: ClientClosed }
    WsTask->>Tracker: handle_message(ClientClosed)
    Tracker->>AppServer: TransportEvent::ConnectionClosed
```

---

## 8. Points d'attention

- **Refus strict du listener non-loopback sans auth** : `start_websocket_acceptor`
  retourne une erreur `InvalidInput` si l'adresse n'est pas loopback et qu'aucun
  mode d'auth n'est configuré. C'est une protection de sécurité explicite, pas
  un défaut de configuration.

- **Protection CSRF sur le WebSocket TCP** : le middleware
  `reject_requests_with_origin_header` bloque toutes les requêtes portant un
  en-tête `Origin`. Cela empêche les pages web d'initier des connexions
  WebSocket vers un listener local.

- **Deux niveaux de buffer WebSocket** : le canal interne `CHANNEL_CAPACITY`
  (128) est utilisé pour les canaux stdio/Unix et les canaux de contrôle
  WebSocket. Le canal sortant WebSocket TCP utilise un buffer beaucoup plus
  grand (`WEBSOCKET_OUTBOUND_CHANNEL_CAPACITY = 32 768`) pour absorber les
  bursts de sortie de tour.

- **Overload sur requête JSON-RPC** : `enqueue_incoming_message` distingue les
  `Request` (retourne une erreur `-32001` immédiate si la file est pleine et que
  la file d'écriture est disponible) des autres messages (attend de façon
  bloquante). Cela garantit que les requêtes reçoivent toujours une réponse,
  même sous charge.

- **Segmentation remote-control** : `split_server_envelope_for_transport`
  découpe les enveloppes serveur > 150 Ko en chunks base64. La taille cible est
  100 Ko par chunk. La mesure de taille utilise un `CountingWriter` (implémente
  `io::Write` en ne comptant que les octets) pour éviter une allocation.

- **Réassemblage avec déduplication** : `ClientSegmentReassembler` maintient un
  assemblage par `ClientId`. Sur reconnexion, les chunks déjà livrés (seq_id
  connu) sont ignorés grâce à `last_completed_client_chunk_seq_id_by_stream`.
  Le réassembleur se limite à 128 assemblages simultanés (LRU par `last_chunk_seen_at`).

- **Buffer d'envoi persistant entre reconnexions** : `BoundedOutboundBuffer`
  conserve les `ServerEnvelope` non-ackés entre les cycles de connexion. Sur
  reconnexion, la tâche writer les renvoie avant de consommer de nouveaux
  événements. Le cursus `subscribe_cursor` permet au backend de reprendre la
  file du côté serveur.

- **Legacy stream_id** : `ClientTracker` maintient un dictionnaire
  `legacy_stream_ids` pour les clients qui n'envoient pas de `stream_id` (TODO
  marqué dans le code : à supprimer quand tous les clients seront mis à jour).

- **Enrollment SQLite obligatoire** : le remote-control exige `StateRuntime`
  pour persister l'enrollment. Si `state_db` est `None`, `enable()` retourne
  `RemoteControlUnavailable` et toute tentative de connexion échoue avec
  `ErrorKind::NotFound`.

- **Validation stricte des URLs remote-control** : seuls `chatgpt.com`,
  `*.chatgpt.com`, `chatgpt-staging.com`, `*.chatgpt-staging.com` (HTTPS) et
  `localhost` / `127.x.x.x` / `::1` (HTTP ou HTTPS) sont acceptés. Tout autre
  domaine est rejeté, y compris `chat.openai.com` et les homoglyphes.

- **Comparaison de tokens en temps constant** : `authorize_upgrade` en mode
  `CapabilityToken` utilise `constant_time_eq_32` pour éviter les attaques par
  timing. Le JWT HS256 est rejeté si l'algorithme n'est pas `HS256` (alg=none
  explicitement bloqué par `jsonwebtoken`).

- **`AssertUnwindSafe` sur la tâche remote-control** : `start_remote_control`
  wrappe `RemoteControlWebsocket::run` dans `catch_unwind` pour capturer les
  panics et les relancer via `std::panic::resume_unwind` après log, assurant
  que le crash remonte bien plutôt que d'être silencieusement absorbé.
