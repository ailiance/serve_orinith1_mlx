# `coder-plugin`

> Crate `lib` — dossier `coder-rs/plugin`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Shared plugin identifiers and telemetry-facing summaries.

## Fichiers (3)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | Shared plugin identifiers and telemetry-facing summaries. | `use coder_utils_plugins`, `use load_outcome`, `use plugin_id`, `struct AppConnectorId`, `struct PluginCapabilitySummary`, `struct PluginHookSource`, `struct PluginTelemetryMetadata`, `fn from_plugin_id`, `fn telemetry_metadata` |
| `src/load_outcome.rs` | — | `struct LoadedPlugin`, `fn is_active`, `fn prompt_safe_plugin_description`, `struct PluginLoadOutcome`, `fn from_plugins`, `fn effective_skill_roots`, `fn effective_plugin_skill_roots`, `fn effective_mcp_servers`, `fn effective_apps`, `fn effective_plugin_hook_sources`, `fn effective_plugin_hook_warnings`, `fn capability_summaries`, `fn plugins`, `trait EffectiveSkillRoots` |
| `src/plugin_id.rs` | Stable plugin identifier parsing and validation shared with the plugin cache. | `enum PluginIdError`, `struct PluginId`, `fn new`, `fn parse`, `fn as_key`, `fn validate_plugin_segment` |
