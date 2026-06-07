# `coder-utils-path`

> Crate `lib` — dossier `coder-rs/utils/path-utils`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Path normalization, symlink resolution, and atomic writes shared across Coder crates.

## Fichiers (3)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/env.rs` | Functions for environment detection that need to be shared across crates. | `fn is_wsl` |
| `src/lib.rs` | Path normalization, symlink resolution, and atomic writes shared across Coder crates. | `use env`, `fn normalize_for_path_comparison`, `fn paths_match_after_normalization`, `fn normalize_for_native_workdir`, `struct SymlinkWritePaths`, `fn resolve_symlink_write_paths`, `fn write_atomically` |
| `src/path_utils_tests.rs` | _tests_ | — |
