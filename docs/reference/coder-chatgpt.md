# `coder-chatgpt`

> Crate `lib` — dossier `coder-rs/chatgpt`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (10)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/apply_command.rs` | — | `struct ApplyCommand`, `fn run_apply_command`, `fn apply_diff_from_task` |
| `src/chatgpt_client.rs` | — | — |
| `src/connectors.rs` | — | `use coder_core`, `fn list_connectors`, `fn list_all_connectors`, `fn list_cached_all_connectors`, `fn list_all_connectors_with_options`, `fn connectors_for_plugin_apps`, `fn merge_connectors_with_accessible` |
| `src/get_task.rs` | — | `struct GetTaskResponse`, `struct AssistantTurn`, `enum OutputItem`, `struct PrOutputItem`, `struct OutputDiff` |
| `src/lib.rs` | — | `mod apply_command`, `mod connectors`, `mod get_task`, `mod workspace_settings` |
| `src/workspace_settings.rs` | — | `struct WorkspaceSettingsCache`, `fn coder_plugins_enabled_for_workspace` |
| `src/workspace_settings_tests.rs` | _tests_ | — |
| `tests/all.rs` | _tests_ | — |
| `tests/suite/apply_command_e2e.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
