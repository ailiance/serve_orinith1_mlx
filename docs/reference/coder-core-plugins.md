# `coder-core-plugins`

> Crate `lib` — dossier `coder-rs/core-plugins`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (36)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/discoverable.rs` | — | `struct ToolSuggestPluginDiscoveryInput`, `struct ToolSuggestDiscoverablePlugin`, `fn list_tool_suggest_discoverable_plugins` |
| `src/installed_marketplaces.rs` | — | `const INSTALLED_MARKETPLACES_DIR`, `fn marketplace_install_root`, `fn installed_marketplace_roots_from_layer_stack`, `fn resolve_configured_marketplace_root` |
| `src/lib.rs` | — | `mod installed_marketplaces`, `mod loader`, `mod manifest`, `mod marketplace`, `mod marketplace_add`, `mod marketplace_remove`, `mod marketplace_upgrade`, `mod remote`, `mod remote_bundle`, `mod remote_legacy`, `mod startup_sync`, `mod store`, `mod toggles`, `const OPENAI_CURATED_MARKETPLACE_NAME`, `const OPENAI_BUNDLED_MARKETPLACE_NAME`, `type LoadedPlugin`, `type PluginLoadOutcome`, `use discoverable`, `use manager`, `use marketplace_upgrade` |
| `src/loader.rs` | — | `fn log_plugin_load_errors`, `fn load_plugins_from_layer_stack`, `fn remote_installed_plugins_to_config`, `fn refresh_curated_plugin_cache`, `fn curated_plugin_cache_version`, `fn refresh_non_curated_plugin_cache`, `fn refresh_non_curated_plugin_cache_force_reinstall`, `fn configured_curated_plugin_ids_from_codex_home`, `struct ResolvedPluginSkills`, `fn has_enabled_skills`, `fn load_plugin_skills`, `fn load_plugin_apps`, `fn load_plugin_hooks`, `fn plugin_telemetry_metadata_from_root`, `fn load_plugin_mcp_servers`, `fn installed_plugin_telemetry_metadata`, `struct MaterializedMarketplacePluginSource`, `fn materialize_marketplace_plugin_source` |
| `src/loader_tests.rs` | _tests_ | — |
| `src/manager.rs` | — | `struct PluginsConfigInput`, `fn new`, `struct PluginInstallRequest`, `struct PluginReadRequest`, `struct PluginInstallOutcome`, `struct PluginReadOutcome`, `struct PluginDetail`, `struct PluginHookSummary`, `enum PluginDetailsUnavailableReason`, `struct ConfiguredMarketplace`, `struct ConfiguredMarketplacePlugin`, `struct ConfiguredMarketplaceListOutcome`, `struct RemotePluginSyncResult`, `enum PluginRemoteSyncError`, `struct PluginsManager`, `fn new_with_restriction_product`, `fn set_analytics_events_client`, `fn plugins_for_config`, `fn clear_cache`, `fn plugins_for_layer_stack`, `fn effective_skill_roots_for_layer_stack`, `fn build_remote_installed_plugin_marketplaces_from_cache`, `fn cached_global_remote_discoverable_plugins_for_config`, `fn build_and_cache_remote_installed_plugin_marketplaces`, `fn clear_remote_installed_plugins_cache` … (+20) |
| `src/manager_tests.rs` | _tests_ | — |
| `src/manifest.rs` | — | `struct PluginManifest`, `struct PluginManifestPaths`, `enum PluginManifestHooks`, `struct PluginManifestInterface`, `fn load_plugin_manifest` |
| `src/marketplace.rs` | — | `struct ResolvedMarketplacePlugin`, `struct Marketplace`, `struct MarketplaceListError`, `struct MarketplaceListOutcome`, `struct MarketplaceInterface`, `struct MarketplacePlugin`, `enum MarketplacePluginSource`, `struct MarketplacePluginPolicy`, `enum MarketplacePluginInstallPolicy`, `enum MarketplacePluginAuthPolicy`, `enum MarketplaceError`, `fn find_marketplace_plugin`, `fn find_installable_marketplace_plugin`, `fn list_marketplaces`, `fn validate_marketplace_root`, `fn find_marketplace_manifest_path`, `fn load_marketplace`, `fn list_marketplaces_with_home`, `fn plugin_interface_with_marketplace_category`, `fn marketplace_root_dir` |
| `src/marketplace_add/install.rs` | — | — |
| `src/marketplace_add/metadata.rs` | — | — |
| `src/marketplace_add/source.rs` | — | — |
| `src/marketplace_add.rs` | — | `struct MarketplaceAddRequest`, `struct MarketplaceAddOutcome`, `enum MarketplaceAddError`, `fn add_marketplace`, `fn is_local_marketplace_source` |
| `src/marketplace_remove.rs` | — | `struct MarketplaceRemoveRequest`, `struct MarketplaceRemoveOutcome`, `enum MarketplaceRemoveError`, `fn remove_marketplace` |
| `src/marketplace_tests.rs` | _tests_ | — |
| `src/marketplace_upgrade/activation.rs` | — | — |
| `src/marketplace_upgrade/git.rs` | — | — |
| `src/marketplace_upgrade.rs` | — | `struct ConfiguredMarketplaceUpgradeError`, `struct ConfiguredMarketplaceUpgradeOutcome`, `fn all_succeeded`, `fn configured_git_marketplace_names`, `fn upgrade_configured_git_marketplaces` |
| `src/plugin_bundle_archive.rs` | — | — |
| `src/remote/catalog_cache.rs` | — | — |
| `src/remote/remote_installed_plugin_sync.rs` | — | `struct RemoteInstalledPluginBundleSyncOutcome`, `fn changed_local_cache`, `enum RemoteInstalledPluginBundleSyncError`, `struct RemotePluginCacheMutationGuard`, `fn sync_remote_installed_plugin_bundles_once`, `fn mark_remote_plugin_cache_mutation_in_flight` |
| `src/remote/share/checkout.rs` | — | `struct RemotePluginShareCheckoutResult`, `fn checkout_remote_plugin_share` |
| `src/remote/share/local_paths.rs` | — | — |
| `src/remote/share/tests.rs` | — | — |
| `src/remote/share.rs` | — | `use checkout`, `struct RemotePluginShareSaveResult`, `struct RemotePluginShareAccessPolicy`, `enum RemotePluginShareDiscoverability`, `enum RemotePluginShareUpdateDiscoverability`, `enum RemotePluginSharePrincipalType`, `struct RemotePluginShareTarget`, `struct RemotePluginSharePrincipal`, `enum RemotePluginShareTargetRole`, `enum RemotePluginSharePrincipalRole`, `struct RemotePluginShareUpdateTargetsResult`, `fn save_remote_plugin_share`, `fn list_remote_plugin_shares`, `fn load_plugin_share_remote_ids_by_local_path`, `fn delete_remote_plugin_share`, `fn update_remote_plugin_share_targets` |
| `src/remote.rs` | — | `use remote_installed_plugin_sync`, `use share`, `const REMOTE_GLOBAL_MARKETPLACE_NAME`, `const REMOTE_WORKSPACE_MARKETPLACE_NAME`, `const REMOTE_WORKSPACE_SHARED_WITH_ME_MARKETPLACE_NAME`, `const REMOTE_WORKSPACE_SHARED_WITH_ME_PRIVATE_MARKETPLACE_NAME`, `const REMOTE_WORKSPACE_SHARED_WITH_ME_UNLISTED_MARKETPLACE_NAME`, `const REMOTE_GLOBAL_MARKETPLACE_DISPLAY_NAME`, `const REMOTE_WORKSPACE_MARKETPLACE_DISPLAY_NAME`, `const REMOTE_WORKSPACE_SHARED_WITH_ME_PRIVATE_MARKETPLACE_DISPLAY_NAME`, `const REMOTE_WORKSPACE_SHARED_WITH_ME_UNLISTED_MARKETPLACE_DISPLAY_NAME`, `struct RemotePluginServiceConfig`, `struct RemoteMarketplace`, `enum RemoteMarketplaceSource`, `struct RemoteInstalledPlugin`, `struct RemotePluginSummary`, `struct RemotePluginShareContext`, `struct RemotePluginShareSummary`, `struct RemotePluginDetail`, `struct RemotePluginSkill`, `struct RemotePluginSkillDetail`, `struct RemoteDiscoverablePlugin`, `fn is_valid_remote_plugin_id`, `fn validate_remote_plugin_id`, `enum RemotePluginCatalogError` … (+12) |
| `src/remote_bundle.rs` | — | `struct ValidatedRemotePluginBundle`, `enum RemotePluginBundleInstallError`, `fn validate_remote_plugin_bundle`, `fn download_and_install_remote_plugin_bundle` |
| `src/remote_legacy.rs` | — | `struct RemotePluginStatusSummary`, `enum RemotePluginMutationError`, `enum RemotePluginFetchError`, `fn fetch_remote_plugin_status`, `fn fetch_remote_featured_plugin_ids`, `fn enable_remote_plugin`, `fn uninstall_remote_plugin` |
| `src/startup_remote_sync.rs` | — | — |
| `src/startup_remote_sync_tests.rs` | _tests_ | — |
| `src/startup_sync.rs` | — | `fn curated_plugins_repo_path`, `fn read_curated_plugins_sha`, `fn sync_openai_plugins_repo`, `fn has_local_curated_plugins_snapshot` |
| `src/startup_sync_tests.rs` | _tests_ | — |
| `src/store.rs` | — | `const DEFAULT_PLUGIN_VERSION`, `const PLUGINS_CACHE_DIR`, `const PLUGINS_DATA_DIR`, `struct PluginInstallResult`, `struct PluginStore`, `fn new`, `fn try_new`, `fn root`, `fn plugin_base_root`, `fn plugin_root`, `fn plugin_data_root`, `fn active_plugin_version`, `fn active_plugin_root`, `fn is_installed`, `fn install`, `fn install_with_version`, `fn uninstall`, `enum PluginStoreError`, `fn plugin_version_for_source`, `fn validate_plugin_version_segment` |
| `src/store_tests.rs` | _tests_ | — |
| `src/test_support.rs` | — | — |
| `src/toggles.rs` | — | `fn collect_plugin_enabled_candidates` |
