# coder-core-plugins

> Moteur complet de gestion des plugins : découverte, installation, synchronisation locale/distante, mise à jour des marketplaces et exposition des compétences et serveurs MCP aux couches supérieures.

| | |
|---|---|
| **Couche** | 13 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés |

---

## 1. Rôle et responsabilité

`coder-core-plugins` est la crate centrale du sous-système plugins. Elle orchestre l'intégralité du cycle de vie des plugins : lecture et validation des manifestes (`plugin.json`), chargement des compétences/hooks/MCP/apps depuis les sources locales ou distantes, installation et désinstallation dans le store sur disque, synchronisation de la liste curatée depuis `github.com/openai/plugins` (3 transports de repli), synchronisation des plugins installés côté serveur distant (bundles tar.gz), gestion des marketplaces (ajout, retrait, mise à jour Git, résolution de conflits), filtrage pour la suggestion d'outils (`ToolSuggest`) et cache en mémoire à plusieurs niveaux (config TOML versionné, plugins distants, catalogue global découvrable).

Ce que la crate **ne fait pas** : elle ne gère pas directement les sessions utilisateur, l'authentification (déléguée à `coder-login`/`coder-model-provider`), ni l'exécution des hooks ou des compétences (déléguée à `coder-hooks`/`coder-core-skills`).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  `coder-analytics`, `coder-app-server-protocol`, `coder-config`, `coder-core-skills`,
  `coder-exec-server`, `coder-git-utils`, `coder-hooks`, `coder-login`,
  `coder-model-provider`, `coder-otel`, `coder-plugin`, `coder-protocol`,
  `coder-utils-absolute-path`, `coder-utils-plugins`

- **Dépendances externes notables** :
  `anyhow`, `chrono`, `dirs`, `flate2`, `indexmap`, `reqwest`, `semver`,
  `serde` / `serde_json`, `tar`, `tempfile`, `thiserror`, `tokio` (fs / macros / rt / time),
  `toml`, `tracing`, `url`, `zip`

