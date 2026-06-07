# `coder-app-server-transport`

> Crate `lib` — dossier `coder-rs/app-server-transport`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (20)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | — | `use outgoing_message`, `use transport` |
| `src/outgoing_message.rs` | — | `struct ConnectionId`, `enum OutgoingMessage`, `struct OutgoingResponse`, `struct OutgoingError`, `struct QueuedOutgoingMessage`, `fn new` |
| `src/transport/auth.rs` | — | `struct AppServerWebsocketAuthArgs`, `enum WebsocketAuthCliMode`, `struct AppServerWebsocketAuthSettings`, `enum AppServerWebsocketAuthConfig`, `enum AppServerWebsocketCapabilityTokenSource`, `struct WebsocketAuthPolicy`, `fn try_into_settings`, `fn policy_from_settings` |
| `src/transport/mod.rs` | — | `mod auth`, `const CHANNEL_CAPACITY`, `use remote_control`, `use stdio`, `use unix_socket`, `use websocket`, `fn app_server_control_socket_path`, `fn app_server_startup_lock_path`, `enum AppServerTransport`, `enum AppServerTransportParseError`, `const DEFAULT_LISTEN_URL`, `fn from_listen_url`, `enum TransportEvent`, `enum ConnectionOrigin` |
| `src/transport/remote_control/auth.rs` | — | — |
| `src/transport/remote_control/client_tracker.rs` | — | `use super` |
| `src/transport/remote_control/clients.rs` | — | — |
| `src/transport/remote_control/enroll.rs` | — | — |
| `src/transport/remote_control/mod.rs` | — | `use self`, `struct RemoteControlStartConfig`, `struct RemoteControlHandle`, `struct RemoteControlUnavailable`, `fn enable`, `fn disable`, `fn status`, `fn status_receiver`, `fn start_pairing`, `fn list_clients`, `fn revoke_client`, `fn start_remote_control` |
| `src/transport/remote_control/protocol.rs` | — | `struct ClientId`, `struct StreamId`, `fn new_random`, `enum ClientEvent`, `enum PongStatus`, `enum ServerEvent` |
| `src/transport/remote_control/segment.rs` | — | — |
| `src/transport/remote_control/segment_tests.rs` | _tests_ | — |
| `src/transport/remote_control/tests/clients_tests.rs` | _tests_ | — |
| `src/transport/remote_control/tests/pairing_tests.rs` | _tests_ | — |
| `src/transport/remote_control/tests.rs` | — | — |
| `src/transport/remote_control/websocket.rs` | — | — |
| `src/transport/stdio.rs` | — | `fn start_stdio_connection` |
| `src/transport/unix_socket.rs` | — | `fn start_control_socket_acceptor`, `fn prepare_control_socket_path`, `struct AppServerStartupLock`, `fn acquire_app_server_startup_lock` |
| `src/transport/unix_socket_tests.rs` | _tests_ | — |
| `src/transport/websocket.rs` | — | `fn start_websocket_acceptor` |
