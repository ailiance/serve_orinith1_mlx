# `coder-hooks`

> Crate `lib` — dossier `coder-rs/hooks`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (26)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/bin/write_hooks_schema_fixtures.rs` | — | — |
| `src/config_rules.rs` | — | `fn hook_states_from_stack` |
| `src/declarations.rs` | — | `struct PluginHookDeclaration`, `fn plugin_hook_declarations` |
| `src/engine/command_runner.rs` | — | — |
| `src/engine/discovery.rs` | — | — |
| `src/engine/dispatcher.rs` | — | — |
| `src/engine/mod.rs` | — | `fn run_id`, `struct HookListEntry` |
| `src/engine/mod_tests.rs` | _tests_ | — |
| `src/engine/output_parser.rs` | — | — |
| `src/engine/schema_loader.rs` | — | — |
| `src/events/common.rs` | — | `struct SubagentHookContext` |
| `src/events/compact.rs` | — | `struct PreCompactRequest`, `struct PostCompactRequest`, `struct StatelessHookOutcome`, `struct PreCompactOutcome` |
| `src/events/mod.rs` | — | `mod compact`, `mod permission_request`, `mod post_tool_use`, `mod pre_tool_use`, `mod session_start`, `mod stop`, `mod user_prompt_submit` |
| `src/events/permission_request.rs` | Permission-request hook execution. This event runs in the approval path, before guardian or user approval UI is shown. Unlike `pre_tool_use`, handlers do not rewrite tool input or block by stopping execution outright; instead they can return a concrete allow/deny decision, or decline to decide and let the normal approval flow continue. The event also mirrors the rest of the hook system's lifecycle: 1. Preview matching handlers so the UI can render pending hook rows. 2. Execute every matching handler in precedence order. 3. Parse each handler into transcript-visible output plus an optional    decision. 4. Fold the decisions conservatively: any deny wins, otherwise the last    allow wins, otherwise there is no hook verdict. | `struct PermissionRequestRequest`, `enum PermissionRequestDecision`, `struct PermissionRequestOutcome` |
| `src/events/post_tool_use.rs` | — | `struct PostToolUseRequest`, `struct PostToolUseOutcome` |
| `src/events/pre_tool_use.rs` | — | `struct PreToolUseRequest`, `struct PreToolUseOutcome` |
| `src/events/session_start.rs` | — | `enum SessionStartSource`, `fn as_str`, `struct SessionStartRequest`, `enum StartHookTarget`, `struct SessionStartOutcome` |
| `src/events/stop.rs` | — | `struct StopRequest`, `enum StopHookTarget`, `struct StopOutcome` |
| `src/events/user_prompt_submit.rs` | — | `struct UserPromptSubmitRequest`, `struct UserPromptSubmitOutcome` |
| `src/legacy_notify.rs` | — | `fn legacy_notify_json`, `fn notify_hook` |
| `src/lib.rs` | — | `use config_rules`, `use declarations`, `use engine`, `use events`, `const HOOK_EVENT_NAMES`, `const HOOK_EVENT_NAMES_WITH_MATCHERS`, `use legacy_notify`, `use registry`, `use schema`, `use types`, `fn hook_event_key_label`, `fn hook_key` |
| `src/output_spill.rs` | — | — |
| `src/output_spill_tests.rs` | _tests_ | — |
| `src/registry.rs` | — | `struct HooksConfig`, `struct HookListOutcome`, `struct Hooks`, `fn new`, `fn startup_warnings`, `fn dispatch`, `fn preview_session_start`, `fn preview_pre_tool_use`, `fn preview_permission_request`, `fn preview_post_tool_use`, `fn run_session_start`, `fn run_pre_tool_use`, `fn run_permission_request`, `fn run_post_tool_use`, `fn preview_pre_compact`, `fn run_pre_compact`, `fn preview_post_compact`, `fn run_post_compact`, `fn preview_user_prompt_submit`, `fn run_user_prompt_submit`, `fn preview_stop`, `fn run_stop`, `fn list_hooks`, `fn command_from_argv` |
| `src/schema.rs` | — | `fn write_schema_fixtures` |
| `src/types.rs` | — | `type HookFn`, `enum HookResult`, `fn should_abort_operation`, `struct HookResponse`, `struct Hook`, `fn execute`, `struct HookPayload`, `struct HookEventAfterAgent`, `enum HookEvent` |
