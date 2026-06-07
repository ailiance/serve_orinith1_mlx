# `coder-windows-sandbox`

> Crate `lib` — dossier `coder-rs/windows-sandbox-rs`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (52)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `build.rs` | — | — |
| `src/acl.rs` | — | `fn fetch_dacl_handle`, `fn dacl_mask_allows`, `fn path_mask_allows`, `fn dacl_has_write_allow_for_sid`, `fn dacl_has_write_deny_for_sid`, `fn dacl_has_read_deny_for_sid`, `fn ensure_allow_mask_aces_with_inheritance`, `fn ensure_allow_mask_aces`, `fn ensure_allow_write_aces`, `fn add_allow_ace`, `fn add_deny_write_ace`, `fn add_deny_read_ace`, `fn revoke_ace`, `fn allow_null_device` |
| `src/allow.rs` | — | `struct AllowDenyPaths` |
| `src/audit.rs` | — | `fn audit_everyone_writable`, `fn apply_world_writable_scan_and_denies_for_permissions` |
| `src/bin/command_runner/main.rs` | — | — |
| `src/bin/command_runner/win/cwd_junction.rs` | — | `fn create_cwd_junction` |
| `src/bin/command_runner/win.rs` | Windows command runner used by the **elevated** sandbox path. The CLI launches this binary under the sandbox user when Windows sandbox level is Elevated. It connects to the IPC pipes, reads the framed `SpawnRequest`, derives a restricted token from the sandbox user, and spawns the child process via ConPTY (`tty=true`) or pipes (`tty=false`). It then streams output frames back to the parent, accepts stdin/terminate frames, and emits a final exit frame. The legacy restricted‑token path spawns the child directly and does not use this runner. | `fn main` |
| `src/bin/setup_main/main.rs` | — | — |
| `src/bin/setup_main/win/firewall.rs` | — | `fn ensure_offline_proxy_allowlist`, `fn ensure_offline_outbound_block` |
| `src/bin/setup_main/win/read_acl_mutex.rs` | — | — |
| `src/bin/setup_main/win/sandbox_users.rs` | — | `const SANDBOX_USERS_GROUP`, `fn ensure_sandbox_users_group`, `fn resolve_sandbox_users_group_sid`, `fn provision_sandbox_users`, `fn ensure_sandbox_user`, `fn ensure_local_user`, `fn ensure_local_group`, `fn ensure_local_group_member`, `fn resolve_sid`, `fn sid_bytes_to_psid` |
| `src/bin/setup_main/win/setup_runtime_bin.rs` | — | — |
| `src/bin/setup_main/win.rs` | — | `fn main` |
| `src/cap.rs` | — | `struct CapSids`, `fn cap_sid_file`, `fn load_or_create_cap_sids`, `fn workspace_cap_sid_for_cwd`, `fn writable_root_cap_sid_for_path`, `fn workspace_write_cap_sid_for_root`, `fn workspace_write_root_contains_path`, `fn workspace_write_root_overlaps_path`, `fn workspace_write_root_specificity` |
| `src/conpty/mod.rs` | ConPTY helpers for spawning sandboxed processes with a PTY on Windows. This module encapsulates ConPTY creation and process spawn with the required `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE` plumbing. It is shared by both the legacy restricted‑token path and the elevated runner path when unified_exec runs with `tty=true`. The helpers are not tied to the IPC layer and can be reused by other Windows sandbox flows that need a PTY. | `struct ConptyInstance`, `fn raw_handle`, `fn take_input_write`, `fn take_output_read`, `fn create_conpty`, `fn spawn_conpty_process_as_user` |
| `src/deny_read_acl.rs` | — | `fn plan_deny_read_acl_paths`, `fn apply_deny_read_acls` |
| `src/deny_read_resolver.rs` | — | `fn resolve_windows_deny_read_paths` |
| `src/deny_read_state.rs` | — | `fn sync_persistent_deny_read_acls` |
| `src/desktop.rs` | — | `struct LaunchDesktop`, `fn prepare`, `fn startup_info_desktop` |
| `src/dpapi.rs` | — | `fn protect`, `fn unprotect` |
| `src/elevated/ipc_framed.rs` | Framed IPC protocol used between the parent (CLI) and the elevated command runner. This module defines the JSON message schema (spawn request/ready, output, stdin, exit, error, terminate) plus length‑prefixed framing helpers for a byte stream. It is **elevated-path only**: the parent uses it to bootstrap the runner and stream unified_exec I/O over named pipes. The legacy restricted‑token path does not use this protocol, and non‑unified exec capture uses it only when running through the elevated runner. | `const IPC_PROTOCOL_VERSION`, `struct FramedMessage`, `enum Message`, `struct SpawnRequest`, `struct SpawnReady`, `struct OutputPayload`, `enum OutputStream`, `struct StdinPayload`, `struct ResizePayload`, `struct ExitPayload`, `struct ErrorPayload`, `struct EmptyPayload`, `fn encode_bytes`, `fn decode_bytes`, `fn write_frame`, `fn read_frame` |
| `src/elevated/mod.rs` | — | — |
| `src/elevated/runner_client.rs` | — | — |
| `src/elevated/runner_pipe.rs` | Named pipe helpers for the elevated Windows sandbox runner. This module generates paired pipe names, creates server‑side pipes with sandbox-user-scoped ACLs, and waits for the runner to connect. It is **elevated-path only** and is used by the parent to establish the IPC channel for both unified_exec sessions and elevated capture. The legacy restricted‑token path spawns the child directly and does not use these helpers. | `const PIPE_ACCESS_INBOUND`, `const PIPE_ACCESS_OUTBOUND`, `fn find_runner_exe`, `fn pipe_pair`, `fn create_named_pipe`, `fn connect_pipe` |
| `src/elevated_impl.rs` | — | `struct ElevatedSandboxProfileCaptureRequest`, `use crate`, `fn run_windows_sandbox_capture_for_permission_profile`, `use windows_impl`, `struct CaptureResult`, `use stub` |
| `src/env.rs` | — | `fn normalize_null_device_env`, `fn ensure_non_interactive_pager`, `fn inherit_path_env`, `fn apply_no_network_to_env` |
| `src/helper_materialization.rs` | — | `fn resolve_current_exe_for_launch` |
| `src/hide_users.rs` | — | `fn hide_newly_created_users`, `fn hide_current_user_profile_dir` |
| `src/identity.rs` | — | `struct SandboxCreds`, `fn sandbox_setup_is_complete`, `fn require_logon_sandbox_creds` |
| `src/lib.rs` | — | `struct WindowsSandboxCancellationToken`, `fn new`, `fn is_cancelled`, `use acl`, `use audit`, `use cap`, `use conpty`, `use deny_read_acl`, `use deny_read_resolver`, `use deny_read_state`, `use desktop`, `use dpapi`, `use elevated_impl`, `use helper_materialization`, `use hide_users`, `use identity`, `use ipc_framed`, `use logging`, `use path_normalization`, `use process`, `use resolved_permissions`, `use setup`, `use setup_error`, `use token`, `use unified_exec` … (+10) |
| `src/logging.rs` | — | `const LOG_FILE_PREFIX`, `const LOG_FILE_SUFFIX`, `const MAX_LOG_FILES`, `fn log_file_path_for_utc_date`, `fn current_log_file_path`, `fn current_log_file_path_for_codex_home`, `fn log_writer`, `fn log_start`, `fn log_success`, `fn log_failure`, `fn debug_log`, `fn log_note` |
| `src/path_normalization.rs` | — | `fn canonicalize_path`, `fn canonical_path_key` |
| `src/proc_thread_attr.rs` | — | `struct ProcThreadAttributeList`, `fn new`, `fn as_mut_ptr`, `fn set_pseudoconsole`, `fn set_handle_list` |
| `src/process.rs` | — | `struct CreatedProcess`, `fn make_env_block`, `fn create_process_as_user`, `enum StdinMode`, `enum StderrMode`, `struct PipeSpawnHandles`, `fn spawn_process_with_pipes`, `fn read_handle_loop` |
| `src/resolved_permissions.rs` | — | `struct ResolvedWindowsSandboxPermissions`, `enum WindowsSandboxTokenMode`, `fn token_mode_for_permission_profile`, `fn try_from_permission_profile`, `fn try_from_permission_profile_for_workspace_roots` |
| `src/sandbox_utils.rs` | Shared helper utilities for Windows sandbox setup. These helpers centralize small pieces of setup logic used across both legacy and elevated paths, including unified_exec sessions and capture flows. They cover coder home directory creation and git safe.directory injection so sandboxed users can run git inside a repo owned by the primary user. | `fn ensure_codex_home_exists`, `fn inject_git_safe_directory` |
| `src/setup.rs` | — | `const SETUP_VERSION`, `const OFFLINE_USERNAME`, `const ONLINE_USERNAME`, `fn sandbox_dir`, `fn sandbox_bin_dir`, `fn sandbox_secrets_dir`, `fn setup_marker_path`, `fn sandbox_users_path`, `struct SandboxSetupRequest`, `struct SetupRootOverrides`, `fn run_setup_refresh`, `fn run_setup_refresh_with_overrides`, `fn run_setup_refresh_with_extra_read_roots`, `struct SetupMarker`, `fn version_matches`, `struct SandboxUserRecord`, `struct SandboxUsersFile`, `fn run_elevated_setup`, `fn run_elevated_provisioning_setup` |
| `src/setup_error.rs` | — | `enum SetupErrorCode`, `fn as_str`, `struct SetupErrorReport`, `struct SetupFailure`, `fn new`, `fn from_report`, `fn metric_message`, `fn failure`, `fn extract_failure`, `fn setup_error_path`, `fn clear_setup_error_report`, `fn write_setup_error_report`, `fn read_setup_error_report`, `fn sanitize_setup_metric_tag_value` |
| `src/spawn_prep.rs` | — | — |
| `src/ssh_config_dependencies.rs` | — | — |
| `src/token.rs` | — | `fn world_sid`, `fn convert_string_sid_to_sid`, `struct LocalSid`, `fn from_string`, `fn as_ptr`, `fn get_current_token_for_restriction`, `fn get_logon_sid_bytes`, `fn create_readonly_token_with_cap`, `fn create_readonly_token_with_cap_from`, `fn create_workspace_write_token_with_caps_from`, `fn create_workspace_write_token_with_caps_and_user_from`, `fn create_readonly_token_with_caps_from`, `fn create_readonly_token_with_caps_and_user_from` |
| `src/unified_exec/backends/elevated.rs` | — | — |
| `src/unified_exec/backends/legacy.rs` | — | — |
| `src/unified_exec/backends/mod.rs` | — | — |
| `src/unified_exec/backends/windows_common.rs` | — | — |
| `src/unified_exec/mod.rs` | Unified exec session spawner for Windows sandboxing. This module is the thin orchestration layer for Windows unified-exec sessions. Backend-specific mechanics live in sibling modules: - `backends::legacy` adapts the direct restricted-token spawn path into a live session. - `backends::elevated` adapts the elevated command-runner IPC path into the same session API. - `backends::windows_common` holds the small shared Windows backend helpers   used by both. | `fn spawn_windows_sandbox_session_legacy`, `fn spawn_windows_sandbox_session_elevated_for_permission_profile` |
| `src/unified_exec/tests.rs` | — | — |
| `src/wfp/filter_specs.rs` | — | — |
| `src/wfp.rs` | — | `fn install_wfp_filters_for_account` |
| `src/wfp_setup.rs` | — | `fn install_wfp_filters` |
| `src/winutil.rs` | — | `fn to_wide`, `fn quote_windows_arg`, `fn argv_to_command_line`, `fn format_last_error`, `fn string_from_sid_bytes`, `fn resolve_sid` |
| `src/workspace_acl.rs` | — | `fn is_command_cwd_root`, `fn protect_workspace_codex_dir`, `fn protect_workspace_agents_dir` |
