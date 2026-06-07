# `coder-app-server`

> Crate `lib` — dossier `coder-rs/app-server`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (154)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/analytics_utils.rs` | — | — |
| `src/app_server_tracing.rs` | Tracing helpers shared by socket and in-process app-server entry points. The in-process path intentionally reuses the same span shape as JSON-RPC transports so request telemetry stays comparable across stdio, websocket, and embedded callers. [`typed_request_span`] is the in-process counterpart of [`request_span`] and stamps `rpc.transport` as `"in-process"` while deriving client identity from the typed [`ClientRequest`] rather than from a parsed JSON envelope. | — |
| `src/attestation.rs` | — | — |
| `src/bespoke_event_handling.rs` | — | — |
| `src/bin/notify_capture.rs` | — | — |
| `src/bin/test_notify_capture.rs` | — | — |
| `src/command_exec.rs` | — | — |
| `src/config/external_agent_config.rs` | — | — |
| `src/config/external_agent_config_tests.rs` | _tests_ | — |
| `src/config/mod.rs` | — | — |
| `src/config_manager.rs` | — | — |
| `src/config_manager_service.rs` | — | — |
| `src/config_manager_service_tests.rs` | _tests_ | — |
| `src/connection_rpc_gate.rs` | — | — |
| `src/dynamic_tools.rs` | — | — |
| `src/error_code.rs` | — | `const INVALID_PARAMS_ERROR_CODE`, `const INPUT_TOO_LARGE_ERROR_CODE` |
| `src/extensions.rs` | — | — |
| `src/filters.rs` | — | — |
| `src/fs_watch.rs` | — | — |
| `src/fuzzy_file_search.rs` | — | — |
| `src/in_process.rs` | In-process app-server runtime host for local embedders. This module runs the existing [`MessageProcessor`] and outbound routing logic on Tokio tasks, but replaces socket/stdio transports with bounded in-memory channels. The intent is to preserve app-server semantics while avoiding a process boundary for CLI surfaces that run in the same process. # Lifecycle 1. Construct runtime state with [`InProcessStartArgs`]. 2. Call [`start`], which performs the `initialize` / `initialized` handshake    internally and returns a ready-to-use [`InProcessClientHandle`]. 3. Send requests via [`InProcessClientHandle::request`], notifications via    [`InProcessClientHandle::notify`], and consume events via    [`InProcessClientHandle::next_event`]. 4. Terminate with [`InProcessClientHandle::shutdown`]. # Transport model The runtime is transport-local but not protocol-free. Incoming requests are typed [`ClientRequest`] values, yet responses still come back through the same JSON-RPC result envelope that `MessageProcessor` uses for stdio and websocket transports. This keeps in-process behavior aligned with app-server rather than creating a second execution contract. # Backpressure Command submission uses `try_send` and can return `WouldBlock`, while event fanout may drop notifications under saturation. Server requests are never silently abandoned: if they cannot be queued they are failed back into `MessageProcessor` with overload or internal errors so approval flows do not hang indefinitely. # Relationship to `coder-app-server-client` This module provides the low-level runtime handle ([`InProcessClientHandle`]). Higher-level callers (TUI, exec) should go through `coder-app-server-client`, which wraps this module behind a worker task with async request/response helpers, surface-specific startup policy, and bounded shutdown. | `use coder_rollout`, `use coder_state`, `const DEFAULT_IN_PROCESS_CHANNEL_CAPACITY`, `struct InProcessStartArgs`, `enum InProcessServerEvent`, `struct InProcessClientSender`, `fn request`, `fn notify`, `fn respond_to_server_request`, `fn fail_server_request`, `struct InProcessClientHandle`, `fn next_event`, `fn shutdown`, `fn sender`, `fn start` |
| `src/lib.rs` | — | `mod in_process`, `use crate`, `fn run_main`, `enum PluginStartupTasks`, `struct AppServerRuntimeOptions`, `fn run_main_with_transport_options` |
| `src/main.rs` | — | — |
| `src/mcp_refresh.rs` | — | — |
| `src/message_processor.rs` | — | — |
| `src/message_processor_tracing_tests.rs` | _tests_ | — |
| `src/models.rs` | — | `fn supported_models` |
| `src/outgoing_message.rs` | — | — |
| `src/request_processors/account_processor.rs` | — | — |
| `src/request_processors/apps_processor.rs` | — | — |
| `src/request_processors/catalog_processor.rs` | — | — |
| `src/request_processors/command_exec_processor.rs` | — | — |
| `src/request_processors/config_errors.rs` | — | — |
| `src/request_processors/config_processor.rs` | — | — |
| `src/request_processors/environment_processor.rs` | — | — |
| `src/request_processors/external_agent_config_processor.rs` | — | — |
| `src/request_processors/external_agent_config_processor_tests.rs` | _tests_ | — |
| `src/request_processors/feedback_doctor_report.rs` | Builds a redacted doctor report attachment for feedback uploads. Feedback upload should never depend on doctor succeeding. This module runs the configured Coder executable as a subprocess, accepts only valid JSON from `coder doctor --json`, derives a small set of Sentry tags, and otherwise skips the attachment with a warning. Keeping the report generation out of the app-server process avoids sharing doctor internals across crates while still attaching exactly the same JSON a user could copy from the CLI. | — |
| `src/request_processors/feedback_processor.rs` | — | — |
| `src/request_processors/fs_processor.rs` | — | — |
| `src/request_processors/git_processor.rs` | — | — |
| `src/request_processors/initialize_processor.rs` | — | — |
| `src/request_processors/marketplace_processor.rs` | — | — |
| `src/request_processors/mcp_processor.rs` | — | — |
| `src/request_processors/plugins.rs` | — | — |
| `src/request_processors/process_exec_processor.rs` | — | — |
| `src/request_processors/remote_control_processor/remote_control_processor_tests.rs` | _tests_ | — |
| `src/request_processors/remote_control_processor.rs` | — | — |
| `src/request_processors/request_errors.rs` | — | — |
| `src/request_processors/search.rs` | — | — |
| `src/request_processors/thread_goal_processor.rs` | — | — |
| `src/request_processors/thread_lifecycle.rs` | — | — |
| `src/request_processors/thread_processor.rs` | — | — |
| `src/request_processors/thread_processor_tests.rs` | _tests_ | — |
| `src/request_processors/thread_resume_redaction.rs` | — | — |
| `src/request_processors/thread_summary.rs` | — | — |
| `src/request_processors/thread_summary_tests.rs` | _tests_ | — |
| `src/request_processors/token_usage_replay.rs` | Replays persisted token usage snapshots when a client attaches to an existing thread. The message processor decides when replay is allowed and preserves JSON-RPC response ordering. This module owns notification construction and the attribution rules that map the latest persisted `TokenCount` back to a v2 turn id. Rollout histories can contain explicit turn ids or generated turn ids. When explicit ids do not match the rebuilt thread, replay falls back to the active turn position at the time the `TokenCount` was persisted so the notification still targets the corresponding rebuilt turn. | — |
| `src/request_processors/turn_processor.rs` | — | — |
| `src/request_processors/windows_sandbox_processor.rs` | — | — |
| `src/request_processors.rs` | — | — |
| `src/request_serialization.rs` | — | — |
| `src/server_request_error.rs` | — | — |
| `src/skills_watcher.rs` | — | — |
| `src/thread_state.rs` | — | — |
| `src/thread_status.rs` | — | — |
| `src/transport.rs` | — | `use coder_app_server_transport` |
| `src/transport_tests.rs` | _tests_ | — |
| `tests/all.rs` | _tests_ | — |
| `tests/common/analytics_server.rs` | _tests_ | — |
| `tests/common/auth_fixtures.rs` | _tests_ | — |
| `tests/common/config.rs` | _tests_ | — |
| `tests/common/lib.rs` | _tests_ | — |
| `tests/common/mock_model_server.rs` | _tests_ | — |
| `tests/common/models_cache.rs` | _tests_ | — |
| `tests/common/responses.rs` | _tests_ | — |
| `tests/common/rollout.rs` | _tests_ | — |
| `tests/common/test_app_server.rs` | _tests_ | — |
| `tests/suite/auth.rs` | _tests_ | — |
| `tests/suite/conversation_summary.rs` | _tests_ | — |
| `tests/suite/fuzzy_file_search.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
| `tests/suite/strict_config.rs` | _tests_ | — |
| `tests/suite/v2/account.rs` | _tests_ | — |
| `tests/suite/v2/analytics.rs` | _tests_ | — |
| `tests/suite/v2/app_list.rs` | _tests_ | — |
| `tests/suite/v2/attestation.rs` | _tests_ | — |
| `tests/suite/v2/client_metadata.rs` | _tests_ | — |
| `tests/suite/v2/collaboration_mode_list.rs` | Validates that the collaboration mode list endpoint returns the expected default presets. The test drives the app server through the MCP harness and asserts that the list response includes the plan and default modes, which keeps the API contract visible in one place. | — |
| `tests/suite/v2/command_exec.rs` | _tests_ | — |
| `tests/suite/v2/compaction.rs` | End-to-end compaction flow tests. Phases: 1) Arrange: mock responses/compact endpoints + config. 2) Act: start a thread and submit multiple turns to trigger auto-compaction. 3) Assert: verify item/started + item/completed notifications for context compaction. | — |
| `tests/suite/v2/config_rpc.rs` | _tests_ | — |
| `tests/suite/v2/connection_handling_websocket.rs` | _tests_ | — |
| `tests/suite/v2/connection_handling_websocket_unix.rs` | _tests_ | — |
| `tests/suite/v2/dynamic_tools.rs` | _tests_ | — |
| `tests/suite/v2/experimental_api.rs` | _tests_ | — |
| `tests/suite/v2/experimental_feature_list.rs` | _tests_ | — |
| `tests/suite/v2/external_agent_config.rs` | _tests_ | — |
| `tests/suite/v2/fs.rs` | _tests_ | — |
| `tests/suite/v2/hooks_list.rs` | _tests_ | — |
| `tests/suite/v2/imagegen_extension.rs` | _tests_ | — |
| `tests/suite/v2/initialize.rs` | _tests_ | — |
| `tests/suite/v2/marketplace_add.rs` | _tests_ | — |
| `tests/suite/v2/marketplace_remove.rs` | _tests_ | — |
| `tests/suite/v2/marketplace_upgrade.rs` | _tests_ | — |
| `tests/suite/v2/mcp_resource.rs` | _tests_ | — |
| `tests/suite/v2/mcp_server_elicitation.rs` | _tests_ | — |
| `tests/suite/v2/mcp_server_status.rs` | _tests_ | — |
| `tests/suite/v2/mcp_tool.rs` | _tests_ | — |
| `tests/suite/v2/memory_reset.rs` | _tests_ | — |
| `tests/suite/v2/mod.rs` | _tests_ | — |
| `tests/suite/v2/model_list.rs` | _tests_ | — |
| `tests/suite/v2/model_provider_capabilities_read.rs` | _tests_ | — |
| `tests/suite/v2/output_schema.rs` | _tests_ | — |
| `tests/suite/v2/permission_profile_list.rs` | _tests_ | — |
| `tests/suite/v2/plan_item.rs` | _tests_ | — |
| `tests/suite/v2/plugin_install.rs` | _tests_ | — |
| `tests/suite/v2/plugin_list.rs` | _tests_ | — |
| `tests/suite/v2/plugin_read.rs` | _tests_ | — |
| `tests/suite/v2/plugin_share.rs` | _tests_ | — |
| `tests/suite/v2/plugin_uninstall.rs` | _tests_ | — |
| `tests/suite/v2/process_exec.rs` | _tests_ | — |
| `tests/suite/v2/rate_limits.rs` | _tests_ | — |
| `tests/suite/v2/realtime_conversation.rs` | _tests_ | — |
| `tests/suite/v2/remote_control.rs` | _tests_ | — |
| `tests/suite/v2/remote_thread_store.rs` | Regression coverage for app-server thread operations backed by a non-local `ThreadStore`. The app-server startup path should honor `experimental_thread_store` by routing all thread persistence through the configured store. This suite uses the thread-store crate's test-only in-memory store to exercise the non-local config-driven selection path without touching local rollout or sqlite storage. The important failure mode is accidentally materializing local persistence while a non-local store is configured. After `thread/start` and a simple turn, the temporary `coder_home` must not contain rollout session files or sqlite state files. This does not observe read-only probes that leave no artifact; it is a stop-gap that prevents additional local persistence writes from slipping in unnoticed. | — |
| `tests/suite/v2/request_permissions.rs` | _tests_ | — |
| `tests/suite/v2/request_user_input.rs` | _tests_ | — |
| `tests/suite/v2/review.rs` | _tests_ | — |
| `tests/suite/v2/safety_check_downgrade.rs` | _tests_ | — |
| `tests/suite/v2/skills_list.rs` | _tests_ | — |
| `tests/suite/v2/thread_archive.rs` | _tests_ | — |
| `tests/suite/v2/thread_fork.rs` | _tests_ | — |
| `tests/suite/v2/thread_inject_items.rs` | _tests_ | — |
| `tests/suite/v2/thread_list.rs` | _tests_ | — |
| `tests/suite/v2/thread_loaded_list.rs` | _tests_ | — |
| `tests/suite/v2/thread_memory_mode_set.rs` | _tests_ | — |
| `tests/suite/v2/thread_metadata_update.rs` | _tests_ | — |
| `tests/suite/v2/thread_name_websocket.rs` | _tests_ | — |
| `tests/suite/v2/thread_read.rs` | _tests_ | — |
| `tests/suite/v2/thread_resume.rs` | _tests_ | — |
| `tests/suite/v2/thread_rollback.rs` | _tests_ | — |
| `tests/suite/v2/thread_settings_update.rs` | _tests_ | — |
| `tests/suite/v2/thread_shell_command.rs` | _tests_ | — |
| `tests/suite/v2/thread_start.rs` | _tests_ | — |
| `tests/suite/v2/thread_status.rs` | _tests_ | — |
| `tests/suite/v2/thread_unarchive.rs` | _tests_ | — |
| `tests/suite/v2/thread_unsubscribe.rs` | _tests_ | — |
| `tests/suite/v2/turn_interrupt.rs` | _tests_ | — |
| `tests/suite/v2/turn_start.rs` | _tests_ | — |
| `tests/suite/v2/turn_start_zsh_fork.rs` | _tests_ | — |
| `tests/suite/v2/turn_steer.rs` | _tests_ | — |
| `tests/suite/v2/web_search.rs` | _tests_ | — |
| `tests/suite/v2/windows_sandbox_setup.rs` | _tests_ | — |
