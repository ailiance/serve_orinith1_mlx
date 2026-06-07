# `coder-terminal-detection`

> Crate `lib` — dossier `coder-rs/terminal-detection`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Terminal detection utilities. This module feeds terminal metadata into OpenTelemetry user-agent logging and into terminal-specific configuration choices in the TUI.

## Fichiers (2)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | Terminal detection utilities. This module feeds terminal metadata into OpenTelemetry user-agent logging and into terminal-specific configuration choices in the TUI. | `struct TerminalInfo`, `enum TerminalName`, `enum Multiplexer`, `fn is_zellij`, `fn user_agent`, `fn terminal_info` |
| `src/terminal_tests.rs` | _tests_ | — |
