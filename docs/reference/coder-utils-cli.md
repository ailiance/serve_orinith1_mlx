# `coder-utils-cli`

> Crate `lib` — dossier `coder-rs/utils/cli`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (7)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/approval_mode_cli_arg.rs` | Standard type to use with the `--approval-mode` CLI option. | `enum ApprovalModeCliArg` |
| `src/config_override.rs` | Support for `-c key=value` overrides shared across Coder CLI tools. This module provides a [`CliConfigOverrides`] struct that can be embedded into a `clap`-derived CLI struct using `#[clap(flatten)]`. Each occurrence of `-c key=value` (or `--config key=value`) will be collected as a raw string. Helper methods are provided to convert the raw strings into key/value pairs as well as to apply them onto a mutable `serde_json::Value` representing the configuration tree. | `struct CliConfigOverrides`, `fn prepend_root_overrides`, `fn parse_overrides`, `fn apply_on_value` |
| `src/format_env_display.rs` | — | `fn format_env_display` |
| `src/lib.rs` | — | `use approval_mode_cli_arg`, `use coder_protocol`, `use config_override`, `use format_env_display`, `use resume_command`, `use sandbox_mode_cli_arg`, `use shared_options` |
| `src/resume_command.rs` | Shared formatting for user-facing `coder resume` command hints. | `fn resume_command`, `fn resume_hint` |
| `src/sandbox_mode_cli_arg.rs` | Standard type to use with the `--sandbox` (`-s`) CLI option. This mirrors the variants of [`coder_protocol::protocol::SandboxPolicy`], but without any of the associated data so it can be expressed as a simple flag on the command-line. Users that need to tweak the advanced options for `workspace-write` can continue to do so via `-c` overrides or their `config.toml`. | `enum SandboxModeCliArg` |
| `src/shared_options.rs` | Shared command-line flags used by both interactive and non-interactive Coder entry points. | `struct SharedCliOptions`, `fn inherit_exec_root_options`, `fn apply_subcommand_overrides` |