- **Crates dépendantes** (qui l'utilisent) :
  `coder-app-server`, `coder-cli`, `coder-core`, `coder-tui`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` | pub | Racine : réexporte les types publics, constantes globales, aliases de types |
| `manager` | pub(crate) | Orchestrateur central `PluginsManager` ; caches en mémoire, démarrage des tâches de fond |
| `loader` | pub(crate) | Chargement des compétences, hooks, MCP, apps, télémétrie depuis les répertoires de plugins |
| `store` | pub(crate) | Store sur disque : `plugins/cache/<marketplace>/<id>/<version>/` ; install/uninstall atomique |
| `manifest` | pub(crate) | Parse `plugin.json` (`.ailiance_coder-plugin/` ou `.claude-plugin/`) |
| `marketplace` | pub(crate) | Lecture `marketplace.json`, résolution sources Local/Git, politiques d'installation |
| `marketplace_add` | pub(crate) | Ajout d'une marketplace (clone Git ou chemin local) dans `config.toml` |
| `marketplace_add::install` | priv | Mise en place du répertoire de la marketplace |
| `marketplace_add::metadata` | priv | Extraction du nom de la marketplace depuis son manifeste |
| `marketplace_add::source` | priv | Parsing de la source (URL Git vs chemin local), normalisation GitHub |
| `marketplace_remove` | pub(crate) | Retrait d'une marketplace de la configuration et du disque |
| `marketplace_upgrade` | pub | Mise à jour Git des marketplaces configurées (git pull atomique) |
| `marketplace_upgrade::activation` | priv | Sélection des marketplaces à mettre à jour |
| `marketplace_upgrade::git` | priv | Opération git pull avec timeout 30 s |
| `installed_marketplaces` | pub(crate) | Résolution des répertoires d'installation des marketplaces depuis la pile de config |
| `remote` | pub(crate) | API distante `chatgpt.com/ps/plugins/*` : fetchers, cache catalogue, sync bundles, partage |
| `remote::catalog_cache` | priv | Cache disque du catalogue global des plugins distants |
| `remote::remote_installed_plugin_sync` | priv | Worker de fond : synchronisation des bundles de plugins installés côté distant |
| `remote::share` | priv | API de partage de plugins distants (`RemotePluginShare*`) |
| `remote_bundle` | pub(crate) | Téléchargement et extraction de bundles tar.gz (50 MiB / 250 MiB) |
| `remote_legacy` | pub(crate) | API legacy `/plugins/list` et `/plugins/featured` |
| `startup_sync` | pub(crate) | Synchronisation du dépôt curatée au démarrage (3 transports : git → HTTP → archive) |
| `startup_remote_sync` | pub(crate) | Sync additive one-shot depuis l'API `/plugins/list` au démarrage (guarded par marqueur) |
| `discoverable` | pub(crate) | Filtrage `ToolSuggest` : allowlist 28 IDs + 3 marketplaces |
| `toggles` | pub(crate) | Parsing des événements TOML pour activer/désactiver les plugins |
| `plugin_bundle_archive` | priv | Décompression d'archives tar.gz de bundles |
| `test_support` | priv | Utilitaires de tests |
| `*_tests.rs` (co-localisés) | priv (`cfg(test)`) | Tests : `loader_tests`, `manager_tests`, `store_tests`, `marketplace_tests`, `startup_sync_tests`, `startup_remote_sync_tests` |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `PluginsManager` | pub | `manager` | Orchestrateur principal ; contient `PluginStore`, caches `RwLock`, sémaphore de sync distante |
| `PluginsConfigInput` | pub | `manager` | Paramètres d'entrée pour résoudre les plugins depuis la pile de config |
| `PluginInstallRequest` | pub | `manager` | Requête d'installation : marketplace, plugin ID, options |
| `PluginInstallOutcome` | pub | `manager` | Résultat d'une installation |
| `PluginUninstallError` | pub | `manager` | Erreurs de désinstallation |
| `PluginRemoteSyncError` | pub | `manager` | Erreurs de synchronisation distante |
| `RemotePluginSyncResult` | pub | `manager` | Résultat de la synchro distante (plugins ajoutés/supprimés) |
| `PluginReadRequest` | pub | `manager` | Requête de lecture des détails d'un plugin |
| `PluginReadOutcome` | pub | `manager` | Résultat de la lecture d'un plugin |
| `PluginDetail` | pub | `manager` | Détails complets d'un plugin installé |
| `PluginHookSummary` | pub | `manager` | Résumé des hooks d'un plugin |
| `ConfiguredMarketplace` | pub | `manager` | Marketplace configurée (métadonnées + liste de plugins) |
| `ConfiguredMarketplacePlugin` | pub | `manager` | Plugin issu d'une marketplace configurée |
| `ConfiguredMarketplaceListOutcome` | pub | `manager` | Résultat de l'énumération des marketplaces configurées |
| `PluginInstallError` | pub | `manager` | Erreurs d'installation (enum) |
| `PluginDetailsUnavailableReason` | pub | `manager` | Raison pour laquelle les détails d'un plugin ne sont pas disponibles |
| `CachedPluginLoadOutcome` | priv | `manager` | Cache en mémoire d'un chargement de plugins, keyed par hash de config TOML |
| `FeaturedPluginIdsCacheKey` | priv | `manager` | Clé du cache des IDs de plugins mis en avant |
| `CachedFeaturedPluginIds` | priv | `manager` | Cache des IDs de plugins mis en avant |
| `RemoteInstalledPluginsCacheRefreshRequest` | priv | `manager` | Requête de rafraîchissement du cache des plugins installés distants |
| `RemoteInstalledPluginsCacheRefreshState` | priv | `manager` | État du rafraîchissement (in-flight / requested) |
| `NonCuratedCacheRefreshRequest` | priv | `manager` | Requête de rafraîchissement du cache non-curatée |
| `NonCuratedCacheRefreshState` | priv | `manager` | État du rafraîchissement non-curatée |
| `NonCuratedCacheRefreshMode` | priv | `manager` | Mode de rafraîchissement (normal / force-reinstall) |
| `ConfiguredMarketplaceUpgradeState` | priv | `manager` | État de mise à jour des marketplaces configurées |
| `PluginStore` | pub | `store` | Store disque : `plugins/cache/<marketplace>/<id>/<version>/` |
| `PluginInstallResult` | pub | `store` | Résultat d'installation dans le store (id, version, path) |
| `PluginStoreError` | pub | `store` | Erreurs du store (Io, Invalid) |
| `PluginManifest` | pub | `manifest` | Manifeste complet d'un plugin |
| `PluginManifestPaths` | pub | `manifest` | Chemins vers skills, mcp_servers, apps, hooks |
| `PluginManifestHooks` | pub | `manifest` | Enum : hooks inline (`HooksFile`) ou par chemins (`AbsolutePathBuf`) |
| `PluginManifestInterface` | pub | `manifest` | Métadonnées d'interface : display_name, description, URLs, icônes, screenshots |
| `RawPluginManifest` | priv | `manifest` | Forme brute désérialisée avant validation |
| `RawPluginManifestInterface` | priv | `manifest` | Interface brute |
| `RawPluginManifestHooks` | priv | `manifest` | Hooks bruts (Path / Paths / Inline / InlineList / Invalid) |
| `RawPluginManifestDefaultPrompt` | priv | `manifest` | Prompt par défaut brut |
| `RawPluginManifestPath` | priv | `manifest` | Chemin brut (string ou liste) |
| `Marketplace` | pub | `marketplace` | Marketplace avec ses plugins résolus |
| `MarketplacePlugin` | pub | `marketplace` | Plugin d'une marketplace (name, version, source, policy, interface) |
| `MarketplacePluginSource` | pub | `marketplace` | Source : `Local { path }` ou `Git { url, path, ref_name, sha }` |
| `MarketplacePluginPolicy` | pub | `marketplace` | Politique d'installation / auth / produits |
| `MarketplacePluginInstallPolicy` | pub | `marketplace` | Enum : NotAvailable / Available / InstalledByDefault |
| `MarketplacePluginAuthPolicy` | pub | `marketplace` | Enum : OnInstall / OnUse |
| `MarketplaceError` | pub | `marketplace` | Erreurs de marketplace |
| `ResolvedMarketplacePlugin` | pub | `marketplace` | Plugin résolu (id, source, policy, interface, manifest) |
| `MarketplaceInterface` | pub | `marketplace` | Interface d'une marketplace (display_name) |
| `MarketplaceListError` | pub | `marketplace` | Erreur de listage (path, message) |
| `MarketplaceListOutcome` | pub | `marketplace` | Résultat de listage (marketplaces, errors) |
| `MarketplaceAddRequest` | pub | `marketplace_add` | Requête d'ajout (source, ref_name, sparse_paths) |
| `MarketplaceAddOutcome` | pub | `marketplace_add` | Résultat d'ajout (name, source_display, installed_root, already_added) |
| `MarketplaceAddError` | pub | `marketplace_add` | Erreurs d'ajout (InvalidRequest / Internal) |
| `MarketplaceRemoveRequest` | pub | `marketplace_remove` | Requête de retrait (marketplace_name) |
| `MarketplaceRemoveOutcome` | pub | `marketplace_remove` | Résultat de retrait (name, removed_installed_root) |
| `MarketplaceRemoveError` | pub | `marketplace_remove` | Erreurs de retrait |
| `ConfiguredMarketplaceUpgradeError` | pub | `marketplace_upgrade` | Erreur de mise à jour d'une marketplace (name, message) |
| `ConfiguredMarketplaceUpgradeOutcome` | pub | `marketplace_upgrade` | Résultat global de mise à jour (selected, upgraded_roots, errors) |
| `RemotePluginServiceConfig` | pub | `remote` | Config du service distant (chatgpt_base_url) |
| `RemoteMarketplace` | pub | `remote` | Marketplace distante (name, display_name, plugins) |
| `RemoteMarketplaceSource` | pub | `remote` | Source : Global / WorkspaceDirectory / SharedWithMe |
| `RemoteInstalledPlugin` | pub | `remote` | Plugin installé côté distant |
| `RemotePluginSummary` | pub | `remote` | Résumé d'un plugin distant (id, name, context de partage, status) |
| `RemotePluginShareContext` | pub | `remote` | Contexte de partage (remote_id, version, discoverabilité, URL, créateur) |
| `RemotePluginDetail` | pub | `remote` | Détails complets d'un plugin distant (skills, apps, bundle URL) |
| `RemotePluginSkill` | pub | `remote` | Compétence distante (name, description, interface, enabled) |
| `RemotePluginSkillDetail` | pub | `remote` | Contenu d'une compétence distante |
| `RemoteDiscoverablePlugin` | pub | `remote` | Plugin découvrable (config_id, name, description, has_skills, app_ids) |
| `RemotePluginScope` | pub | `remote` | Enum : Global / Workspace |
| `RemotePluginCatalogError` | pub | `remote` | 16 variantes d'erreurs du catalogue distant |
| `RemoteInstalledPluginBundleSyncError` | pub | `remote` | Erreurs de sync de bundles distants |
| `RemoteInstalledPluginBundleSyncOutcome` | pub | `remote` | Résultat de la sync de bundles |
| `RemotePluginCacheMutationGuard` | pub | `remote` | Garde de mutation du cache distant |
| `ValidatedRemotePluginBundle` | pub | `remote_bundle` | Bundle validé prêt au téléchargement/installation |
| `RemotePluginBundleInstallError` | pub | `remote_bundle` | 14 variantes d'erreurs d'installation de bundle |
| `RemotePluginStatusSummary` | pub | `remote_legacy` | Résumé de statut d'un plugin (legacy `/plugins/list`) |
| `RemotePluginMutationError` | pub | `remote_legacy` | Erreurs de mutation distante legacy |
| `RemotePluginFetchError` | pub | `remote_legacy` | Erreurs de fetch legacy |
| `ResolvedPluginSkills` | pub | `loader` | Compétences résolues (skills, disabled_skill_paths, had_errors) |
| `MaterializedMarketplacePluginSource` | pub | `loader` | Source de plugin matérialisée (path, _tempdir) |
| `PluginMcpServersFile` | priv | `loader` | Fichier `.mcp.json` désérialisé |
| `PluginMcpFile` | priv | `loader` | Entrée MCP individuelle |
| `PluginAppFile` | priv | `loader` | Fichier `.app.json` désérialisé |
| `PluginMcpDiscovery` | priv | `loader` | Résultat de découverte MCP |
| `ToolSuggestPluginDiscoveryInput` | pub | `discoverable` | Paramètres pour `list_tool_suggest_discoverable_plugins` |
| `ToolSuggestDiscoverablePlugin` | pub | `discoverable` | Plugin suggérable (id, name, description, has_skills, mcp_server_names, app_connector_ids) |

### 4.2 Fonctions et méthodes

**`manager` — `PluginsManager`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `new(coder_home, config) -> Self` | pub | Crée un manager avec config standard |
| `new_with_restriction_product(coder_home, config, product) -> Self` | pub | Crée un manager avec restriction produit |
| `set_analytics_events_client(client)` | pub | Injecte le client analytics |
| `plugins_for_config(input) -> PluginLoadOutcome` | pub async | Charge les plugins depuis la config (avec cache TOML versionné) |
| `plugins_for_layer_stack(stack) -> PluginLoadOutcome` | pub async | Charge via la pile de couches |
| `effective_skill_roots_for_layer_stack(stack) -> Vec<PathBuf>` | pub async | Retourne les racines de compétences effectives |
| `clear_cache()` | pub | Vide tous les caches mémoire |
| `install_plugin(input, req) -> Result<PluginInstallOutcome, PluginInstallError>` | pub async | Installe un plugin depuis une marketplace |
| `install_plugin_with_remote_sync(input, req) -> Result<PluginInstallOutcome, PluginInstallError>` | pub async | Installe avec synchronisation distante préalable |
| `uninstall_plugin(input, plugin_id) -> Result<(), PluginUninstallError>` | pub async | Désinstalle un plugin |
| `uninstall_plugin_with_remote_sync(input, plugin_id) -> Result<(), PluginUninstallError>` | pub async | Désinstalle avec sync distante |
| `sync_plugins_from_remote(input) -> Result<RemotePluginSyncResult, PluginRemoteSyncError>` | pub async | Synchronise depuis l'API distante |
| `list_marketplaces_for_config(input) -> ConfiguredMarketplaceListOutcome` | pub async | Liste les marketplaces configurées |
| `discover_marketplaces_for_config(input) -> MarketplaceListOutcome` | pub async | Découvre les marketplaces dans la pile de config |
| `read_plugin_for_config(input, req) -> PluginReadOutcome` | pub async | Lit les détails d'un plugin installé |
| `read_plugin_detail_for_marketplace_plugin(input, marketplace, plugin) -> PluginDetail` | pub async | Lit les détails d'un plugin de marketplace |
| `maybe_start_plugin_startup_tasks_for_config(input)` | pub async | Démarre les tâches de démarrage (sync curatée) si nécessaire |
| `maybe_start_plugin_list_background_tasks_for_config(input)` | pub async | Démarre les tâches de fond pour la liste des plugins |
| `maybe_start_remote_installed_plugins_cache_refresh(input)` | pub async | Démarre le rafraîchissement du cache des plugins installés distants |
| `maybe_start_remote_installed_plugin_bundle_sync(input)` | pub async | Démarre la synchronisation des bundles distants |
| `maybe_start_non_curated_plugin_cache_refresh(input)` | pub async | Démarre le rafraîchissement du cache non-curatée |
| `upgrade_configured_marketplaces_for_config(input, name) -> ConfiguredMarketplaceUpgradeOutcome` | pub async | Met à jour les marketplaces Git configurées |
| `featured_plugin_ids_for_config(input) -> Vec<String>` | pub async | Retourne les IDs de plugins mis en avant |
| `build_remote_installed_plugin_marketplaces_from_cache() -> Vec<RemoteMarketplace>` | pub | Construit les marketplaces distantes depuis le cache |
| `cached_global_remote_discoverable_plugins_for_config(input) -> Vec<RemoteDiscoverablePlugin>` | pub async | Retourne les plugins découvrables depuis le cache global |
| `list_tool_suggest_discoverable_plugins(input) -> anyhow::Result<Vec<ToolSuggestDiscoverablePlugin>>` | pub async | Retourne les plugins suggérables pour ToolSuggest |
| `configured_plugins_from_stack(stack) -> Vec<...>` | priv | Extrait les plugins de la pile de config |
| `configured_plugins_from_user_config_value(value) -> Vec<...>` | pub(crate) | Extrait depuis une valeur de config utilisateur |

**`loader`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `load_plugins_from_layer_stack(...) -> PluginLoadOutcome<McpServerConfig>` | pub async | Charge tous les plugins de la pile |
| `remote_installed_plugins_to_config(...) -> HashMap<String, PluginConfig>` | pub | Convertit les plugins distants en config |
| `refresh_curated_plugin_cache(coder_home) -> Result<bool, String>` | pub | Rafraîchit le cache curatée depuis le dépôt local |
| `refresh_non_curated_plugin_cache(coder_home, config)` | pub | Rafraîchit le cache non-curatée |
| `refresh_non_curated_plugin_cache_force_reinstall(coder_home, config)` | pub | Forçage de réinstallation non-curatée |
| `configured_curated_plugin_ids_from_coder_home(coder_home) -> Vec<String>` | pub | Retourne les IDs curatés configurés |
| `curated_plugin_cache_version(plugin_version: &str) -> String` | pub | Tronque le SHA à 8 caractères |
| `load_plugin_skills(plugin_root, config) -> ResolvedPluginSkills` | pub async | Charge les compétences d'un plugin |
| `load_plugin_apps(plugin_root) -> Vec<AppConnectorId>` | pub async | Charge les apps connectors d'un plugin |
| `load_plugin_hooks(plugin_root, config) -> (Vec<PluginHookSource>, Vec<String>)` | pub | Charge les hooks d'un plugin |
| `load_plugin_mcp_servers(plugin_root) -> HashMap<String, McpServerConfig>` | pub async | Charge les serveurs MCP d'un plugin |
| `plugin_telemetry_metadata_from_root(plugin_root) -> PluginTelemetryMetadata` | pub async | Extrait les métadonnées de télémétrie |
| `installed_plugin_telemetry_metadata(coder_home) -> Vec<PluginTelemetryMetadata>` | pub async | Métadonnées de tous les plugins installés |
| `materialize_marketplace_plugin_source(source) -> MaterializedMarketplacePluginSource` | pub | Clone une source Git dans un tempdir |

**`store`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `PluginStore::new(root) -> Self` | pub | Crée un store avec le répertoire racine |
| `PluginStore::try_new(root) -> Result<Self, PluginStoreError>` | pub | Crée avec validation |
| `root() / plugin_base_root() / plugin_root() / plugin_data_root()` | pub | Accesseurs de chemins |
| `active_plugin_version(marketplace, id) -> Option<String>` | pub | Version active d'un plugin |
| `active_plugin_root(marketplace, id) -> Option<PathBuf>` | pub | Répertoire racine du plugin actif |
| `is_installed(marketplace, id) -> bool` | pub | Vérifie si un plugin est installé |
| `install(marketplace, id, source) -> Result<PluginInstallResult, PluginStoreError>` | pub | Installe depuis une source |
| `install_with_version(marketplace, id, version, source) -> Result<PluginInstallResult, PluginStoreError>` | pub | Installe avec version explicite |
| `uninstall(marketplace, id) -> Result<(), PluginStoreError>` | pub | Désinstalle un plugin |
| `plugin_version_for_source(source_path) -> Result<String, PluginStoreError>` | pub | Détermine la version depuis la source |
| `validate_plugin_version_segment(version) -> Result<(), String>` | pub | Valide le segment de version (alphanum + `-_+.`, pas `..` ni `.`) |
| `replace_plugin_root_atomically(...)` | priv | Remplacement atomique via tempdir + rename |
| `compare_plugin_versions(a, b) -> Ordering` | priv | Compare semver puis lexicographique |
| `remove_old_plugin_versions(marketplace, id)` | priv | Supprime les anciennes versions |

**`manifest`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `load_plugin_manifest(plugin_root) -> Option<PluginManifest>` | pub | Charge et valide le manifeste (`.ailiance_coder-plugin/plugin.json` puis `.claude-plugin/plugin.json`) |

**`marketplace`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `find_marketplace_plugin(marketplace, plugin_id) -> Result<ResolvedMarketplacePlugin, MarketplaceError>` | pub | Recherche un plugin dans une marketplace |
| `find_installable_marketplace_plugin(marketplace, plugin_id) -> Result<ResolvedMarketplacePlugin, MarketplaceError>` | pub | Idem avec vérification d'installabilité |
| `load_marketplace(root) -> Result<Marketplace, MarketplaceError>` | pub | Charge une marketplace depuis son répertoire |
| `list_marketplaces(roots) -> MarketplaceListOutcome` | pub | Liste plusieurs marketplaces |
| `validate_marketplace_root(root) -> Result<(), MarketplaceError>` | pub | Valide un répertoire de marketplace |
| `find_marketplace_manifest_path(root) -> Option<PathBuf>` | pub | Trouve le chemin du manifeste marketplace |
| `marketplace_root_dir(coder_home, name) -> PathBuf` | pub | Calcule le répertoire d'installation |
| `plugin_interface_with_marketplace_category(plugin, marketplace) -> PluginInterface` | pub | Fusionne interface plugin + catégorie marketplace |
| `list_marketplaces_with_home(coder_home, config) -> MarketplaceListOutcome` | pub | #[doc(hidden)] : liste avec home + config |

**`marketplace_add`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `add_marketplace(coder_home, request) -> Result<MarketplaceAddOutcome, MarketplaceAddError>` | pub async | Ajoute une marketplace |
| `is_local_marketplace_source(source, explicit_ref) -> Result<bool, MarketplaceAddError>` | pub | Détermine si la source est locale |
| `parse_marketplace_source(source, ref_name) -> Result<ParsedSource, MarketplaceAddError>` | pub(crate) | Parse la source marketplace |

**`marketplace_remove`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `remove_marketplace(coder_home, request) -> Result<MarketplaceRemoveOutcome, MarketplaceRemoveError>` | pub async | Retire une marketplace |

**`marketplace_upgrade`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `configured_git_marketplace_names(stack) -> Vec<String>` | pub | Retourne les noms des marketplaces Git configurées |
| `upgrade_configured_git_marketplaces(coder_home, stack, name) -> ConfiguredMarketplaceUpgradeOutcome` | pub | Met à jour tout ou un sous-ensemble de marketplaces Git |

**`remote`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fetch_remote_marketplaces(config, auth, scope) -> Result<Vec<RemoteMarketplace>, RemotePluginCatalogError>` | pub async | Récupère les marketplaces distantes |
| `fetch_and_cache_global_remote_plugin_catalog(config, auth, cache_dir) -> Result<(), RemotePluginCatalogError>` | pub async | Récupère et met en cache le catalogue global |
| `cached_global_remote_discoverable_plugins(cache_dir) -> Vec<RemoteDiscoverablePlugin>` | pub | Lit le catalogue depuis le cache disque |
| `fetch_openai_curated_remote_collection_marketplace(...) -> Result<RemoteMarketplace, ...>` | pub async | Récupère la collection curatée distante |
| `fetch_remote_installed_plugins(config, auth) -> Result<Vec<RemoteInstalledPlugin>, RemotePluginCatalogError>` | pub async | Liste les plugins installés côté distant |
| `group_remote_installed_plugins_by_marketplaces(plugins) -> Vec<RemoteMarketplace>` | pub | Groupe par marketplace |
| `fetch_remote_plugin_detail(config, auth, id, scope) -> Result<RemotePluginDetail, RemotePluginCatalogError>` | pub async | Détails d'un plugin distant |
| `fetch_remote_plugin_detail_with_download_urls(...)` | pub async | Idem avec URLs de téléchargement |
| `fetch_remote_plugin_skill_detail(config, auth, plugin_id, skill_name) -> Result<RemotePluginSkillDetail, ...>` | pub async | Contenu d'une compétence distante |
| `fetch_remote_plugin_share_context(config, auth, plugin_id) -> Result<RemotePluginShareContext, ...>` | pub async | Contexte de partage d'un plugin |
| `install_remote_plugin(config, auth, plugin_id, scope) -> Result<(), RemotePluginCatalogError>` | pub async | Installe côté serveur distant |
| `uninstall_remote_plugin(config, auth, plugin_id) -> Result<(), RemotePluginCatalogError>` | pub async | Désinstalle côté serveur distant |
| `is_valid_remote_plugin_id(id) -> bool` | pub | Valide un ID de plugin distant |
| `validate_remote_plugin_id(id) -> Result<(), String>` | pub | Valide avec message d'erreur |
| `mark_remote_plugin_cache_mutation_in_flight(...) -> RemotePluginCacheMutationGuard` | pub | Marque une mutation en cours |
| `maybe_start_remote_installed_plugin_bundle_sync(manager, config, auth) -> bool` | pub | Démarre la sync de bundles si nécessaire |
| `sync_remote_installed_plugin_bundles_once(manager, config, auth) -> RemoteInstalledPluginBundleSyncOutcome` | pub async | Exécute une sync de bundles unique |

**`remote_bundle`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `validate_remote_plugin_bundle(...) -> Result<ValidatedRemotePluginBundle, RemotePluginBundleInstallError>` | pub | Valide les paramètres du bundle |
| `download_and_install_remote_plugin_bundle(coder_home, bundle) -> Result<PluginInstallResult, ...>` | pub async | Télécharge et installe un bundle |
| `download_and_extract_remote_plugin_bundle_to_path(bundle, dest) -> Result<AbsolutePathBuf, ...>` | pub(crate) async | Extraction vers un chemin spécifique |

**`remote_legacy`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fetch_remote_plugin_status(config, auth) -> Result<Vec<RemotePluginStatusSummary>, RemotePluginFetchError>` | pub async | Récupère la liste legacy `/plugins/list` |
| `fetch_remote_featured_plugin_ids(config, auth, product) -> Result<Vec<String>, RemotePluginFetchError>` | pub async | Récupère les IDs mis en avant `/plugins/featured?platform=...` |
| `enable_remote_plugin(config, auth, plugin_id) -> Result<(), RemotePluginMutationError>` | pub async | Active un plugin côté legacy |
| `uninstall_remote_plugin(config, auth, plugin_id) -> Result<(), RemotePluginMutationError>` | pub async | Désinstalle côté legacy |

**`startup_sync`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `curated_plugins_repo_path(coder_home) -> PathBuf` | pub | Chemin `$CODER_HOME/.tmp/plugins` |
| `read_curated_plugins_sha(coder_home) -> Option<String>` | pub | Lit le SHA de la snapshot curatée |
| `sync_openai_plugins_repo(coder_home) -> Result<String, String>` | pub | Synchronise (3 transports : git → HTTP → archive) |
| `has_local_curated_plugins_snapshot(coder_home) -> bool` | pub | Vérifie la présence d'une snapshot locale |

**`startup_remote_sync`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `start_startup_remote_plugin_sync_once(manager, coder_home, config, auth)` | pub(crate) | Sync additive one-shot, guarded par marqueur fichier |

**`installed_marketplaces`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `marketplace_install_root(coder_home) -> PathBuf` | pub | Retourne `.tmp/marketplaces` |
| `installed_marketplace_roots_from_layer_stack(stack, coder_home) -> Vec<AbsolutePathBuf>` | pub | Résout les répertoires depuis la pile |
| `resolve_configured_marketplace_root(name, config, default_root) -> Option<PathBuf>` | pub | Résout le répertoire d'une marketplace configurée |

**`toggles`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `collect_plugin_enabled_candidates(edits) -> BTreeMap<String, bool>` | pub | Parse les événements TOML d'activation/désactivation |

**`discoverable`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `list_tool_suggest_discoverable_plugins(input) -> anyhow::Result<Vec<ToolSuggestDiscoverablePlugin>>` | pub async | Filtre selon l'allowlist ToolSuggest |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DEFAULT_PLUGIN_VERSION` | pub | `store` | `"local"` — version par défaut pour les plugins locaux |
| `PLUGINS_CACHE_DIR` | pub | `store` | `"plugins/cache"` — répertoire des plugins en cache |
| `PLUGINS_DATA_DIR` | pub | `store` | `"plugins/data"` — répertoire des données de plugins |
| `DEFAULT_SKILLS_DIR_NAME` | pub | `loader` | `"skills"` |
| `DEFAULT_HOOKS_CONFIG_FILE` | pub | `loader` | `"hooks/hooks.json"` |
| `DEFAULT_MCP_CONFIG_FILE` | pub | `loader` | `".mcp.json"` |
| `DEFAULT_APP_CONFIG_FILE` | pub | `loader` | `".app.json"` |
| `CONFIG_TOML_FILE` | pub | `loader` | `"config.toml"` |
| `CURATED_PLUGIN_CACHE_VERSION_SHA_PREFIX_LEN` | pub | `loader` | `8` — longueur du préfixe SHA pour les versions de cache |
| `MAX_DEFAULT_PROMPT_COUNT` | priv | `manifest` | `3` — nombre maximum de prompts par défaut |
| `MAX_DEFAULT_PROMPT_LEN` | priv | `manifest` | `128` — longueur maximale d'un prompt par défaut |
| `MARKETPLACE_MANIFEST_RELATIVE_PATHS` | priv | `marketplace` | `[".agents/plugins/marketplace.json", ".claude-plugin/marketplace.json"]` |
| `INSTALLED_MARKETPLACES_DIR` | pub | `marketplace_upgrade` / `installed_marketplaces` | `".tmp/marketplaces"` |
| `MARKETPLACE_UPGRADE_GIT_TIMEOUT` | priv | `marketplace_upgrade` | `30s` |
| `REMOTE_GLOBAL_MARKETPLACE_NAME` | pub | `remote` | `"openai-curated-remote"` |
| `REMOTE_WORKSPACE_MARKETPLACE_NAME` | pub | `remote` | `"workspace-directory"` |
| `REMOTE_WORKSPACE_SHARED_WITH_ME_MARKETPLACE_NAME` | pub | `remote` | `"workspace-shared-with-me"` |
| `REMOTE_WORKSPACE_SHARED_WITH_ME_PRIVATE_MARKETPLACE_NAME` | pub | `remote` | Idem variante privée |
| `REMOTE_WORKSPACE_SHARED_WITH_ME_UNLISTED_MARKETPLACE_NAME` | pub | `remote` | Idem variante non listée |
| `CURATED_PLUGINS_RELATIVE_DIR` | priv | `startup_sync` | `".tmp/plugins"` |
| `CURATED_PLUGINS_SHA_FILE` | priv | `startup_sync` | `".tmp/plugins.sha"` |
| `CURATED_PLUGINS_BACKUP_ARCHIVE_API_URL` | priv | `startup_sync` | `"https://chatgpt.com/backend-api/plugins/export/curated"` |
| `GITHUB_API_BASE_URL` | priv | `startup_sync` | Base URL de l'API GitHub |
| `STARTUP_REMOTE_PLUGIN_SYNC_MARKER_FILE` | priv | `startup_remote_sync` | `".tmp/app-server-remote-plugin-sync-v1"` |
| `DEFAULT_REMOTE_MARKETPLACE_NAME` | priv | `remote_legacy` | `"openai-curated"` |
| `TOOL_SUGGEST_DISCOVERABLE_PLUGIN_ALLOWLIST` | priv | `discoverable` | 28 IDs de plugins suggérables (GitHub, Notion, Slack, Gmail, etc.) |
| `TOOL_SUGGEST_DISCOVERABLE_MARKETPLACE_ALLOWLIST` | priv | `discoverable` | `["openai-bundled", "openai-curated", "openai-curated-remote"]` |

### 4.4 API publique exportée (`pub use`)

| Réexport (dans `lib.rs`) | Source |
|--------------------------|--------|
| `PluginsManager` | `manager::PluginsManager` |
| `PluginsConfigInput` | `manager::PluginsConfigInput` |
| `PluginDetail` | `manager::PluginDetail` |
| `PluginInstallRequest` | `manager::PluginInstallRequest` |
| `PluginInstallOutcome` | `manager::PluginInstallOutcome` |
| `PluginInstallError` | `manager::PluginInstallError` |
| `PluginUninstallError` | `manager::PluginUninstallError` |
| `PluginRemoteSyncError` | `manager::PluginRemoteSyncError` |
| `RemotePluginSyncResult` | `manager::RemotePluginSyncResult` |
| `ConfiguredMarketplace` | `manager::ConfiguredMarketplace` |
| `ConfiguredMarketplacePlugin` | `manager::ConfiguredMarketplacePlugin` |
| `ConfiguredMarketplaceListOutcome` | `manager::ConfiguredMarketplaceListOutcome` |
| `PluginReadRequest` | `manager::PluginReadRequest` |
| `PluginReadOutcome` | `manager::PluginReadOutcome` |
| `ToolSuggestDiscoverablePlugin` | `manager::ToolSuggestDiscoverablePlugin` (via `discoverable`) |
| `ToolSuggestPluginDiscoveryInput` | `manager::ToolSuggestPluginDiscoveryInput` |
| `PluginMarketplaceUpgradeError` | `marketplace_upgrade::ConfiguredMarketplaceUpgradeError` |
| `PluginMarketplaceUpgradeOutcome` | `marketplace_upgrade::ConfiguredMarketplaceUpgradeOutcome` |

## 5. Diagramme d'architecture (modules et relations)

```mermaid
graph TD
    LIB["lib.rs (pub use)"]

    subgraph "Orchestration"
        MGR["manager\nPluginsManager"]
    end

    subgraph "Données locales"
        STORE["store\nPluginStore"]
        LOADER["loader\nload_plugins_from_layer_stack"]
        MANIFEST["manifest\nload_plugin_manifest"]
        MKT["marketplace\nMarketplace / MarketplacePlugin"]
    end

    subgraph "Marketplaces"
        MKTADD["marketplace_add\nadd_marketplace"]
        MKTREM["marketplace_remove\nremove_marketplace"]
        MKTUPG["marketplace_upgrade\nupgrade_configured_git_marketplaces"]
        MKTINS["installed_marketplaces\nresolve_configured_marketplace_root"]
    end

    subgraph "Synchronisation distante"
        REMOTE["remote\nfetch_remote_marketplaces"]
        RBUNDLE["remote_bundle\ndownload_and_install_remote_plugin_bundle"]
        RLEG["remote_legacy\nfetch_remote_plugin_status"]
        STARTSYNC["startup_sync\nsync_openai_plugins_repo"]
        STARTRSYNC["startup_remote_sync\nstart_startup_remote_plugin_sync_once"]
    end

    subgraph "Utilitaires"
        DISC["discoverable\nlist_tool_suggest_discoverable_plugins"]
        TOG["toggles\ncollect_plugin_enabled_candidates"]
    end

    LIB --> MGR
    MGR --> STORE
    MGR --> LOADER
    MGR --> MKT
    MGR --> MKTADD
    MGR --> MKTREM
    MGR --> MKTUPG
    MGR --> REMOTE
    MGR --> STARTSYNC
    MGR --> STARTRSYNC
    MGR --> DISC
    LOADER --> MANIFEST
    LOADER --> STORE
    REMOTE --> RBUNDLE
    MKTUPG --> MKTINS
    MKTADD --> MKTINS
```

## 6. Diagramme de flux (installation d'un plugin)

```mermaid
flowchart LR
    A["Appel install_plugin_with_remote_sync"] --> B{"Plugin distant ?"}
    B -- "oui" --> C["sync_plugins_from_remote\nAPI distante"]
    B -- "non" --> D["load_marketplace\nmarketplace locale / Git"]
    C --> D
    D --> E["find_installable_marketplace_plugin\nvérification politique"]
    E --> F{"Source Git ?"}
    F -- "oui" --> G["materialize_marketplace_plugin_source\ngit clone → tempdir"]
    F -- "non" --> H["chemin local direct"]
    G --> I["PluginStore::install_with_version\nstaging → rename atomique"]
    H --> I
    I --> J["load_plugin_manifest\nplugin.json validé"]
    J --> K["clear_cache\nRwLock invalidé"]
    K --> L["PluginInstallOutcome"]
```

## 7. Diagramme de séquence (synchronisation curatée au démarrage)

```mermaid
sequenceDiagram
    participant Manager as "PluginsManager"
    participant StartupSync as "startup_sync"
    participant Git as "git clone"
    participant HTTP as "GitHub HTTP zipball"
    participant Archive as "chatgpt.com export"
    participant Store as "PluginStore"

    Manager ->> StartupSync: sync_openai_plugins_repo(coder_home)
    StartupSync ->> Git: clone github.com/openai/plugins (timeout 30s)
    alt git réussit
        Git -->> StartupSync: snapshot + SHA
    else git échoue
        StartupSync ->> HTTP: GET api.github.com/repos/openai/plugins/zipball (timeout 30s)
        alt HTTP réussit
            HTTP -->> StartupSync: archive ZIP + SHA
        else HTTP échoue
            StartupSync ->> Archive: GET chatgpt.com/backend-api/plugins/export/curated (timeout 30s)
            Archive -->> StartupSync: archive de secours
        end
    end
    StartupSync ->> Store: écriture dans .tmp/plugins + .tmp/plugins.sha
    StartupSync -->> Manager: Ok(sha)
    Manager ->> Manager: maybe_start_non_curated_plugin_cache_refresh
```

## 8. Points d'attention

**Cache multi-niveaux fragile** : `PluginsManager` maintient plusieurs `RwLock<Option<...>>` indépendants (config TOML versionné, plugins distants installés, catalogue global, IDs mis en avant). `clear_cache()` les invalide tous, mais les workers de fond peuvent réécrire après invalidation. La cohérence n'est pas transactionnelle.

**Déduplication des workers de fond** : les méthodes `maybe_start_*` utilisent des états `in_flight` / `requested` pour éviter les tâches dupliquées, mais le mécanisme est distinct pour chaque type de tâche. Un redémarrage partiel (ex. `maybe_start_remote_installed_plugins_cache_refresh` appelé deux fois en rafale) peut déclencher une deuxième requête si la première est déjà terminée entre les deux appels.

**Atomicité des installations** : `replace_plugin_root_atomically()` passe par un tempdir puis `rename()`. Si le process est tué pendant le `rename`, le tempdir peut persister sous `plugins/cache/`. Aucun mécanisme de nettoyage des répertoires orphelins n'est visible au niveau de cette crate.

**Transport de repli (startup_sync)** : la chaîne git → HTTP → archive est séquentielle avec timeout 30 s chacun. Si les trois transports échouent, la snapshot curatée n'est pas mise à jour, mais le chargement continue avec l'ancienne snapshot. Aucune erreur n'est propagée aux couches supérieures.

**Marqueur de sync démarrage** : `.tmp/app-server-remote-plugin-sync-v1` garantit que la sync additive legacy n'est exécutée qu'une fois par installation. Si le marqueur est corrompu ou absent, la sync est rejouée, ce qui peut dupliquer des plugins dans la config.

**Limites de bundles** : 50 MiB en téléchargement, 250 MiB extrait, HTTPS uniquement (sauf loopback en debug avec variable d'environnement). Pour les bundles `openai-curated-remote`, le `plugin.json` est écrasé avec la version backend et `.app.json` est remplacé par `app_manifest` — comportement silencieux à risque de régression si le format évolue.

**MCP normalization** : les chemins `cwd` relatifs sont résolus vers absolus depuis la racine du plugin ; `callbackPort` OAuth est strippé ; `clientId` est renommé `client_id`. Les types de transport inconnus produisent un avertissement, pas une erreur.

**Nom de marketplace sensible à la casse** : `remove_marketplace` rejette un nom si la casse ne correspond pas exactement à la config, contrairement à ce qu'on pourrait attendre d'une CLI.

**Dette** : les modules `checkout.rs`, `local_paths.rs` et `plugin_bundle_archive.rs` sont privés sans exposition publique directe — leur surface exacte n'est accessible qu'en interne. Les tests (`tests.rs`, `test_support.rs`) couvrent les cas principaux mais la couverture des chemins d'erreur réseau n'est pas exhaustive.
