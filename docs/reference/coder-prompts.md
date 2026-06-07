# `coder-prompts`

> Crate `lib` — dossier `coder-rs/prompts`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (13)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/agents.rs` | — | `const HIERARCHICAL_AGENTS_MESSAGE` |
| `src/apply_patch.rs` | — | `const APPLY_PATCH_TOOL_INSTRUCTIONS` |
| `src/compact.rs` | — | `const SUMMARIZATION_PROMPT`, `const SUMMARY_PREFIX` |
| `src/goals.rs` | — | `fn continuation_prompt`, `fn budget_limit_prompt`, `fn objective_updated_prompt` |
| `src/goals_tests.rs` | _tests_ | — |
| `src/lib.rs` | — | `use agents`, `use apply_patch`, `use compact`, `use goals`, `use permissions_instructions`, `use realtime`, `use review_exit`, `use review_request` |
| `src/permissions_instructions.rs` | — | `struct PermissionsInstructions`, `fn from_permission_profile`, `fn body` |
| `src/permissions_instructions_tests.rs` | _tests_ | — |
| `src/realtime.rs` | — | `const BACKEND_PROMPT`, `const END_INSTRUCTIONS`, `const START_INSTRUCTIONS` |
| `src/review_exit.rs` | — | `fn render_review_exit_success`, `fn render_review_exit_interrupted` |
| `src/review_exit_tests.rs` | _tests_ | — |
| `src/review_request.rs` | — | `const REVIEW_PROMPT`, `struct ResolvedReviewRequest`, `fn resolve_review_request`, `fn review_prompt`, `fn user_facing_hint` |
| `src/review_request_tests.rs` | _tests_ | — |
