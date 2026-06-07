# `coder-memories-read`

> Crate `lib` — dossier `coder-rs/memories/read`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Read-path helpers for Coder memories. This crate owns memory injection, memory citation parsing, and telemetry classification for read access to the memory folder. It intentionally does not depend on the memory write pipeline.

## Fichiers (5)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/citations.rs` | — | `fn parse_memory_citation`, `fn thread_ids_from_memory_citation` |
| `src/citations_tests.rs` | _tests_ | — |
| `src/lib.rs` | Read-path helpers for Coder memories. This crate owns memory injection, memory citation parsing, and telemetry classification for read access to the memory folder. It intentionally does not depend on the memory write pipeline. | `mod citations`, `mod usage`, `fn memory_root` |
| `src/metrics.rs` | — | `const MEMORIES_USAGE_METRIC` |
| `src/usage.rs` | — | `use crate`, `enum MemoriesUsageKind`, `fn as_tag`, `fn memories_usage_kinds_from_command` |
