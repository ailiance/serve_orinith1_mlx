# `coder-memories-write`

> Crate `lib` — dossier `coder-rs/memories/write`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Write-path implementation for Coder memories. This crate owns the startup memory pipeline, file-backed memory artifact helpers, Phase 1 and Phase 2 prompt rendering, extension pruning, and workspace diffing.

## Fichiers (21)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/control.rs` | — | `fn clear_memory_roots_contents` |
| `src/extensions/ad_hoc.rs` | — | — |
| `src/extensions/ad_hoc_tests.rs` | _tests_ | — |
| `src/extensions/mod.rs` | — | `use prune` |
| `src/extensions/prune.rs` | — | `fn prune_old_extension_resources` |
| `src/extensions/prune_tests.rs` | _tests_ | — |
| `src/guard.rs` | — | — |
| `src/guard_tests.rs` | _tests_ | — |
| `src/lib.rs` | Write-path implementation for Coder memories. This crate owns the startup memory pipeline, file-backed memory artifact helpers, Phase 1 and Phase 2 prompt rendering, extension pruning, and workspace diffing. | `mod workspace`, `use control`, `use extensions`, `use prompts`, `use start`, `use storage`, `fn memory_root`, `fn rollout_summaries_dir`, `fn memory_extensions_root`, `fn raw_memories_file`, `fn ensure_layout` |
| `src/metrics.rs` | — | — |
| `src/phase1.rs` | — | `fn run`, `fn prune`, `fn output_schema` |
| `src/phase2.rs` | — | `fn run` |
| `src/prompts.rs` | — | `fn build_consolidation_prompt`, `fn build_stage_one_input_message` |
| `src/prompts_tests.rs` | _tests_ | — |
| `src/runtime.rs` | — | — |
| `src/start.rs` | — | `fn start_memories_startup_task` |
| `src/startup_tests.rs` | _tests_ | — |
| `src/storage.rs` | — | `fn rebuild_raw_memories_file_from_memories`, `fn sync_rollout_summaries_from_memories`, `fn rollout_summary_file_stem` |
| `src/storage_tests.rs` | _tests_ | — |
| `src/workspace.rs` | — | `fn prepare_memory_workspace`, `fn memory_workspace_diff`, `fn write_workspace_diff`, `fn reset_memory_workspace_baseline` |
| `src/workspace_tests.rs` | _tests_ | — |
