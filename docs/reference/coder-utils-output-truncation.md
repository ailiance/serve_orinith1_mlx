# `coder-utils-output-truncation`

> Crate `lib` — dossier `coder-rs/utils/output-truncation`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Helpers for truncating tool and exec output using [`TruncationPolicy`](coder_protocol::protocol::TruncationPolicy).

## Fichiers (2)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | Helpers for truncating tool and exec output using [`TruncationPolicy`](coder_protocol::protocol::TruncationPolicy). | `use coder_utils_string`, `use coder_protocol`, `fn formatted_truncate_text`, `fn truncate_text`, `fn formatted_truncate_text_content_items_with_policy`, `fn truncate_function_output_items_with_policy`, `fn approx_tokens_from_byte_count_i64` |
| `src/truncate_tests.rs` | _tests_ | — |
