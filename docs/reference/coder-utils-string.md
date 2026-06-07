# `coder-utils-string`

> Crate `lib` — dossier `coder-rs/utils/string`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (4)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/json.rs` | JSON serialization helpers for output that must remain parseable as JSON while staying safe for ASCII-only transports. | `fn to_ascii_json_string` |
| `src/lib.rs` | — | `use json`, `use truncate`, `fn take_bytes_at_char_boundary`, `fn sanitize_metric_tag_value`, `fn find_uuids`, `fn normalize_markdown_hash_location_suffix` |
| `src/truncate/tests.rs` | — | — |
| `src/truncate.rs` | Utilities for truncating large chunks of output while preserving a prefix and suffix on UTF-8 boundaries. | `fn truncate_middle_chars`, `fn truncate_middle_with_token_budget`, `fn approx_token_count`, `fn approx_bytes_for_tokens`, `fn approx_tokens_from_byte_count` |
