# `coder-shell-escalation`

> Crate `lib` — dossier `coder-rs/shell-escalation`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (10)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/bin/main_execve_wrapper.rs` | — | `use coder_shell_escalation` |
| `src/lib.rs` | — | `use unix` |
| `src/unix/escalate_client.rs` | — | `fn run_shell_escalation_execve_wrapper` |
| `src/unix/escalate_protocol.rs` | — | `const ESCALATE_SOCKET_ENV_VAR`, `const EXEC_WRAPPER_ENV_VAR`, `struct EscalateRequest`, `struct EscalateResponse`, `enum EscalationDecision`, `enum EscalationExecution`, `fn run`, `fn escalate`, `fn deny`, `enum EscalateAction`, `struct SuperExecMessage`, `struct SuperExecResult` |
| `src/unix/escalate_server.rs` | — | `trait ShellCommandExecutor`, `struct ExecParams`, `struct ExecResult`, `struct PreparedExec`, `struct EscalationSession`, `fn env`, `fn close_client_socket`, `struct EscalateServer`, `fn new`, `fn exec`, `fn start_session` |
| `src/unix/escalation_policy.rs` | — | `trait EscalationPolicy` |
| `src/unix/execve_wrapper.rs` | Entrypoints for execve interception helper binaries. | `struct ExecveWrapperCli`, `fn main_execve_wrapper` |
| `src/unix/mod.rs` | Unix shell-escalation protocol implementation. A patched shell invokes an exec wrapper on every `exec()` attempt. The wrapper sends an `EscalateRequest` over the inherited `AILIANCE_CODER_ESCALATE_SOCKET`, and the server decides whether to run the command directly (`Run`) or execute it on the server side (`Escalate`). Of key importance is the `EscalateRequest` includes a file descriptor for a socket that the server can use to send the response to the execve wrapper. In this way, all descendents of the Server process can use the file descriptor specified by the `AILIANCE_CODER_ESCALATE_SOCKET` environment variable to _send_ escalation requests, but responses are read from a separate socket that is created for each request, which allows the server to handle multiple concurrent escalation requests. ### Escalation flow Command  Server  Shell  Execve Wrapper          \|          o----->o          \|      \|          \|      o--(exec)-->o          \|      \|           \|          \|o<-(EscalateReq)--o          \|\|     \|           \|          \|o--(Escalate)---->o          \|\|     \|           \|          \|o<---------(fds)--o          \|\|     \|           \|   o<------o     \|           \|   \|      \|\|     \|           \|   x------>o     \|           \|          \|\|     \|           \|          \|x--(exit code)--->o          \|      \|           \|          \|      o<--(exit)--x          \|      \|          o<-----x ### Non-escalation flow Server  Shell  Execve Wrapper  Command   \|   o----->o   \|      \|   \|      o--(exec)-->o   \|      \|           \|   \|o<-(EscalateReq)--o   \|\|     \|           \|   \|o-(Run)---------->o   \|      \|           \|   \|      \|           x--(exec)-->o   \|      \|                       \|   \|      o<--------------(exit)--x   \|      \|   o<-----x | `use self`, `use coder_protocol` |
| `src/unix/socket.rs` | — | `fn from_fd`, `fn pair`, `fn send_with_fds`, `fn receive_with_fds`, `fn send`, `fn receive`, `fn into_inner`, `fn from_raw_fd` |
| `src/unix/stopwatch.rs` | — | `struct Stopwatch`, `fn new`, `fn unlimited`, `fn cancellation_token`, `fn pause_for` |
