# `coder-goal-extension`

> Crate `lib` — dossier `coder-rs/ext/goal`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Extension crate sketch for the `/goal` feature. This crate is intentionally not wired into the host yet. It contains the goal tool specs, extension registration shape, and the parts of runtime accounting that can be represented with today's extension API.

## Fichiers (12)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/accounting.rs` | — | — |
| `src/api.rs` | — | `enum GoalServiceError`, `enum GoalObjectiveUpdate`, `enum GoalTokenBudgetUpdate`, `struct GoalSetRequest`, `struct GoalSetOutcome`, `fn apply_runtime_effects`, `struct GoalService`, `fn new`, `fn get_thread_goal`, `fn set_thread_goal`, `fn clear_thread_goal` |
| `src/events.rs` | — | — |
| `src/extension.rs` | — | `struct GoalExtensionConfig`, `struct GoalExtension`, `fn install_with_backend` |
| `src/lib.rs` | Extension crate sketch for the `/goal` feature. This crate is intentionally not wired into the host yet. It contains the goal tool specs, extension registration shape, and the parts of runtime accounting that can be represented with today's extension API. | `use api`, `use extension`, `use runtime`, `use spec`, `use tool` |
| `src/metrics.rs` | — | — |
| `src/runtime.rs` | — | `struct GoalRuntimeHandle`, `struct PreviousGoalSnapshot`, `fn prepare_external_goal_mutation`, `fn apply_external_goal_set`, `fn apply_external_goal_clear`, `fn usage_limit_active_goal_for_turn`, `fn restore_after_resume` |
| `src/spec.rs` | Responses API tool definitions for persisted thread goals. | `const GET_GOAL_TOOL_NAME`, `const CREATE_GOAL_TOOL_NAME`, `const UPDATE_GOAL_TOOL_NAME`, `fn create_get_goal_tool`, `fn create_create_goal_tool`, `fn create_update_goal_tool` |
| `src/steering.rs` | — | — |
| `src/tool.rs` | — | `struct CreateGoalRequest` |
| `tests/accounting.rs` | _tests_ | — |
| `tests/goal_extension_backend.rs` | _tests_ | — |
