# `coder-shell-command`

> Crate `lib` — dossier `coder-rs/shell-command`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Command parsing and safety utilities shared across Coder crates.

## Fichiers (11)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/bash.rs` | — | `fn try_parse_shell`, `fn try_parse_word_only_commands_sequence`, `fn extract_bash_command`, `fn parse_shell_lc_plain_commands`, `fn parse_shell_lc_single_command_prefix` |
| `src/command_safety/is_dangerous_command.rs` | — | `fn command_might_be_dangerous`, `fn is_dangerous_powershell_words` |
| `src/command_safety/is_safe_command.rs` | — | `fn is_known_safe_command`, `fn is_safe_powershell_words` |
| `src/command_safety/mod.rs` | — | `mod is_dangerous_command`, `mod is_safe_command` |
| `src/command_safety/powershell_parser.rs` | — | — |
| `src/command_safety/windows_dangerous_commands.rs` | — | `fn is_dangerous_command_windows` |
| `src/command_safety/windows_safe_commands.rs` | — | `fn is_safe_command_windows` |
| `src/lib.rs` | Command parsing and safety utilities shared across Coder crates. | `mod bash`, `mod parse_command`, `mod powershell`, `use command_safety` |
| `src/parse_command.rs` | — | `fn shlex_join`, `fn extract_shell_command`, `fn parse_command`, `fn parse_command_impl` |
| `src/powershell.rs` | — | `const UTF8_OUTPUT_PREFIX`, `fn prefix_powershell_script_with_utf8`, `fn extract_powershell_command`, `fn parse_powershell_command_into_plain_commands`, `fn try_find_powershell_executable_blocking`, `fn try_find_pwsh_executable_blocking` |
| `src/shell_detect.rs` | — | — |
