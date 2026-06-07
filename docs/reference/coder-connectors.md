# `coder-connectors`

> Crate `lib` — dossier `coder-rs/connectors`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (6)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/accessible.rs` | — | `struct AccessibleConnectorTool`, `fn collect_accessible_connectors` |
| `src/directory_cache.rs` | — | `struct ConnectorDirectoryCacheContext`, `fn new` |
| `src/filter.rs` | — | `fn filter_tool_suggest_discoverable_connectors`, `fn filter_disallowed_connectors` |
| `src/lib.rs` | — | `mod accessible`, `mod filter`, `mod merge`, `mod metadata`, `use directory_cache`, `const CONNECTORS_CACHE_TTL`, `struct ConnectorDirectoryCacheKey`, `fn new`, `struct DirectoryListResponse`, `struct DirectoryApp`, `fn cached_directory_connectors`, `fn list_all_connectors_with_options` |
| `src/merge.rs` | — | `fn merge_connectors`, `fn merge_plugin_connectors`, `fn merge_plugin_connectors_with_accessible`, `fn plugin_connector_to_app_info` |
| `src/metadata.rs` | — | `fn connector_display_label`, `fn connector_mention_slug`, `fn connector_mention_slug_from_name`, `fn connector_install_url`, `fn sanitize_name` |
