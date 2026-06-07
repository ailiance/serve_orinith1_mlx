# `coder-app-server-daemon`

> Crate `lib` — dossier `coder-rs/app-server-daemon`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (11)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/backend/mod.rs` | — | `enum BackendKind` |
| `src/backend/pid.rs` | — | — |
| `src/backend/pid_tests.rs` | _tests_ | — |
| `src/client.rs` | — | — |
| `src/lib.rs` | — | `use backend`, `enum LifecycleCommand`, `enum LifecycleStatus`, `struct LifecycleOutput`, `struct BootstrapOptions`, `fn probe_app_server_version`, `enum BootstrapStatus`, `struct BootstrapOutput`, `enum RemoteControlStartOutput`, `struct RemoteControlReadyStatus`, `struct RemoteControlReadyOutput`, `enum RemoteControlMode`, `enum RemoteControlStatus`, `struct RemoteControlOutput`, `fn run`, `fn bootstrap`, `fn ensure_remote_control_started`, `fn ensure_remote_control_ready`, `fn enable_remote_control_on_socket`, `fn set_remote_control`, `fn run_pid_update_loop` |
| `src/managed_install.rs` | — | — |
| `src/managed_install_tests.rs` | _tests_ | — |
| `src/remote_control_client.rs` | — | — |
| `src/settings.rs` | — | — |
| `src/update_loop.rs` | — | — |
| `src/update_loop_tests.rs` | _tests_ | — |
