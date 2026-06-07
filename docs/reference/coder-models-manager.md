# `coder-models-manager`

> Crate `lib` — dossier `coder-rs/models-manager`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (12)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/cache.rs` | — | — |
| `src/collaboration_mode_presets.rs` | — | `fn builtin_collaboration_mode_presets` |
| `src/collaboration_mode_presets_tests.rs` | _tests_ | — |
| `src/config.rs` | — | `struct ModelsManagerConfig` |
| `src/lib.rs` | — | `mod collaboration_mode_presets`, `mod manager`, `mod model_info`, `mod model_presets`, `mod test_support`, `use coder_app_server_protocol`, `use config`, `fn bundled_models_response`, `fn client_version_to_whole` |
| `src/manager.rs` | — | `trait ModelsEndpointClient`, `enum RefreshStrategy`, `trait ModelsManager`, `type SharedModelsManager`, `struct OpenAiModelsManager`, `struct StaticModelsManager`, `fn new` |
| `src/manager_tests.rs` | _tests_ | — |
| `src/model_info.rs` | — | `const BASE_INSTRUCTIONS`, `fn with_config_overrides`, `fn model_info_from_slug` |
| `src/model_info_overrides_tests.rs` | _tests_ | — |
| `src/model_info_tests.rs` | _tests_ | — |
| `src/model_presets.rs` | — | `const HIDE_GPT5_1_MIGRATION_PROMPT_CONFIG`, `const HIDE_GPT_5_1_AILIANCE_CODER_MAX_MIGRATION_PROMPT_CONFIG` |
| `src/test_support.rs` | Test-only helpers exposed for dependent crate tests. Production code should not depend on this module. | `fn get_model_offline_for_tests`, `fn construct_model_info_offline_for_tests` |
