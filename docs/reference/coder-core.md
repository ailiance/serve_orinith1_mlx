# `coder-core`

> Crate `lib` — dossier `coder-rs/core`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Root of the `coder-core` library.

## Fichiers (440)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/agent/agent_resolver.rs` | — | — |
| `src/agent/control.rs` | — | — |
| `src/agent/control_tests.rs` | _tests_ | — |
| `src/agent/mod.rs` | — | — |
| `src/agent/registry.rs` | — | — |
| `src/agent/registry_tests.rs` | _tests_ | — |
| `src/agent/role.rs` | Applies agent-role configuration layers on top of an existing session config. Roles are selected at spawn time and are loaded with the same config machinery as `config.toml`. This module resolves built-in and user-defined role files, inserts the role as a high-precedence layer, and preserves the caller's current provider and service tier unless the role layer sets them. It does not decide when to spawn a sub-agent or which role to use; the multi-agent tool handler owns that orchestration. | `const DEFAULT_ROLE_NAME` |
| `src/agent/role_tests.rs` | _tests_ | — |
| `src/agent/status.rs` | — | — |
| `src/agents_md.rs` | AGENTS.md discovery and user instruction assembly. Project-level documentation is primarily stored in files named `AGENTS.md`. Additional fallback filenames can be configured via `project_doc_fallback_filenames`. We include the concatenation of all files found along the path from the project root to the current working directory as follows: 1.  Determine the project root by walking upwards from the current working     directory until a configured `project_root_markers` entry is found.     When `project_root_markers` is unset, the default marker list is used     (`.git`). If no marker is found, only the current working directory is     considered. An empty marker list disables parent traversal. 2.  Collect every `AGENTS.md` found from the project root down to the     current working directory (inclusive) and concatenate their contents in     that order. 3.  We do **not** walk past the project root. | `const DEFAULT_AGENTS_MD_FILENAME`, `const LOCAL_AGENTS_MD_FILENAME`, `struct AgentsMdManager`, `fn new`, `fn instruction_sources` |
| `src/agents_md_tests.rs` | _tests_ | — |
| `src/apply_patch.rs` | — | — |
| `src/apply_patch_tests.rs` | _tests_ | — |
| `src/apps/mod.rs` | — | — |
| `src/apps/render.rs` | — | — |
| `src/attestation.rs` | — | `type GenerateAttestationFuture`, `struct AttestationContext`, `trait AttestationProvider` |
| `src/bin/config_schema.rs` | — | — |
| `src/client.rs` | Session- and turn-scoped helpers for talking to model provider APIs. `ModelClient` is intended to live for the lifetime of a Coder session and holds the stable configuration and state needed to talk to a provider (auth, provider selection, conversation id, and transport fallback state). Per-turn settings (model selection, reasoning controls, telemetry context, and turn metadata) are passed explicitly to streaming and unary methods so that the turn lifetime is visible at the call site. A [`ModelClientSession`] is created per turn and is used to stream one or more Responses API requests during that turn. It caches a Responses WebSocket connection (opened lazily) and stores per-turn state such as the `x-coder-turn-state` token used for sticky routing. WebSocket prewarm is a v2-only `response.create` with `generate=false`; it waits for completion so the next request can reuse the same connection and `previous_response_id`. Turn execution performs prewarm as a best-effort step before the first stream request so the subsequent request can reuse the same connection. ## Retry-Budget Tradeoff WebSocket prewarm is treated as the first websocket connection attempt for a turn. If it fails, normal stream retry/fallback logic handles recovery on the same turn. | `const OPENAI_BETA_HEADER`, `const X_AILIANCE_CODER_INSTALLATION_ID_HEADER`, `const X_AILIANCE_CODER_TURN_STATE_HEADER`, `const X_AILIANCE_CODER_TURN_METADATA_HEADER`, `const X_AILIANCE_CODER_PARENT_THREAD_ID_HEADER`, `const X_AILIANCE_CODER_WINDOW_ID_HEADER`, `const X_OPENAI_MEMGEN_REQUEST_HEADER`, `const X_OPENAI_SUBAGENT_HEADER`, `const X_RESPONSESAPI_INCLUDE_TIMING_METRICS_HEADER`, `struct ModelClient`, `struct ModelClientSession`, `fn new`, `fn new_session`, `fn summarize_memories`, `fn responses_websocket_enabled`, `fn preconnect_websocket`, `fn prewarm_websocket`, `fn stream` |
| `src/client_common.rs` | — | `use coder_api`, `struct Prompt`, `struct ResponseStream` |
| `src/client_common_tests.rs` | _tests_ | — |
| `src/client_tests.rs` | _tests_ | — |
| `src/coder_delegate.rs` | — | — |
| `src/coder_delegate_tests.rs` | _tests_ | — |
| `src/coder_thread.rs` | — | `struct ThreadConfigSnapshot`, `fn sandbox_policy`, `struct CoderThreadSettingsOverrides`, `struct CoderThread`, `fn submit`, `fn session_telemetry`, `fn shutdown_and_wait`, `fn wait_until_terminated`, `fn apply_goal_resume_runtime_effects`, `fn continue_active_goal_if_idle`, `fn prepare_external_goal_mutation`, `fn apply_external_goal_set`, `fn apply_external_goal_clear`, `fn ensure_rollout_materialized`, `fn flush_rollout`, `fn submit_with_trace`, `fn submit_user_input_with_client_user_message_id`, `fn set_thread_memory_mode`, `fn steer_input`, `fn inject_if_running`, `fn try_start_turn_if_idle`, `fn set_app_server_client_info`, `fn preview_thread_settings_overrides`, `fn submit_with_id`, `fn next_event` … (+20) |
| `src/command_canonicalization.rs` | — | — |
| `src/command_canonicalization_tests.rs` | _tests_ | — |
| `src/compact.rs` | — | `use coder_prompts`, `fn content_items_to_text` |
| `src/compact_remote.rs` | — | — |
| `src/compact_remote_v2.rs` | — | — |
| `src/compact_tests.rs` | _tests_ | — |
| `src/config/agent_roles.rs` | — | — |
| `src/config/config_loader_tests.rs` | _tests_ | — |
| `src/config/config_tests.rs` | _tests_ | — |
| `src/config/edit/document_helpers.rs` | — | — |
| `src/config/edit.rs` | — | `enum ConfigEdit`, `fn syntax_theme_edit`, `fn tui_pet_edit`, `fn session_picker_view_edit`, `fn status_line_items_edit`, `fn status_line_use_colors_edit`, `fn terminal_title_items_edit`, `fn keymap_bindings_edit`, `fn keymap_binding_edit`, `fn keymap_binding_clear_edit`, `fn model_availability_nux_count_edits`, `fn apply_blocking`, `fn apply`, `struct ConfigEditsBuilder`, `fn new`, `fn for_config`, `fn for_config_path`, `fn set_model`, `fn set_service_tier`, `fn set_personality`, `fn set_hide_full_access_warning`, `fn set_hide_world_writable_warning`, `fn set_hide_rate_limit_model_nudge`, `fn set_hide_model_migration_prompt`, `fn set_hide_external_config_migration_prompt_home` … (+13) |
| `src/config/edit_tests.rs` | _tests_ | — |
| `src/config/managed_features.rs` | — | `struct ManagedFeatures`, `fn get`, `fn can_set`, `fn set`, `fn set_enabled`, `fn enable`, `fn disable` |
| `src/config/mod.rs` | — | `mod edit`, `use coder_config`, `use coder_network_proxy`, `use coder_sandboxing`, `use managed_features`, `use network_proxy_spec`, `use resolved_permission_profile`, `struct GhostSnapshotConfig`, `const CONFIG_TOML_FILE`, `struct Permissions`, `fn from_approval_and_profile`, `fn set_permission_profile_from_session_snapshot`, `fn replace_permission_profile_from_session_snapshot`, `fn permission_profile`, `fn can_set_permission_profile`, `fn set_workspace_roots`, `fn workspace_roots`, `fn user_visible_workspace_roots`, `fn profile_workspace_roots`, `fn effective_permission_profile`, `fn active_permission_profile`, `fn file_system_sandbox_policy`, `fn network_sandbox_policy`, `fn legacy_sandbox_policy`, `fn can_set_legacy_sandbox_policy` … (+45) |
| `src/config/network_proxy_spec.rs` | — | `struct NetworkProxySpec`, `struct StartedNetworkProxy`, `fn proxy`, `fn proxy_host_and_port`, `fn socks_enabled`, `fn start_proxy` |
| `src/config/network_proxy_spec_tests.rs` | _tests_ | — |
| `src/config/otel.rs` | — | — |
| `src/config/permissions.rs` | — | — |
| `src/config/permissions_tests.rs` | _tests_ | — |
| `src/config/resolved_permission_profile.rs` | — | `struct PermissionProfileSnapshot`, `fn legacy`, `fn active`, `fn active_with_profile_workspace_roots`, `fn from_session_snapshot`, `fn permission_profile`, `fn active_permission_profile`, `fn profile_workspace_roots` |
| `src/config/schema.rs` | — | — |
| `src/config/schema_tests.rs` | _tests_ | — |
| `src/config_lock.rs` | — | — |
| `src/connectors.rs` | — | `use coder_app_server_protocol`, `struct AccessibleConnectorsStatus`, `fn list_accessible_connectors_from_mcp_tools`, `fn list_cached_accessible_connectors_from_mcp_tools`, `fn list_accessible_connectors_from_mcp_tools_with_options`, `fn list_accessible_connectors_from_mcp_tools_with_options_and_status`, `fn list_accessible_connectors_from_mcp_tools_with_environment_manager`, `fn with_app_enabled_state`, `fn with_app_plugin_sources` |
| `src/connectors_tests.rs` | _tests_ | — |
| `src/context/approved_command_prefix_saved.rs` | — | — |
| `src/context/apps_instructions.rs` | — | — |
| `src/context/available_plugins_instructions.rs` | — | — |
| `src/context/available_skills_instructions.rs` | — | — |
| `src/context/collaboration_mode_instructions.rs` | — | — |
| `src/context/contextual_user_message.rs` | — | — |
| `src/context/contextual_user_message_tests.rs` | _tests_ | — |
| `src/context/environment_context.rs` | — | — |
| `src/context/environment_context_tests.rs` | _tests_ | — |
| `src/context/guardian_followup_review_reminder.rs` | — | — |
| `src/context/hook_additional_context.rs` | — | — |
| `src/context/image_generation_instructions.rs` | — | — |
| `src/context/internal_model_context.rs` | Hidden user-context fragment for extension-owned model steering. | `struct InternalContextSource`, `fn new`, `fn from_static`, `fn as_str`, `struct InvalidInternalContextSource`, `struct InternalModelContextFragment` |
| `src/context/legacy_apply_patch_exec_command_warning.rs` | — | — |
| `src/context/legacy_model_mismatch_warning.rs` | — | — |
| `src/context/legacy_unified_exec_process_limit_warning.rs` | — | — |
| `src/context/mod.rs` | Context fragments injected into model input. | `use coder_context_fragments`, `use internal_model_context`, `use permissions_instructions` |
| `src/context/model_switch_instructions.rs` | — | — |
| `src/context/network_rule_saved.rs` | — | — |
| `src/context/permissions_instructions.rs` | — | `use coder_prompts` |
| `src/context/personality_spec_instructions.rs` | — | — |
| `src/context/plugin_instructions.rs` | — | — |
| `src/context/realtime_end_instructions.rs` | — | — |
| `src/context/realtime_start_instructions.rs` | — | — |
| `src/context/realtime_start_with_instructions.rs` | — | — |
| `src/context/subagent_notification.rs` | — | — |
| `src/context/turn_aborted.rs` | — | — |
| `src/context/user_instructions.rs` | — | — |
| `src/context/user_shell_command.rs` | — | — |
| `src/context_manager/history.rs` | — | — |
| `src/context_manager/history_tests.rs` | _tests_ | — |
| `src/context_manager/mod.rs` | — | — |
| `src/context_manager/normalize.rs` | — | — |
| `src/context_manager/updates.rs` | — | — |
| `src/environment_selection.rs` | — | — |
| `src/event_mapping.rs` | — | `fn parse_turn_item` |
| `src/event_mapping_tests.rs` | _tests_ | — |
| `src/exec.rs` | — | `const DEFAULT_EXEC_COMMAND_TIMEOUT_MS`, `const IO_DRAIN_TIMEOUT_MS`, `struct ExecParams`, `enum ExecCapturePolicy`, `enum ExecExpiration`, `enum ExecExpirationOutcome`, `fn wait_with_outcome`, `struct StdoutStream`, `fn process_exec_tool_call`, `fn build_exec_request` |
| `src/exec_env.rs` | — | `use coder_protocol`, `fn create_env` |
| `src/exec_env_tests.rs` | _tests_ | — |
| `src/exec_policy.rs` | — | `enum ExecPolicyError`, `enum ExecPolicyUpdateError`, `fn check_execpolicy_for_warnings`, `fn format_exec_policy_error_with_source`, `fn load_exec_policy` |
| `src/exec_policy_tests.rs` | _tests_ | — |
| `src/exec_policy_windows_tests.rs` | _tests_ | — |
| `src/exec_tests.rs` | _tests_ | — |
| `src/function_tool.rs` | — | `use coder_tools` |
| `src/git_info_tests.rs` | _tests_ | — |
| `src/goals.rs` | Core support for persisted thread goals. This module bridges core sessions and the state-db goal table. It validates goal mutations, converts between state and protocol shapes, emits goal-update events, and owns helper hooks used by goal lifecycle behavior. | `enum ExternalGoalPreviousStatus`, `struct ExternalGoalPreviousGoal`, `struct ExternalGoalSet` |
| `src/guardian/approval_request.rs` | — | — |
| `src/guardian/metrics.rs` | — | — |
| `src/guardian/mod.rs` | Guardian review decides whether an `on-request` approval should be granted automatically instead of shown to the user. High-level approach: 1. Reconstruct a compact transcript that preserves user intent plus the most    relevant recent assistant and tool context. 2. Ask a dedicated guardian review session to assess the exact planned    action and return strict JSON.    The guardian clones the parent config, so it inherits any managed    network proxy / allowlist that the parent turn already had. 3. Fail closed on timeout, execution failure, or malformed output. 4. Apply the guardian's explicit allow/deny outcome. | — |
| `src/guardian/prompt.rs` | — | — |
| `src/guardian/review.rs` | — | — |
| `src/guardian/review_session.rs` | — | — |
| `src/guardian/tests.rs` | — | — |
| `src/hook_runtime.rs` | — | — |
| `src/installation_id.rs` | — | `fn resolve_installation_id` |
| `src/landlock.rs` | — | `fn spawn_command_under_linux_sandbox` |
| `src/lib.rs` | Root of the `coder-core` library. | `use session`, `use coder_thread`, `mod config`, `mod connectors`, `mod context`, `mod exec`, `mod exec_env`, `use goals`, `use landlock`, `use mcp`, `use network_proxy_loader`, `use coder_mcp`, `use mention_syntax`, `use utils`, `mod personality_migration`, `use prompt_debug`, `mod sandboxing`, `mod skills`, `mod test_support`, `mod windows_sandbox`, `use client`, `use coder_protocol`, `mod review_format`, `use coder_prompts`, `use thread_manager` … (+20) |
| `src/mcp.rs` | — | `struct McpManager`, `fn new`, `fn configured_servers`, `fn effective_servers`, `fn tool_plugin_provenance` |
| `src/mcp_openai_file.rs` | Bridges Apps SDK-style `openai/fileParams` metadata into Coder's MCP flow. Strategy: - Inspect `_meta["openai/fileParams"]` to discover which tool arguments are   file inputs. - At tool execution time, upload those local files to OpenAI file storage   and rewrite only the declared arguments into the provided-file payload   shape expected by the downstream Apps tool. Model-visible schema masking is owned by `coder-mcp` alongside MCP tool inventory, so this module only handles the execution-time argument rewrite. | — |
| `src/mcp_skill_dependencies.rs` | — | — |
| `src/mcp_tool_approval_templates.rs` | — | — |
| `src/mcp_tool_call.rs` | — | — |
| `src/mcp_tool_call_tests.rs` | _tests_ | — |
| `src/mcp_tool_exposure.rs` | — | — |
| `src/mcp_tool_exposure_test.rs` | — | — |
| `src/memory_usage.rs` | — | — |
| `src/mention_syntax.rs` | — | `use coder_utils_plugins` |
| `src/network_policy_decision.rs` | — | — |
| `src/network_policy_decision_tests.rs` | _tests_ | — |
| `src/network_proxy_loader.rs` | — | `fn build_network_proxy_state`, `fn build_network_proxy_state_and_reloader`, `struct MtimeConfigReloader` |
| `src/network_proxy_loader_tests.rs` | _tests_ | — |
| `src/original_image_detail.rs` | — | — |
| `src/otel_init.rs` | — | `fn build_provider`, `fn coder_export_filter`, `fn record_process_start`, `fn install_sqlite_telemetry` |
| `src/personality_migration.rs` | — | `const PERSONALITY_MIGRATION_FILENAME`, `enum PersonalityMigrationStatus`, `fn maybe_migrate_personality` |
| `src/personality_migration_tests.rs` | _tests_ | — |
| `src/plugins/discoverable.rs` | — | — |
| `src/plugins/discoverable_tests.rs` | _tests_ | — |
| `src/plugins/injection.rs` | — | — |
| `src/plugins/mentions.rs` | — | — |
| `src/plugins/mentions_tests.rs` | _tests_ | — |
| `src/plugins/mod.rs` | — | — |
| `src/plugins/render.rs` | — | — |
| `src/plugins/render_tests.rs` | _tests_ | — |
| `src/plugins/test_support.rs` | — | — |
| `src/prompt_debug.rs` | — | `fn build_prompt_input` |
| `src/realtime_context.rs` | — | — |
| `src/realtime_context_tests.rs` | _tests_ | — |
| `src/realtime_conversation.rs` | — | — |
| `src/realtime_conversation_tests.rs` | _tests_ | — |
| `src/realtime_prompt.rs` | — | — |
| `src/responses_retry.rs` | Shared retry and transport fallback decisions for Responses requests. | — |
| `src/review_format.rs` | — | `fn format_review_findings_block`, `fn render_review_output_text` |
| `src/rollout.rs` | — | `use coder_rollout` |
| `src/safety.rs` | — | `enum SafetyCheck`, `fn assess_patch_safety` |
| `src/safety_tests.rs` | _tests_ | — |
| `src/sandbox_tags.rs` | — | — |
| `src/sandbox_tags_tests.rs` | _tests_ | — |
| `src/sandboxing/mod.rs` | — | `use coder_protocol`, `struct ExecRequest`, `fn new`, `fn execute_env`, `fn execute_exec_request_with_after_spawn` |
| `src/session/config_lock.rs` | — | — |
| `src/session/handlers.rs` | — | `fn interrupt`, `fn clean_background_terminals`, `fn realtime_conversation_list_voices`, `fn user_input_or_turn`, `fn update_thread_settings`, `fn inter_agent_communication`, `fn run_user_shell_command`, `fn resolve_elicitation`, `fn exec_approval`, `fn patch_approval`, `fn request_user_input_response`, `fn request_permissions_response`, `fn dynamic_tool_response`, `fn refresh_mcp_servers`, `fn reload_user_config`, `fn compact`, `fn thread_rollback`, `fn set_thread_memory_mode`, `fn shutdown`, `fn review` |
| `src/session/inject.rs` | — | `fn inject_if_running` |
| `src/session/input_queue.rs` | — | — |
| `src/session/mcp.rs` | — | `fn request_mcp_server_elicitation`, `fn resolve_elicitation`, `fn list_resources`, `fn list_resource_templates`, `fn read_resource`, `fn call_tool` |
| `src/session/mcp_tests.rs` | _tests_ | — |
| `src/session/mod.rs` | — | `enum SteerInputError`, `struct Coder`, `struct CoderSpawnOk`, `fn submit`, `fn submit_with_trace`, `fn submit_user_input_with_client_user_message_id`, `fn submit_with_id`, `fn set_thread_memory_mode`, `fn shutdown_and_wait`, `fn next_event`, `fn steer_input`, `fn request_command_approval`, `fn request_patch_approval`, `fn request_user_input`, `fn notify_user_input_response`, `fn notify_request_permissions_response`, `fn notify_dynamic_tool_response`, `fn notify_approval`, `fn enabled`, `fn interrupt_task` |
| `src/session/multi_agents.rs` | — | — |
| `src/session/review.rs` | — | — |
| `src/session/rollout_reconstruction.rs` | — | — |
| `src/session/rollout_reconstruction_tests.rs` | _tests_ | — |
| `src/session/session.rs` | — | — |
| `src/session/tests/guardian_tests.rs` | _tests_ | — |
| `src/session/tests.rs` | — | — |
| `src/session/turn.rs` | — | — |
| `src/session/turn_context.rs` | — | `struct TurnContext` |
| `src/session/turn_tests.rs` | _tests_ | — |
| `src/session_prefix.rs` | — | — |
| `src/session_rollout_init_error.rs` | — | — |
| `src/session_startup_prewarm.rs` | — | — |
| `src/shell.rs` | — | `enum ShellType`, `struct Shell`, `fn name`, `fn derive_exec_args`, `fn shell_snapshot`, `fn get_shell_by_model_provided_path`, `fn get_shell`, `fn default_user_shell` |
| `src/shell_detect.rs` | — | — |
| `src/shell_snapshot.rs` | — | `struct ShellSnapshot`, `fn start_snapshotting`, `fn refresh_snapshot`, `fn cleanup_stale_snapshots` |
| `src/shell_snapshot_tests.rs` | _tests_ | — |
| `src/shell_tests.rs` | _tests_ | — |
| `src/skills.rs` | — | `use coder_core_skills` |
| `src/spawn.rs` | — | `const AILIANCE_CODER_SANDBOX_NETWORK_DISABLED_ENV_VAR`, `const AILIANCE_CODER_SANDBOX_ENV_VAR`, `enum StdioPolicy` |
| `src/state/additional_context.rs` | — | — |
| `src/state/auto_compact_window.rs` | — | — |
| `src/state/mod.rs` | — | — |
| `src/state/service.rs` | — | — |
| `src/state/session.rs` | Session-wide mutable state. | — |
| `src/state/session_tests.rs` | _tests_ | — |
| `src/state/turn.rs` | Turn-scoped state and active turn metadata scaffolding. | — |
| `src/state_db_bridge.rs` | — | `use coder_rollout`, `fn init_state_db` |
| `src/stream_events_utils.rs` | — | — |
| `src/stream_events_utils_tests.rs` | _tests_ | — |
| `src/tasks/compact.rs` | — | — |
| `src/tasks/lifecycle.rs` | — | — |
| `src/tasks/mod.rs` | — | `fn spawn_task`, `fn abort_all_tasks`, `fn on_task_finished` |
| `src/tasks/mod_tests.rs` | _tests_ | — |
| `src/tasks/regular.rs` | — | — |
| `src/tasks/review.rs` | — | — |
| `src/tasks/user_shell.rs` | — | — |
| `src/test_support.rs` | Test-only helpers exposed for cross-crate integration tests. Production code should not depend on this module. We prefer this to using a crate feature to avoid building multiple permutations of the crate. | `fn set_thread_manager_test_mode`, `fn set_deterministic_process_ids`, `fn auth_manager_from_auth`, `fn auth_manager_from_auth_with_home`, `fn thread_manager_with_models_provider`, `fn thread_manager_with_models_provider_and_home`, `fn thread_manager_with_models_provider_home_and_state`, `fn start_thread_with_user_shell_override`, `fn resume_thread_from_rollout_with_user_shell_override`, `fn models_manager_with_provider`, `fn get_model_offline`, `fn construct_model_info_offline`, `fn all_model_presets`, `fn builtin_collaboration_mode_presets` |
| `src/thread_manager.rs` | — | `struct NewThread`, `enum ForkSnapshot`, `struct ThreadShutdownReport`, `struct ThreadManager`, `struct StartThreadOptions`, `fn build_models_manager`, `fn thread_store_from_config`, `fn new`, `fn session_source`, `fn auth_manager`, `fn skills_manager`, `fn plugins_manager`, `fn mcp_manager`, `fn environment_manager`, `fn default_environment_selections`, `fn validate_environment_selections`, `fn get_models_manager`, `fn list_models`, `fn list_collaboration_modes`, `fn list_thread_ids`, `fn subscribe_thread_created`, `fn get_thread`, `fn update_thread_metadata`, `fn list_agent_subtree_thread_ids`, `fn start_thread` … (+9) |
| `src/thread_manager_tests.rs` | _tests_ | — |
| `src/thread_rollout_truncation.rs` | Helpers for truncating rollouts based on "user turn" boundaries. In core, "user turns" are detected by scanning `ResponseItem::Message` items and interpreting them via `event_mapping::parse_turn_item(...)`. | — |
| `src/thread_rollout_truncation_tests.rs` | _tests_ | — |
| `src/tools/code_mode/delegate.rs` | — | — |
| `src/tools/code_mode/execute_handler.rs` | — | `struct CodeModeExecuteHandler` |
| `src/tools/code_mode/execute_spec.rs` | — | — |
| `src/tools/code_mode/mod.rs` | — | — |
| `src/tools/code_mode/response_adapter.rs` | — | — |
| `src/tools/code_mode/wait_handler.rs` | — | `struct CodeModeWaitHandler` |
| `src/tools/code_mode/wait_spec.rs` | — | — |
| `src/tools/context.rs` | — | `use coder_tools`, `type SharedTurnDiffTracker`, `enum ToolCallSource`, `struct ToolInvocation`, `struct McpToolOutput`, `struct ToolSearchOutput`, `struct FunctionToolOutput`, `fn from_text`, `fn from_content`, `fn into_text`, `struct ApplyPatchToolOutput`, `struct AbortedToolOutput`, `struct ExecCommandToolOutput` |
| `src/tools/context_tests.rs` | _tests_ | — |
| `src/tools/events.rs` | — | `fn new`, `fn shell`, `fn apply_patch`, `fn unified_exec`, `fn emit`, `fn begin`, `fn finish` |
| `src/tools/handlers/agent_jobs/report_agent_job_result.rs` | — | `struct ReportAgentJobResultHandler`, `fn handle` |
| `src/tools/handlers/agent_jobs/spawn_agents_on_csv.rs` | — | `struct SpawnAgentsOnCsvHandler`, `fn handle` |
| `src/tools/handlers/agent_jobs.rs` | — | `use report_agent_job_result`, `use spawn_agents_on_csv` |
| `src/tools/handlers/agent_jobs_spec.rs` | — | `fn create_spawn_agents_on_csv_tool`, `fn create_report_agent_job_result_tool` |
| `src/tools/handlers/agent_jobs_spec_tests.rs` | _tests_ | — |
| `src/tools/handlers/agent_jobs_tests.rs` | _tests_ | — |
| `src/tools/handlers/apply_patch.rs` | — | `struct ApplyPatchHandler` |
| `src/tools/handlers/apply_patch_spec.rs` | — | `fn create_apply_patch_freeform_tool` |
| `src/tools/handlers/apply_patch_spec_tests.rs` | _tests_ | — |
| `src/tools/handlers/apply_patch_tests.rs` | _tests_ | — |
| `src/tools/handlers/dynamic.rs` | — | `struct DynamicToolHandler`, `fn new` |
| `src/tools/handlers/dynamic_tests.rs` | _tests_ | — |
| `src/tools/handlers/extension_tools.rs` | — | — |
| `src/tools/handlers/goal/create_goal.rs` | — | `struct CreateGoalHandler` |
| `src/tools/handlers/goal/get_goal.rs` | — | `struct GetGoalHandler` |
| `src/tools/handlers/goal/update_goal.rs` | — | `struct UpdateGoalHandler` |
| `src/tools/handlers/goal.rs` | Built-in model tool handlers for persisted thread goals. The public tool contract intentionally splits goal creation from stopped status updates: `create_goal` starts an active objective, while `update_goal` can only mark the existing goal complete or blocked. | `use create_goal`, `use get_goal`, `use update_goal` |
| `src/tools/handlers/goal_spec.rs` | Responses API tool definitions for persisted thread goals. These specs expose goal read/update primitives to the model while keeping usage accounting system-managed. | `const GET_GOAL_TOOL_NAME`, `const CREATE_GOAL_TOOL_NAME`, `const UPDATE_GOAL_TOOL_NAME`, `fn create_get_goal_tool`, `fn create_create_goal_tool`, `fn create_update_goal_tool` |
| `src/tools/handlers/list_available_plugins_to_install.rs` | — | `struct ListAvailablePluginsToInstallHandler` |
| `src/tools/handlers/list_available_plugins_to_install_spec.rs` | — | — |
| `src/tools/handlers/mcp.rs` | — | `struct McpHandler`, `fn new` |
| `src/tools/handlers/mcp_resource/list_mcp_resource_templates.rs` | — | `struct ListMcpResourceTemplatesHandler` |
| `src/tools/handlers/mcp_resource/list_mcp_resources.rs` | — | `struct ListMcpResourcesHandler` |
| `src/tools/handlers/mcp_resource/read_mcp_resource.rs` | — | `struct ReadMcpResourceHandler` |
| `src/tools/handlers/mcp_resource.rs` | — | `use list_mcp_resource_templates`, `use list_mcp_resources`, `use read_mcp_resource` |
| `src/tools/handlers/mcp_resource_spec.rs` | — | `fn create_list_mcp_resources_tool`, `fn create_list_mcp_resource_templates_tool`, `fn create_read_mcp_resource_tool` |
| `src/tools/handlers/mcp_resource_spec_tests.rs` | _tests_ | — |
| `src/tools/handlers/mcp_resource_tests.rs` | _tests_ | — |
| `src/tools/handlers/mcp_search_tests.rs` | _tests_ | — |
| `src/tools/handlers/mod.rs` | — | `use apply_patch`, `use dynamic`, `use goal`, `use list_available_plugins_to_install`, `use mcp`, `use mcp_resource`, `use plan`, `use request_permissions`, `use request_plugin_install`, `use request_user_input`, `use shell`, `use test_sync`, `use tool_search`, `use unified_exec`, `use view_image` |
| `src/tools/handlers/multi_agents/close_agent.rs` | — | — |
| `src/tools/handlers/multi_agents/resume_agent.rs` | — | — |
| `src/tools/handlers/multi_agents/send_input.rs` | — | — |
| `src/tools/handlers/multi_agents/spawn.rs` | — | — |
| `src/tools/handlers/multi_agents/wait.rs` | — | — |
| `src/tools/handlers/multi_agents.rs` | Implements the collaboration tool surface for spawning and managing sub-agents. This handler translates model tool calls into `AgentControl` operations and keeps spawned agents aligned with the live turn that created them. Sub-agents start from the turn's effective config, inherit runtime-only state such as provider, approval policy, sandbox, and cwd, and then optionally layer role-specific config on top. | — |
| `src/tools/handlers/multi_agents_common.rs` | — | — |
| `src/tools/handlers/multi_agents_spec.rs` | — | `const MULTI_AGENT_V1_NAMESPACE`, `struct SpawnAgentToolOptions`, `struct WaitAgentTimeoutOptions`, `fn create_spawn_agent_tool_v1`, `fn create_spawn_agent_tool_v2`, `fn create_send_input_tool_v1`, `fn create_send_message_tool`, `fn create_followup_task_tool`, `fn create_resume_agent_tool`, `fn create_wait_agent_tool_v1`, `fn create_wait_agent_tool_v2`, `fn create_list_agents_tool`, `fn create_close_agent_tool_v1`, `fn create_close_agent_tool_v2` |
| `src/tools/handlers/multi_agents_spec_tests.rs` | _tests_ | — |
| `src/tools/handlers/multi_agents_tests.rs` | _tests_ | — |
| `src/tools/handlers/multi_agents_v2/close_agent.rs` | — | — |
| `src/tools/handlers/multi_agents_v2/followup_task.rs` | — | — |
| `src/tools/handlers/multi_agents_v2/list_agents.rs` | — | — |
| `src/tools/handlers/multi_agents_v2/message_tool.rs` | Shared argument parsing and dispatch for the v2 text-only agent messaging tools. `send_message` and `followup_task` share the same submission path and differ only in whether the resulting `InterAgentCommunication` should wake the target immediately. | — |
| `src/tools/handlers/multi_agents_v2/send_message.rs` | — | — |
| `src/tools/handlers/multi_agents_v2/spawn.rs` | — | — |
| `src/tools/handlers/multi_agents_v2/wait.rs` | — | — |
| `src/tools/handlers/multi_agents_v2.rs` | Implements the MultiAgentV2 collaboration tool surface. | — |
| `src/tools/handlers/plan.rs` | — | `struct PlanHandler`, `struct PlanToolOutput` |
| `src/tools/handlers/plan_spec.rs` | — | `fn create_update_plan_tool` |
| `src/tools/handlers/request_permissions.rs` | — | `struct RequestPermissionsHandler` |
| `src/tools/handlers/request_plugin_install.rs` | — | `struct RequestPluginInstallHandler` |
| `src/tools/handlers/request_plugin_install_spec.rs` | — | — |
| `src/tools/handlers/request_plugin_install_tests.rs` | _tests_ | — |
| `src/tools/handlers/request_user_input.rs` | — | `struct RequestUserInputHandler` |
| `src/tools/handlers/request_user_input_spec.rs` | — | `const REQUEST_USER_INPUT_TOOL_NAME`, `fn create_request_user_input_tool`, `fn request_user_input_unavailable_message`, `fn normalize_request_user_input_args`, `fn request_user_input_tool_description` |
| `src/tools/handlers/request_user_input_spec_tests.rs` | _tests_ | — |
| `src/tools/handlers/request_user_input_tests.rs` | _tests_ | — |
| `src/tools/handlers/shell/shell_command.rs` | — | `struct ShellCommandHandler` |
| `src/tools/handlers/shell.rs` | — | `use shell_command` |
| `src/tools/handlers/shell_spec.rs` | — | `struct CommandToolOptions`, `fn create_exec_command_tool`, `fn create_write_stdin_tool`, `fn create_shell_command_tool`, `fn create_request_permissions_tool`, `fn request_permissions_tool_description` |
| `src/tools/handlers/shell_spec_tests.rs` | _tests_ | — |
| `src/tools/handlers/shell_tests.rs` | _tests_ | — |
| `src/tools/handlers/test_sync.rs` | — | `struct TestSyncHandler` |
| `src/tools/handlers/test_sync_spec.rs` | — | `fn create_test_sync_tool` |
| `src/tools/handlers/test_sync_spec_tests.rs` | _tests_ | — |
| `src/tools/handlers/tool_search.rs` | — | `struct ToolSearchHandler` |
| `src/tools/handlers/tool_search_spec.rs` | — | — |
| `src/tools/handlers/unified_exec/exec_command.rs` | — | `struct ExecCommandHandler` |
| `src/tools/handlers/unified_exec/write_stdin.rs` | — | `struct WriteStdinHandler` |
| `src/tools/handlers/unified_exec.rs` | — | `use exec_command`, `use write_stdin` |
| `src/tools/handlers/unified_exec_tests.rs` | _tests_ | — |
| `src/tools/handlers/view_image.rs` | — | `struct ViewImageHandler`, `struct ViewImageOutput` |
| `src/tools/handlers/view_image_spec.rs` | — | `struct ViewImageToolOptions`, `fn create_view_image_tool` |
| `src/tools/hook_names.rs` | Hook-facing tool names and matcher compatibility aliases. Hook stdin exposes one canonical `tool_name`, but matcher selection may also need to recognize names from adjacent tool ecosystems. Keeping those two concepts together prevents handlers from accidentally serializing a compatibility alias, such as `Write`, as the stable hook payload name. | — |
| `src/tools/hosted_spec.rs` | — | `struct WebSearchToolOptions`, `fn create_image_generation_tool`, `fn create_web_search_tool` |
| `src/tools/hosted_spec_tests.rs` | _tests_ | — |
| `src/tools/lifecycle.rs` | — | — |
| `src/tools/mod.rs` | — | `use router`, `fn format_exec_output_for_model`, `fn format_exec_output_str` |
| `src/tools/network_approval.rs` | — | — |
| `src/tools/network_approval_tests.rs` | _tests_ | — |
| `src/tools/orchestrator.rs` | — | `fn new`, `fn run` |
| `src/tools/parallel.rs` | — | — |
| `src/tools/registry.rs` | — | `use coder_tools`, `struct ToolRegistry` |
| `src/tools/registry_tests.rs` | _tests_ | — |
| `src/tools/router.rs` | — | `use crate`, `struct ToolCall`, `struct ToolRouter`, `fn from_turn_context`, `fn model_visible_specs`, `fn tool_supports_parallel`, `fn tool_waits_for_runtime_cancellation`, `fn build_tool_call`, `fn dispatch_tool_call_with_code_mode_result` |
| `src/tools/router_tests.rs` | _tests_ | — |
| `src/tools/runtimes/apply_patch.rs` | Apply Patch runtime: executes verified patches under the orchestrator. Assumes `apply_patch` verification/approval happened upstream. Reuses the selected turn environment filesystem for both local and remote turns, with sandboxing enforced by the explicit filesystem sandbox context. | `struct ApplyPatchRequest`, `struct ApplyPatchRuntime`, `struct ApplyPatchRuntimeOutput`, `fn new`, `fn committed_delta` |
| `src/tools/runtimes/apply_patch_tests.rs` | _tests_ | — |
| `src/tools/runtimes/mod.rs` | — | — |
| `src/tools/runtimes/mod_tests.rs` | _tests_ | — |
| `src/tools/runtimes/shell/unix_escalation.rs` | — | — |
| `src/tools/runtimes/shell/unix_escalation_tests.rs` | _tests_ | — |
| `src/tools/runtimes/shell/zsh_fork_backend.rs` | — | — |
| `src/tools/runtimes/shell.rs` | — | `struct ShellRequest`, `struct ShellRuntime` |
| `src/tools/runtimes/unified_exec.rs` | — | `struct UnifiedExecRequest`, `struct UnifiedExecApprovalKey`, `struct UnifiedExecRuntime`, `fn new` |
| `src/tools/sandboxing.rs` | Shared approvals and sandboxing traits used by tool runtimes. Consolidates the approval flow primitives (`ApprovalDecision`, `ApprovalStore`, `ApprovalCtx`, `Approvable`) together with the sandbox orchestration traits and helpers (`Sandboxable`, `ToolRuntime`, `SandboxAttempt`, etc.). | `fn get`, `fn put`, `fn proposed_execpolicy_amendment`, `fn env_for` |
| `src/tools/sandboxing_tests.rs` | _tests_ | — |
| `src/tools/spec_plan.rs` | — | — |
| `src/tools/spec_plan_tests.rs` | _tests_ | — |
| `src/tools/tool_dispatch_trace.rs` | Adapter between core tool dispatch objects and rollout-trace events. `coder-rollout-trace` owns the event schema and writer behavior. This module keeps the core-specific mapping from registry invocations/results out of the registry control flow. | — |
| `src/tools/tool_dispatch_trace_tests.rs` | _tests_ | — |
| `src/turn_diff_tracker.rs` | — | `struct TurnDiffTracker`, `fn new`, `fn with_display_root`, `fn track_delta`, `fn invalidate`, `fn get_unified_diff` |
| `src/turn_diff_tracker_tests.rs` | _tests_ | — |
| `src/turn_metadata.rs` | — | `fn build_turn_metadata_header` |
| `src/turn_metadata_tests.rs` | _tests_ | — |
| `src/turn_timing.rs` | — | — |
| `src/turn_timing_tests.rs` | _tests_ | — |
| `src/unified_exec/async_watcher.rs` | — | — |
| `src/unified_exec/async_watcher_tests.rs` | _tests_ | — |
| `src/unified_exec/errors.rs` | — | — |
| `src/unified_exec/head_tail_buffer.rs` | — | — |
| `src/unified_exec/head_tail_buffer_tests.rs` | _tests_ | — |
| `src/unified_exec/mod.rs` | Unified Exec: interactive process execution orchestrated with approvals + sandboxing. Responsibilities - Manages interactive processes (create, reuse, buffer output with caps). - Uses the shared ToolOrchestrator to handle approval, sandbox selection, and   retry semantics in a single, descriptive flow. - Spawns the PTY from a sandbox-transformed `ExecRequest`; on sandbox denial,   retries without sandbox when policy allows (no re‑prompt thanks to caching). - Uses the shared `is_likely_sandbox_denied` heuristic to keep denial messages   consistent with other exec paths. Flow at a glance (open process) 1) Build a small request `{ command, cwd }`. 2) Orchestrator: approval (bypass/cache/prompt) → select sandbox → run. 3) Runtime: transform `SandboxTransformRequest` -> `ExecRequest` -> spawn PTY. 4) If denial, orchestrator retries with `SandboxType::None`. 5) Process handle is returned with streaming output + metadata. This keeps policy logic and user interaction centralized while the PTY/process concerns remain isolated here. The implementation is split between: - `process.rs`: PTY process lifecycle + output buffering. - `process_state.rs`: shared exit/failure state for local and remote processes. - `process_manager.rs`: orchestration (approvals, sandboxing, reuse) and request handling. | `fn new` |
| `src/unified_exec/mod_tests.rs` | _tests_ | — |
| `src/unified_exec/process.rs` | — | — |
| `src/unified_exec/process_manager.rs` | — | — |
| `src/unified_exec/process_manager_tests.rs` | _tests_ | — |
| `src/unified_exec/process_state.rs` | — | — |
| `src/unified_exec/process_tests.rs` | _tests_ | — |
| `src/user_shell_command.rs` | — | `fn format_user_shell_command_record`, `fn user_shell_command_record_item` |
| `src/user_shell_command_tests.rs` | _tests_ | — |
| `src/util.rs` | — | `fn backoff`, `fn resolve_path`, `fn normalize_thread_name` |
| `src/util_tests.rs` | _tests_ | — |
| `src/utils/mod.rs` | — | `mod path_utils` |
| `src/utils/path_utils.rs` | — | `use coder_utils_path` |
| `src/web_search.rs` | — | `fn web_search_action_detail`, `fn web_search_detail` |
| `src/windows_sandbox.rs` | — | `const ELEVATED_SANDBOX_NUX_ENABLED`, `trait WindowsSandboxLevelExt`, `fn windows_sandbox_level_from_config`, `fn windows_sandbox_level_from_features`, `fn resolve_windows_sandbox_mode`, `fn resolve_windows_sandbox_private_desktop`, `fn legacy_windows_sandbox_mode`, `fn legacy_windows_sandbox_mode_from_entries`, `fn sandbox_setup_is_complete`, `fn elevated_setup_failure_details`, `fn elevated_setup_failure_metric_name`, `fn run_elevated_setup`, `fn run_elevated_provisioning_setup`, `fn run_legacy_setup_preflight`, `fn run_setup_refresh_with_extra_read_roots`, `enum WindowsSandboxSetupMode`, `struct WindowsSandboxSetupRequest`, `fn run_windows_sandbox_setup` |
| `src/windows_sandbox_read_grants.rs` | — | `fn grant_read_root_non_elevated` |
| `src/windows_sandbox_read_grants_tests.rs` | _tests_ | — |
| `src/windows_sandbox_tests.rs` | _tests_ | — |
| `tests/all.rs` | _tests_ | — |
| `tests/common/apps_test_server.rs` | _tests_ | — |
| `tests/common/context_snapshot.rs` | _tests_ | — |
| `tests/common/hooks.rs` | _tests_ | — |
| `tests/common/lib.rs` | _tests_ | — |
| `tests/common/process.rs` | _tests_ | — |
| `tests/common/responses.rs` | _tests_ | — |
| `tests/common/streaming_sse.rs` | _tests_ | — |
| `tests/common/test_codex.rs` | _tests_ | — |
| `tests/common/test_codex_exec.rs` | _tests_ | — |
| `tests/common/tracing.rs` | _tests_ | — |
| `tests/common/zsh_fork.rs` | _tests_ | — |
| `tests/responses_headers.rs` | _tests_ | — |
| `tests/suite/abort_tasks.rs` | _tests_ | — |
| `tests/suite/additional_context.rs` | _tests_ | — |
| `tests/suite/agent_jobs.rs` | _tests_ | — |
| `tests/suite/agent_websocket.rs` | _tests_ | — |
| `tests/suite/agents_md.rs` | _tests_ | — |
| `tests/suite/apply_patch_cli.rs` | _tests_ | — |
| `tests/suite/approvals.rs` | _tests_ | — |
| `tests/suite/auto_review.rs` | _tests_ | — |
| `tests/suite/cli_stream.rs` | _tests_ | — |
| `tests/suite/client.rs` | _tests_ | — |
| `tests/suite/client_websockets.rs` | _tests_ | — |
| `tests/suite/code_mode.rs` | _tests_ | — |
| `tests/suite/coder_delegate.rs` | _tests_ | — |
| `tests/suite/collaboration_instructions.rs` | _tests_ | — |
| `tests/suite/compact.rs` | _tests_ | — |
| `tests/suite/compact_remote.rs` | _tests_ | — |
| `tests/suite/compact_remote_parity.rs` | _tests_ | — |
| `tests/suite/compact_resume_fork.rs` | _tests_ | — |
| `tests/suite/deprecation_notice.rs` | _tests_ | — |
| `tests/suite/exec.rs` | _tests_ | — |
| `tests/suite/exec_policy.rs` | _tests_ | — |
| `tests/suite/fork_thread.rs` | _tests_ | — |
| `tests/suite/guardian_review.rs` | _tests_ | — |
| `tests/suite/hierarchical_agents.rs` | _tests_ | — |
| `tests/suite/hooks.rs` | _tests_ | — |
| `tests/suite/hooks_mcp.rs` | _tests_ | — |
| `tests/suite/image_rollout.rs` | _tests_ | — |
| `tests/suite/items.rs` | _tests_ | — |
| `tests/suite/json_result.rs` | _tests_ | — |
| `tests/suite/live_cli.rs` | _tests_ | — |
| `tests/suite/mcp_turn_metadata.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
| `tests/suite/model_overrides.rs` | _tests_ | — |
| `tests/suite/model_runtime_selectors.rs` | _tests_ | — |
| `tests/suite/model_switching.rs` | _tests_ | — |
| `tests/suite/model_visible_layout.rs` | _tests_ | — |
| `tests/suite/models_cache_ttl.rs` | _tests_ | — |
| `tests/suite/models_etag_responses.rs` | _tests_ | — |
| `tests/suite/openai_file_mcp.rs` | _tests_ | — |
| `tests/suite/otel.rs` | _tests_ | — |
| `tests/suite/override_updates.rs` | _tests_ | — |
| `tests/suite/pending_input.rs` | _tests_ | — |
| `tests/suite/permissions_messages.rs` | _tests_ | — |
| `tests/suite/personality.rs` | _tests_ | — |
| `tests/suite/personality_migration.rs` | _tests_ | — |
| `tests/suite/plugins.rs` | _tests_ | — |
| `tests/suite/prompt_caching.rs` | _tests_ | — |
| `tests/suite/prompt_debug_tests.rs` | _tests_ | — |
| `tests/suite/quota_exceeded.rs` | _tests_ | — |
| `tests/suite/realtime_conversation.rs` | _tests_ | — |
| `tests/suite/remote_env.rs` | _tests_ | — |
| `tests/suite/remote_models.rs` | _tests_ | — |
| `tests/suite/request_compression.rs` | _tests_ | — |
| `tests/suite/request_permissions.rs` | _tests_ | — |
| `tests/suite/request_permissions_tool.rs` | _tests_ | — |
| `tests/suite/request_plugin_install.rs` | _tests_ | — |
| `tests/suite/request_user_input.rs` | _tests_ | — |
| `tests/suite/responses_api_proxy_headers.rs` | Verifies that parent and spawned subagent Responses API requests carry the expected window, parent-thread, and subagent identity headers. | — |
| `tests/suite/resume.rs` | _tests_ | — |
| `tests/suite/resume_warning.rs` | _tests_ | — |
| `tests/suite/review.rs` | _tests_ | — |
| `tests/suite/rmcp_client.rs` | _tests_ | — |
| `tests/suite/rollout_list_find.rs` | _tests_ | — |
| `tests/suite/safety_check_downgrade.rs` | _tests_ | — |
| `tests/suite/search_tool.rs` | _tests_ | — |
| `tests/suite/shell_command.rs` | _tests_ | — |
| `tests/suite/shell_serialization.rs` | _tests_ | — |
| `tests/suite/shell_snapshot.rs` | _tests_ | — |
| `tests/suite/skill_approval.rs` | _tests_ | — |
| `tests/suite/skills.rs` | _tests_ | — |
| `tests/suite/spawn_agent_description.rs` | _tests_ | — |
| `tests/suite/sqlite_state.rs` | _tests_ | — |
| `tests/suite/stream_error_allows_next_turn.rs` | _tests_ | — |
| `tests/suite/stream_no_completed.rs` | Verifies that the agent retries when the SSE stream terminates before delivering a `response.completed` event. | — |
| `tests/suite/subagent_notifications.rs` | _tests_ | — |
| `tests/suite/tool_harness.rs` | _tests_ | — |
| `tests/suite/tool_parallelism.rs` | _tests_ | — |
| `tests/suite/tools.rs` | _tests_ | — |
| `tests/suite/truncation.rs` | _tests_ | — |
| `tests/suite/turn_state.rs` | _tests_ | — |
| `tests/suite/unified_exec.rs` | _tests_ | — |
| `tests/suite/unstable_features_warning.rs` | _tests_ | — |
| `tests/suite/user_notification.rs` | _tests_ | — |
| `tests/suite/user_shell_cmd.rs` | _tests_ | — |
| `tests/suite/view_image.rs` | _tests_ | — |
| `tests/suite/web_search.rs` | _tests_ | — |
| `tests/suite/websocket_fallback.rs` | _tests_ | — |
| `tests/suite/window_headers.rs` | _tests_ | — |
| `tests/suite/windows_sandbox.rs` | _tests_ | — |
