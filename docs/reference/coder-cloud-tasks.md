# `coder-cloud-tasks`

> Crate `lib` — dossier `coder-rs/cloud-tasks`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (9)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/app.rs` | — | `struct EnvironmentRow`, `struct EnvModalState`, `struct BestOfModalState`, `enum ApplyResultLevel`, `struct ApplyModalState`, `struct App`, `fn new`, `fn next`, `fn prev`, `fn load_tasks`, `struct DiffOverlay`, `struct AttemptView`, `fn has_diff`, `fn has_text`, `fn current_attempt`, `fn base_attempt_mut`, `fn set_view`, `fn expected_attempts`, `fn attempt_count`, `fn attempt_display_total`, `fn step_attempt`, `fn current_can_apply`, `fn apply_selection_to_fields`, `enum DetailView`, `enum AppEvent` |
| `src/cli.rs` | — | `struct Cli`, `enum Command`, `struct ExecCommand`, `struct StatusCommand`, `struct ListCommand`, `struct ApplyCommand`, `struct DiffCommand` |
| `src/env_detect.rs` | — | `struct AutodetectSelection`, `fn autodetect_environment_id`, `fn list_environments` |
| `src/lib.rs` | — | `use cli`, `fn run_main` |
| `src/new_task.rs` | — | `struct NewTaskPage`, `fn new` |
| `src/scrollable_diff.rs` | — | `struct ScrollViewState`, `fn clamp`, `struct ScrollableDiff`, `fn new`, `fn set_content`, `fn set_width`, `fn set_viewport`, `fn wrapped_lines`, `fn wrapped_src_indices`, `fn raw_line_at`, `fn scroll_by`, `fn page_by`, `fn scroll_to_top`, `fn scroll_to_bottom`, `fn percent_scrolled` |
| `src/ui.rs` | — | `fn draw`, `fn draw_new_task_page`, `fn draw_apply_modal`, `fn draw_env_modal`, `fn draw_best_of_modal` |
| `src/util.rs` | — | `fn set_user_agent_suffix`, `fn append_error_log`, `fn normalize_base_url`, `fn load_auth_manager`, `fn build_chatgpt_headers`, `fn task_url`, `fn format_relative_time`, `fn format_relative_time_now` |
| `tests/env_filter.rs` | _tests_ | — |
