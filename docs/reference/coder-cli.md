# `coder-cli`

> Crate `lib` — dossier `coder-rs/cli`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (44)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `build.rs` | — | — |
| `src/app_cmd.rs` | — | `struct AppCommand`, `fn run_app` |
| `src/debug_sandbox/pid_tracker.rs` | — | — |
| `src/debug_sandbox/seatbelt.rs` | — | `struct SandboxDenial`, `struct DenialLogger` |
| `src/debug_sandbox.rs` | — | `fn run_command_under_seatbelt`, `fn run_command_under_landlock`, `fn run_command_under_windows_sandbox` |
| `src/desktop_app/mac.rs` | — | `fn run_mac_app_open_or_install` |
| `src/desktop_app/mod.rs` | — | `fn run_app_open_or_install` |
| `src/desktop_app/windows.rs` | — | `fn run_windows_app_open_or_install` |
| `src/doctor/background.rs` | Reports app-server daemon state without starting or stopping the daemon. The background-server check is deliberately passive. It reads the daemon state directory, PID files, settings file, and control socket path, then attempts only a bounded initialize probe when a socket already exists. That keeps doctor safe to run while the user is debugging startup or update-loop issues. | — |
| `src/doctor/git.rs` | — | — |
| `src/doctor/output/detail.rs` | Converts raw doctor detail strings into human-oriented rows. Checks intentionally store details as simple redacted `label: value` strings so JSON serialization and human rendering share the same source data. This module owns the presentation-only transformations: collapsing noisy booleans, truncating long paths for terminal output, grouping repeated values, and keeping the `--all` expansion behavior out of check construction. | — |
| `src/doctor/output.rs` | Renders doctor reports for terminal users. The renderer is intentionally separate from check construction so the JSON report can stay stable while the human view optimizes for scanability. It groups checks by concern, colors only status/actionable tokens, and redacts sensitive detail lines before showing them in detailed output. | — |
| `src/doctor/progress.rs` | — | — |
| `src/doctor/runtime.rs` | Captures how this Coder process was launched. Runtime diagnostics answer provenance questions that are hard to infer from user reports: which binary is running, which install channel it resembles, which platform it targets, and whether the search command comes from bundled package files or from PATH. | — |
| `src/doctor/system.rs` | — | — |
| `src/doctor/thread_inventory.rs` | Doctor check that compares rollout files against the SQLite thread inventory. | — |
| `src/doctor/title.rs` | — | — |
| `src/doctor/updates.rs` | Diagnoses whether Coder update paths target the running installation. Update diagnostics combine cached version metadata, install-channel hints, and bounded latest-version probes. For npm-managed launches, this module also verifies that npm install -g would update the package root that launched the current process, which catches PATH and prefix mismatches before the user runs an update command. | — |
| `src/doctor.rs` | Implements the `coder doctor` diagnostic report. Doctor is intentionally read-mostly: checks inspect the current installation, configuration, authentication, terminal, state paths, and bounded reachability probes without attempting repair or starting long-lived services. Each check returns a redacted, serializable row so the same data can back the human summary and `--json` support report. A failing check should describe the problem and remediation, but it should not mutate user state. That keeps the command safe to run before filing a support issue or while diagnosing a broken local installation. | `struct DoctorCommand`, `fn run_doctor` |
| `src/exit_status.rs` | — | — |
| `src/lib.rs` | — | `use debug_sandbox`, `use login`, `struct SeatbeltCommand`, `struct LandlockCommand`, `struct WindowsCommand` |
| `src/login.rs` | CLI login commands and their direct-user observability surfaces. The TUI path already installs a broader tracing stack with feedback, OpenTelemetry, and other interactive-session layers. Direct `coder login` intentionally does less: it preserves the existing stderr/browser UX and adds only a small file-backed tracing layer for login-specific targets. Keeping that setup local avoids pulling the TUI's session-oriented logging machinery into a one-shot CLI command while still producing a durable `coder-login.log` artifact that support can request from users. | `fn login_with_chatgpt`, `fn run_login_with_chatgpt`, `fn run_login_with_api_key`, `fn run_login_with_access_token`, `fn read_api_key_from_stdin`, `fn read_access_token_from_stdin`, `fn run_login_with_device_code`, `fn run_login_with_device_code_fallback_to_browser`, `fn run_login_status`, `fn run_logout` |
| `src/main.rs` | — | — |
| `src/marketplace_cmd.rs` | — | `struct MarketplaceCli`, `fn run` |
| `src/mcp_cmd.rs` | — | `struct McpCli`, `enum McpSubcommand`, `struct ListArgs`, `struct GetArgs`, `struct AddArgs`, `struct AddMcpTransportArgs`, `struct AddMcpStdioArgs`, `struct AddMcpStreamableHttpArgs`, `struct RemoveArgs`, `struct LoginArgs`, `struct LogoutArgs`, `fn run` |
| `src/plugin_cmd.rs` | — | `struct PluginCli`, `enum PluginSubcommand`, `struct AddPluginArgs`, `struct ListPluginsArgs`, `struct RemovePluginArgs`, `fn run_plugin_add`, `fn run_plugin_list`, `fn run_plugin_remove` |
| `src/remote_control_cmd.rs` | — | — |
| `src/sandbox_setup.rs` | — | — |
| `src/state_db_recovery.rs` | CLI recovery for local state database startup failures. This keeps user-facing repair and lock-contention handling out of the main CLI dispatch path while preserving the TUI startup error as the boundary type. | — |
| `src/wsl_paths.rs` | — | `use coder_utils_path`, `fn win_path_to_wsl`, `fn normalize_for_wsl` |
| `tests/app_server.rs` | _tests_ | — |
| `tests/debug_clear_memories.rs` | _tests_ | — |
| `tests/debug_models.rs` | _tests_ | — |
| `tests/exec_server.rs` | _tests_ | — |
| `tests/execpolicy.rs` | _tests_ | — |
| `tests/features.rs` | _tests_ | — |
| `tests/login.rs` | _tests_ | — |
| `tests/marketplace_add.rs` | _tests_ | — |
| `tests/marketplace_remove.rs` | _tests_ | — |
| `tests/marketplace_upgrade.rs` | _tests_ | — |
| `tests/mcp_add_remove.rs` | _tests_ | — |
| `tests/mcp_list.rs` | _tests_ | — |
| `tests/plugin_cli.rs` | _tests_ | — |
| `tests/update.rs` | _tests_ | — |
