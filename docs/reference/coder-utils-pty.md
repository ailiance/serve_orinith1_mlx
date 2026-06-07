# `coder-utils-pty`

> Crate `lib` — dossier `coder-rs/utils/pty`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (10)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | — | `mod pipe`, `mod process_group`, `mod pty`, `const DEFAULT_OUTPUT_BYTES_CAP`, `use pipe`, `use process`, `type ExecCommandSession`, `type SpawnedPty`, `use pty`, `use win` |
| `src/pipe.rs` | — | `fn spawn_process`, `fn spawn_process_no_stdin`, `fn spawn_process_no_stdin_with_inherited_fds` |
| `src/process.rs` | — | `struct TerminalSize`, `struct PtyHandles`, `struct ProcessHandle`, `fn writer_sender`, `fn has_exited`, `fn exit_code`, `fn resize`, `fn close_stdin`, `fn request_terminate`, `fn terminate`, `fn combine_output_receivers`, `struct SpawnedProcess`, `struct ProcessDriver`, `fn spawn_from_driver` |
| `src/process_group.rs` | Process-group helpers shared by pipe/pty and shell command execution. This module centralizes the OS-specific pieces that ensure a spawned command can be cleaned up reliably: - `set_process_group` is called in `pre_exec` so the child starts its own   process group. - `detach_from_tty` starts a new session so non-interactive children do not   inherit the controlling TTY. - `kill_process_group_by_pid` targets the whole group (children/grandchildren) - `kill_process_group` targets a known process group ID directly   instead of a single PID. - `set_parent_death_signal` (Linux only) arranges for the child to receive a   `SIGTERM` when the parent exits, and re-checks the parent PID to avoid   races during fork/exec. On non-Unix platforms these helpers are no-ops. | `fn set_parent_death_signal`, `fn detach_from_tty`, `fn set_process_group`, `fn kill_process_group_by_pid`, `fn terminate_process_group`, `fn kill_process_group`, `fn kill_child_process_group` |
| `src/pty.rs` | — | `fn conpty_supported`, `fn spawn_process`, `fn spawn_process_with_inherited_fds` |
| `src/tests.rs` | — | — |
| `src/win/conpty.rs` | — | `struct ConPtySystem`, `struct RawConPty`, `fn new`, `fn pseudoconsole_handle`, `fn into_handles`, `fn resize`, `struct ConPtyMasterPty`, `struct ConPtySlavePty` |
| `src/win/mod.rs` | — | `use conpty`, `use psuedocon`, `struct WinChild`, `struct WinChildKiller` |
| `src/win/procthreadattr.rs` | — | `struct ProcThreadAttributeList`, `fn with_capacity`, `fn as_mut_ptr`, `fn set_pty` |
| `src/win/psuedocon.rs` | — | `type HPCON`, `const PSEUDOCONSOLE_RESIZE_QUIRK`, `const PSEUDOCONSOLE_PASSTHROUGH_MODE`, `fn CreatePseudoConsole`, `fn ResizePseudoConsole`, `fn ClosePseudoConsole`, `fn RtlGetVersion`, `fn conpty_supported`, `struct PsuedoCon`, `fn raw_handle`, `fn new`, `fn resize`, `fn spawn_command` |
