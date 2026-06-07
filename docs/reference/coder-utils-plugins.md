# `coder-utils-plugins`

> Crate `lib` — dossier `coder-rs/utils/plugins`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Plugin path resolution, plaintext mention sigils, and MCP connector helpers shared across Coder crates.

## Fichiers (4)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | Plugin path resolution, plaintext mention sigils, and MCP connector helpers shared across Coder crates. | `mod mcp_connector`, `mod mention_syntax`, `mod plugin_namespace`, `use plugin_namespace`, `struct PluginSkillRoot` |
| `src/mcp_connector.rs` | — | `fn is_connector_id_allowed`, `fn sanitize_name` |
| `src/mention_syntax.rs` | Sigils for tool/plugin mentions in plaintext (shared across Coder crates). | `const TOOL_MENTION_SIGIL`, `const PLUGIN_TEXT_MENTION_SIGIL` |
| `src/plugin_namespace.rs` | Resolve plugin namespace from skill file paths by walking ancestors for `plugin.json`. | `fn find_plugin_manifest_path`, `fn plugin_namespace_for_skill_path` |
