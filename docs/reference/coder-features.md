# `coder-features`

> Crate `lib` — dossier `coder-rs/features`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Centralized feature flags and metadata. This crate defines the feature registry plus the logic used to resolve an effective feature set from config-like inputs.

## Fichiers (4)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/feature_configs.rs` | — | `struct MultiAgentV2ConfigToml`, `struct AppsMcpPathOverrideConfigToml`, `struct NetworkProxyConfigToml`, `enum NetworkProxyModeToml`, `enum NetworkProxyDomainPermissionToml`, `enum NetworkProxyUnixSocketPermissionToml` |
| `src/legacy.rs` | — | `fn legacy_feature_keys`, `fn apply` |
| `src/lib.rs` | Centralized feature flags and metadata. This crate defines the feature registry plus the logic used to resolve an effective feature set from config-like inputs. | `use feature_configs`, `use legacy`, `enum Stage`, `fn experimental_menu_name`, `fn experimental_menu_description`, `fn experimental_announcement`, `enum Feature`, `fn key`, `fn stage`, `fn default_enabled`, `struct LegacyFeatureUsage`, `struct Features`, `struct FeatureOverrides`, `struct FeatureConfigSource`, `fn with_defaults`, `fn enabled`, `fn apps_enabled_for_auth`, `fn use_legacy_landlock`, `fn enable`, `fn disable`, `fn set_enabled`, `fn record_legacy_usage_force`, `fn record_legacy_usage`, `fn legacy_feature_usages`, `fn emit_metrics` … (+15) |
| `src/tests.rs` | — | — |
