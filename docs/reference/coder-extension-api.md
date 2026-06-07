# `coder-extension-api`

> Crate `lib` — dossier `coder-rs/ext/extension-api`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (15)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `examples/enabled_extensions/shared_state_extension.rs` | — | `fn install`, `fn recorded_style_contributions`, `fn recorded_usage_contributions` |
| `examples/enabled_extensions.rs` | — | — |
| `src/capabilities/agent.rs` | — | `type AgentSpawnFuture`, `trait AgentSpawner` |
| `src/capabilities/events.rs` | — | `trait ExtensionEventSink`, `struct NoopExtensionEventSink` |
| `src/capabilities/mod.rs` | — | `use agent`, `use events`, `use response_items` |
| `src/capabilities/response_items.rs` | — | `type ResponseItemInjectionFuture`, `trait ResponseItemInjector`, `struct NoopResponseItemInjector` |
| `src/contributors/prompt.rs` | — | `enum PromptSlot`, `struct PromptFragment`, `fn new`, `fn developer_policy`, `fn developer_capability`, `fn separate_developer`, `fn slot`, `fn text` |
| `src/contributors/thread_lifecycle.rs` | — | `struct ThreadStartInput`, `struct ThreadResumeInput`, `struct ThreadIdleInput`, `struct ThreadStopInput` |
| `src/contributors/tool_lifecycle.rs` | — | `type ToolLifecycleFuture`, `enum ToolCallSource`, `enum ToolCallOutcome`, `struct ToolStartInput`, `struct ToolFinishInput` |
| `src/contributors/turn_input.rs` | — | `struct TurnInputEnvironment`, `struct TurnInputContext` |
| `src/contributors/turn_lifecycle.rs` | — | `struct TurnStartInput`, `struct TurnStopInput`, `struct TurnAbortInput`, `struct TurnErrorInput` |
| `src/contributors.rs` | — | `use prompt`, `use thread_lifecycle`, `use tool_lifecycle`, `use turn_input`, `use turn_lifecycle`, `trait ContextContributor`, `trait ThreadLifecycleContributor`, `trait TurnLifecycleContributor`, `trait TurnInputContributor`, `trait ConfigContributor`, `trait TokenUsageContributor`, `trait ToolContributor`, `trait ToolLifecycleContributor`, `trait ApprovalReviewContributor`, `trait TurnItemContributor` |
| `src/lib.rs` | — | `use capabilities`, `use coder_context_fragments`, `use coder_protocol`, `use coder_tools`, `use contributors`, `use registry`, `use state` |
| `src/registry.rs` | — | `struct ExtensionRegistryBuilder`, `fn new`, `fn with_event_sink`, `fn event_sink`, `fn approval_review_contributor`, `fn thread_lifecycle_contributor`, `fn turn_lifecycle_contributor`, `fn config_contributor`, `fn token_usage_contributor`, `fn prompt_contributor`, `fn turn_input_contributor`, `fn tool_contributor`, `fn tool_lifecycle_contributor`, `fn turn_item_contributor`, `fn build`, `struct ExtensionRegistry`, `fn thread_lifecycle_contributors`, `fn turn_lifecycle_contributors`, `fn config_contributors`, `fn token_usage_contributors`, `fn approval_review`, `fn context_contributors`, `fn turn_input_contributors`, `fn tool_contributors`, `fn tool_lifecycle_contributors` … (+2) |
| `src/state.rs` | — | `struct ExtensionData`, `fn new`, `fn level_id`, `fn get`, `fn get_or_init`, `fn insert`, `fn remove` |
