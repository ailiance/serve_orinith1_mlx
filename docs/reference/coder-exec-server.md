# `coder-exec-server`

> Crate `lib` — dossier `coder-rs/exec-server`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (51)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/client/http_client.rs` | HTTP client capability implementations shared by local and remote environments. This module is the facade for the environment-owned [`crate::HttpClient`] capability: - [`ReqwestHttpClient`] executes requests directly with `reqwest` - [`ExecServerClient`] forwards requests over the JSON-RPC transport - [`HttpResponseBodyStream`] presents buffered local bodies and streamed   remote `http/request/bodyDelta` notifications through one byte-stream API Runtime split: - orchestrator process: holds an `Arc<dyn HttpClient>` and chooses local or   remote execution - remote runtime: serves the `http/request` RPC and runs the concrete local   HTTP request there when the orchestrator uses [`ExecServerClient`] | `use reqwest_http_client`, `use response_body_stream` |
| `src/client/http_response_body_stream.rs` | Shared HTTP response-body stream plumbing for local and remote execution. This module owns the byte-stream type exposed by the `HttpClient` capability plus the remote-side routing table used to turn `http/request/bodyDelta` notifications back into per-request streams. | `struct HttpResponseBodyStream`, `fn recv` |
| `src/client/reqwest_http_client.rs` | `reqwest`-backed `HttpClient` implementation. This code runs wherever the real network request should originate: - in a local environment, that means the orchestrator process - in a remote environment, that means the remote runtime after the   orchestrator has forwarded `http/request` over JSON-RPC | `struct ReqwestHttpClient` |
| `src/client/rpc_http_client.rs` | JSON-RPC-backed `HttpClient` implementation. This code runs in the orchestrator process. It does not issue network requests directly; instead it forwards `http/request` to the remote runtime and then reconstructs streamed bodies from `http/request/bodyDelta` notifications on the shared connection. | `fn http_request`, `fn http_request_stream` |
| `src/client.rs` | — | `fn new`, `struct ExecServerClient`, `enum ExecServerError`, `fn initialize`, `fn exec`, `fn read`, `fn write`, `fn terminate`, `fn fs_read_file`, `fn fs_write_file`, `fn fs_create_directory`, `fn fs_get_metadata`, `fn fs_canonicalize`, `fn fs_join`, `fn fs_parent`, `fn fs_read_directory`, `fn fs_remove`, `fn fs_copy`, `fn session_id` |
| `src/client_api.rs` | — | `struct ExecServerClientConnectOptions`, `struct RemoteExecServerConnectArgs`, `trait HttpClient` |
| `src/client_transport.rs` | — | `fn connect_websocket` |
| `src/connection.rs` | — | — |
| `src/environment.rs` | — | `const AILIANCE_CODER_EXEC_SERVER_URL_ENV_VAR`, `struct EnvironmentManager`, `const LOCAL_ENVIRONMENT_ID`, `const REMOTE_ENVIRONMENT_ID`, `fn default_for_tests`, `fn without_environments`, `fn create_for_tests`, `fn from_codex_home`, `fn from_env`, `fn create_for_tests_with_local`, `fn default_environment`, `fn default_environment_id`, `fn default_environment_ids`, `fn try_local_environment`, `fn default_or_local_environment`, `fn get_environment`, `fn upsert_environment`, `struct Environment`, `fn create`, `fn is_remote`, `fn exec_server_url`, `fn local_runtime_paths`, `fn get_exec_backend`, `fn get_http_client`, `fn get_filesystem` |
| `src/environment_path.rs` | — | `struct EnvironmentPathRef`, `fn new`, `fn local`, `fn path`, `fn file_system`, `fn read_to_string`, `fn metadata`, `fn read_directory`, `fn with_path`, `fn join`, `fn parent`, `fn canonicalize` |
| `src/environment_provider.rs` | — | `trait EnvironmentProvider`, `struct EnvironmentProviderSnapshot`, `enum EnvironmentDefault`, `struct DefaultEnvironmentProvider`, `fn new`, `fn from_env` |
| `src/environment_toml.rs` | — | `fn deserialize` |
| `src/fs_helper.rs` | — | `const AILIANCE_CODER_FS_HELPER_ARG1` |
| `src/fs_helper_main.rs` | — | `fn main` |
| `src/fs_sandbox.rs` | — | — |
| `src/lib.rs` | — | `use client`, `use client_api`, `use coder_file_system`, `use environment`, `use environment_path`, `use environment_provider`, `use fs_helper`, `use fs_helper_main`, `use local_file_system`, `use process`, `use process_id`, `use protocol`, `use remote`, `use runtime_paths`, `use server` |
| `src/local_file_system.rs` | — | `static LOCAL_FS`, `struct LocalFileSystem`, `fn unsandboxed`, `fn with_runtime_paths` |
| `src/local_process.rs` | — | — |
| `src/process.rs` | — | `struct StartedExecProcess`, `enum ExecProcessEvent`, `struct ExecProcessEventReceiver`, `fn empty`, `fn recv`, `trait ExecProcess`, `trait ExecBackend` |
| `src/process_id.rs` | — | `struct ProcessId`, `fn new`, `fn as_str`, `fn into_inner` |
| `src/proto/coder.exec_server.relay.v1.rs` | — | `struct RelayMessageFrame`, `mod relay_message_frame`, `enum Body`, `struct RelayData`, `struct RelayAck`, `struct RelayResume`, `struct RelayReset`, `struct RelayHeartbeat` |
| `src/protocol.rs` | — | `const INITIALIZE_METHOD`, `const INITIALIZED_METHOD`, `const EXEC_METHOD`, `const EXEC_READ_METHOD`, `const EXEC_WRITE_METHOD`, `const EXEC_TERMINATE_METHOD`, `const EXEC_OUTPUT_DELTA_METHOD`, `const EXEC_EXITED_METHOD`, `const EXEC_CLOSED_METHOD`, `const FS_READ_FILE_METHOD`, `const FS_WRITE_FILE_METHOD`, `const FS_CREATE_DIRECTORY_METHOD`, `const FS_GET_METADATA_METHOD`, `const FS_CANONICALIZE_METHOD`, `const FS_JOIN_METHOD`, `const FS_PARENT_METHOD`, `const FS_READ_DIRECTORY_METHOD`, `const FS_REMOVE_METHOD`, `const FS_COPY_METHOD`, `const HTTP_REQUEST_METHOD`, `const HTTP_REQUEST_BODY_DELTA_METHOD`, `struct ByteChunk`, `fn into_inner`, `struct InitializeParams`, `struct InitializeResponse` … (+42) |
| `src/relay.rs` | — | — |
| `src/relay_proto.rs` | — | — |
| `src/remote.rs` | — | `struct RemoteEnvironmentConfig`, `fn new`, `fn run_remote_environment` |
| `src/remote_file_system.rs` | — | — |
| `src/remote_process.rs` | — | — |
| `src/rpc.rs` | — | — |
| `src/runtime_paths.rs` | — | `struct ExecServerRuntimePaths`, `fn from_optional_paths`, `fn new` |
| `src/sandboxed_file_system.rs` | — | `struct SandboxedFileSystem`, `fn new` |
| `src/server/file_system_handler.rs` | — | — |
| `src/server/handler/tests.rs` | — | — |
| `src/server/handler.rs` | — | — |
| `src/server/process_handler.rs` | — | — |
| `src/server/processor.rs` | — | — |
| `src/server/registry.rs` | — | — |
| `src/server/session_registry.rs` | — | — |
| `src/server/transport.rs` | — | `const DEFAULT_LISTEN_URL`, `enum ExecServerListenUrlParseError` |
| `src/server/transport_tests.rs` | _tests_ | — |
| `src/server.rs` | — | `use transport`, `fn run_main` |
| `tests/common/exec_server.rs` | _tests_ | — |
| `tests/common/mod.rs` | _tests_ | — |
| `tests/exec_process.rs` | _tests_ | — |
| `tests/file_system.rs` | _tests_ | — |
| `tests/health.rs` | _tests_ | — |
| `tests/http_client.rs` | _tests_ | — |
| `tests/http_request.rs` | _tests_ | — |
| `tests/initialize.rs` | _tests_ | — |
| `tests/process.rs` | _tests_ | — |
| `tests/relay.rs` | _tests_ | — |
| `tests/websocket.rs` | _tests_ | — |
