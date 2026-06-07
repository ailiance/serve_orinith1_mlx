# coder-config

> Crate de configuration de l'application Coder : chargement, fusion et
> validation des couches de configuration (fichiers TOML multi-niveaux,
> préférences MDM, cloud config enterprise, config de thread distante) ;
> expose `ConfigToml`, `ConfigLayerStack`, `ConfigRequirements`, les types
> MCP, hooks, permissions, compétences, modèles et contraintes.

| | |
|---|---|
| **Couche** | 8 |
| **Type** | lib + exemple (`generate-proto`) |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-config` est la crate qui :

1. **Définit le schéma** de `config.toml` via `ConfigToml` (≈ 100 champs TOML
   documentés, schemars + serde).
2. **Charge et fusionne** les couches de configuration selon une priorité
   strictement ordonnée (admin MDM > système > cloud > utilisateur > profil >
   cwd > tree > repo > runtime).
3. **Applique les contraintes** administrateur (`ConfigRequirements`) issues des
   couches système/cloud/MDM : mode sandbox, politique d'exécution, accès
   réseau, accès FS, hooks managés, etc.
4. **Expose les types opérationnels** utilisés par tout le workspace : types de
   configuration MCP (`McpServerConfig`, `McpServerTransportConfig`, …), hooks
   (`HooksToml`, `HookHandlerConfig`, `MatcherGroup`), profils de permissions
   (`PermissionsToml`, `PermissionProfileToml`), skills (`SkillsConfig`,
   `BundledSkillsConfig`), thread config distante (`ThreadConfigLoader`,
   `SessionThreadConfig`).
5. **Génère et valide** les schémas JSON (`schema.rs`) et diagnostics de parse
   (`diagnostics.rs`) avec localisation ligne/colonne dans les fichiers source.

**Ce que la crate ne fait PAS** :

- Elle ne stocke pas d'état de session ou de thread en base de données.
- Elle n'effectue pas d'appels réseau (sauf la config de thread distante via
  `RemoteThreadConfigLoader` et le cloud config bundle via `CloudConfigBundleLoader`).
- Elle ne définit pas le protocole SQ/EQ (délégué à `coder-protocol`).

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-app-server-protocol` — `ConfigLayerSource`, `ConfigLayer`,
    `ConfigLayerMetadata`, `SandboxSettings`.
  - `coder-execpolicy` — politique d'exécution de commandes dans les règles de
    requirements.
  - `coder-features` — `FeaturesToml` (feature flags centralisés).
  - `coder-file-system` — `ExecutorFileSystem` utilisé par le loader.
  - `coder-git-utils` — `resolve_root_git_project_for_trust` (résolution de la
    racine Git pour les décisions de confiance).
  - `coder-model-provider-info` — `ModelProviderInfo` (fournisseurs de modèles
    personnalisés dans `ConfigToml::model_providers`).
  - `coder-network-proxy` — types de proxy réseau dans `permissions_toml`.
  - `coder-protocol` — `config_types::*`, `permissions::*`,
    `protocol::AskForApproval`, `models::PermissionProfile`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf` omniprésent.
  - `coder-utils-path` — `normalize_for_path_comparison` (trust map).
- **Dépendances externes notables** :
  - `tonic-prost` + `tonic` — sérialisation Protobuf pour la config de thread
    distante (grpc, `thread_config/proto/`).
  - `anyhow` — propagation d'erreurs dans le loader.
  - `base64` — encodage utilisé dans les couches cloud config.
  - `dunce` — normalisation de chemins portables.
  - `futures` — combinateurs async dans le loader.
  - `indexmap` — maps ordonnées (feature `serde`).
  - `multimap` — tables à clés multiples.
  - `schemars` — génération de schémas JSON.
  - `serde_ignored` — détection de champs inconnus en mode strict.
  - `serde_path_to_error` — localisation des erreurs de désérialisation.
  - `sha2` — empreinte de contenu TOML (`fingerprint.rs`).
  - `toml` + `toml_edit` — désérialisation + édition en place (MCP, plugins,
    marketplaces).
  - `wildmatch` — matching de patterns dans les règles d'exec policy.
  - `gethostname` / `dns-lookup` (unix) — `host_name()`.
  - `core-foundation` (macOS) — lecture des préférences MDM.
  - `winapi-util` + `windows-sys` (Windows) — résolution de `%ProgramData%` et
    du bureau privé.
- **Crates dépendantes** : `coder-core`, `coder-cli`, `coder-tui`,
  `coder-app-server`, `coder-app-server-client`, `coder-app-server-transport`,
  `coder-hooks`, `coder-exec`, `coder-cloud-config`, `coder-mcp-server`,
  `coder-mcp`, `coder-core-api`, `coder-login`, `coder-plugin`,
  `coder-rmcp-client`, `coder-core-skills`, `coder-message-history`,
  `coder-core-plugins` (~18 crates).

## 3. Structure interne (modules)

| Module | Visibilité pub | Responsabilité |
|--------|---------------|----------------|
| `lib.rs` | — | Déclarations et réexports. `CONFIG_TOML_FILE = "config.toml"`. |
| `config_toml` | **pub** | `ConfigToml` (struct principale) + types imbriqués : `AgentsToml`, `AgentRoleToml`, `AutoReviewToml`, `ConfigLockfileToml`, `DebugToml`, `DebugConfigLockToml`, `ForcedChatgptWorkspaceIds`, `GhostSnapshotToml`, `ProjectConfig`, `RealtimeAudioConfig`, `RealtimeToml`, `RealtimeConfig`, `RealtimeAudioToml`, `RealtimeWsMode`, `RealtimeTransport`, `RealtimeWsVersion` (réexport), `RealtimeVoice` (réexport), `ThreadStoreToml`, `ToolsToml`, `ExperimentalRequestUserInput`. Méthodes : `derive_permission_profile` (async), `get_active_project`, `validate_reserved_model_provider_ids`, `validate_model_providers`, `validate_oss_provider`. |
| `types` | **pub** | Types de config effectifs après application des défauts : `AnalyticsConfigToml`, `AppsConfigToml`, `AppsDefaultConfig`, `AppConfig`, `AppToolConfig`, `AppToolsConfig`, `AuthCredentialsStoreMode`, `ExternalConfigMigrationPrompts`, `FeedbackConfigToml`, `History`, `HistoryPersistence`, `MarketplaceConfig`, `MarketplaceSourceType`, `MemoriesToml`, `MemoriesConfig`, `ModelAvailabilityNuxConfig`, `Notice`, `NotificationCondition`, `NotificationMethod`, `Notifications`, `OAuthCredentialsStoreMode`, `OtelConfigToml`, `OtelConfig`, `OtelExporterKind`, `OtelHttpProtocol`, `OtelTlsConfig`, `PluginConfig`, `PluginMcpServerConfig`, `SandboxWorkspaceWrite`, `SessionPickerViewMode`, `ShellEnvironmentPolicyToml`, `ToolSuggestConfig`, `ToolSuggestDiscoverable`, `ToolSuggestDiscoverableType`, `ToolSuggestDisabledTool`, `Tui`, `TuiNotificationSettings`, `TuiPetAnchor`, `UriBasedFileOpener`, `WindowsToml`, `WindowsSandboxModeToml`. Réexporte aussi depuis `tui_keymap` : `TuiKeymap` et sous-keymaps, `KeybindingSpec`, `KeybindingsSpec`, `MAX_FUNCTION_KEY`. Constantes : `DEFAULT_OTEL_ENVIRONMENT`, `DEFAULT_MEMORIES_*`, `DEFAULT_TERMINAL_RESIZE_REFLOW_FALLBACK_MAX_ROWS`. |
| `loader` | **pub** | Chargement multi-couches : `load_config_layers_state`, résolution de trust Git, détection de projet local, ordonnancement des couches, validation stricte. Sous-modules : `layer_io` (I/O fichiers), `macos` (MDM), `tests`. |
| `state` | privé (`pub use`) | `ConfigLayerEntry`, `ConfigLayerStack`, `ConfigLayerStackOrdering`, `ConfigLoadOptions`, `LoaderOverrides`. Fusion TOML, calcul d'empreinte, gestion du dossier de hooks. |
| `permissions_toml` | **pub** | `PermissionsToml`, `PermissionProfileToml`, `PermissionProfileResolutionError`, `WorkspaceRootsToml`, `FilesystemPermissionsToml`, `FilesystemPermissionToml`, `NetworkToml`, `NetworkMitmToml`, `NetworkMitmHookToml`, `NetworkMitmActionToml`, `NetworkMitmInjectedHeaderToml`, `NetworkDomainPermissionsToml`, `NetworkDomainPermissionToml`, `NetworkUnixSocketPermissionsToml`, `NetworkUnixSocketPermissionToml`. `overlay_network_domain_permissions`. |
| `config_requirements` | privé (`pub use`) | `ConfigRequirements`, `ConfigRequirementsToml`, `ConfigRequirementsWithSources`, `ConstrainedWithSource`, `Sourced`, `RequirementSource`, `SandboxModeRequirement`, `ResidencyRequirement`, `FilesystemConstraints`, `FilesystemDenyReadPattern`, `NetworkConstraints`, `NetworkRequirementsToml`, `WebSearchModeRequirement`, `McpServerIdentity`, `McpServerRequirement`, `AppsRequirementsToml`, `AppRequirementToml`, `AppToolRequirementToml`, `AppToolsRequirementsToml`, `FeatureRequirementsToml`, `ComputerUseRequirementsToml`, `WindowsRequirementsToml`, `RemoteSandboxConfigToml`, `PluginRequirementsToml`. `sandbox_mode_requirement_for_permission_profile`. |
| `requirements_layers` | privé (`pub use`) | `RequirementsLayerEntry`, `compose_requirements`. Sous-modules : `layer`, `stack`, `hooks`, `permissions`, `rules`. |
| `cloud_config_bundle` | privé (`pub use`) | `CloudConfigBundle`, `CloudConfigTomlBundle`, `CloudRequirementsTomlBundle`, `CloudRequirementsFragment`, `CloudConfigBundleLayers`, `CloudConfigBundleLoader`, `CloudConfigBundleLoadError`, `CloudConfigBundleLoadErrorCode`. |
| `cloud_config_layers` | privé (`pub use`) | `CloudConfigFragment`, `CloudConfigFragmentSource`, `CloudConfigLayerError`, `cloud_config_layers_from_fragments`. |
| `thread_config` | privé (`pub use`) | `ThreadConfigLoader` (trait async), `ThreadConfigContext`, `SessionThreadConfig`, `UserThreadConfig`, `ThreadConfigSource`, `ThreadConfigLoadError`, `ThreadConfigLoadErrorCode`, `RemoteThreadConfigLoader`, `NoopThreadConfigLoader`, `StaticThreadConfigLoader`. Sous-module `remote` (gRPC tonic). |
| `mcp_types` | privé (`pub use`) | `McpServerConfig`, `RawMcpServerConfig`, `McpServerTransportConfig`, `McpServerEnvVar`, `McpServerOAuthConfig`, `McpServerToolConfig`, `McpServerDisabledReason`, `AppToolApproval`, `DEFAULT_MCP_SERVER_ENVIRONMENT_ID`. |
| `mcp_edit` | privé (`pub use`) | `ConfigEditsBuilder` (édition in-place de config.toml via `toml_edit`), `load_global_mcp_servers`. |
| `hook_config` | privé (`pub use`) | `HooksFile`, `HooksToml`, `HookStateToml`, `HookEventsToml`, `MatcherGroup`, `HookHandlerConfig`, `ManagedHooksRequirementsToml`. |
| `skills_config` | privé (`pub use`) | `SkillConfig`, `SkillsConfig`, `BundledSkillsConfig`. |
| `diagnostics` | privé (`pub use`) | `ConfigError`, `ConfigLoadError`, `TextPosition`, `TextRange`, `config_error_from_toml`, `config_error_from_typed_toml`, `first_layer_config_error`, `first_layer_config_error_from_entries`, `format_config_error`, `format_config_error_with_source`, `io_error_from_config_error`. |
| `constraint` | privé (`pub use`) | `Constrained<T>`, `ConstraintError`, `ConstraintResult<T>`. |
| `profile_toml` | **pub** | `ConfigProfile`, `ProfileTui`. |
| `schema` | **pub** | Fonctions de génération de schémas JSON pour `mcp_servers` et `features`. |
| `test_support` | **pub** | Helpers de test : constructeurs de couches, chemins temporaires. |
| `tui_keymap` | privé (`pub use`) | `TuiKeymap` + sous-keymaps (`TuiGlobalKeymap`, `TuiChatKeymap`, `TuiComposerKeymap`, `TuiEditorKeymap`, `TuiApprovalKeymap`, `TuiListKeymap`, `TuiPagerKeymap`, `TuiVimNormalKeymap`, `TuiVimOperatorKeymap`). `KeybindingSpec`, `KeybindingsSpec`, `MAX_FUNCTION_KEY`. |
| `overrides` | privé (`pub use`) | `build_cli_overrides_layer`. |
| `merge` | privé (`pub use`) | `merge_toml_values` (fusion TOML avec sémantique de patch). |
| `fingerprint` | privé (`pub use`) | `version_for_toml` (SHA-256 de la sérialisation JSON-canonique). |
| `host_name` | privé (`pub use`) | `host_name()` (hostname réseau FQDN). |
| `key_aliases` | privé | `normalized_with_key_aliases` (normalisation rétro-compatible des clés TOML). |
| `strict_config` | privé (`pub use`) | `config_error_from_ignored_toml_fields`. |
| `config_layer_source` | privé (`pub use`) | `format_config_layer_source`. |
| `project_root_markers` | privé (`pub use`) | `default_project_root_markers`, `project_root_markers_from_config`. |
| `marketplace_edit` | privé (`pub use`) | `record_user_marketplace`, `remove_user_marketplace`, `remove_user_marketplace_config`, `MarketplaceConfigUpdate`, `RemoveMarketplaceConfigOutcome`. |
| `plugin_edit` | privé (`pub use`) | `apply_user_plugin_config_edits`, `clear_user_plugin`, `set_user_plugin_enabled`, `PluginConfigEdit`. |
| `requirements_exec_policy` | privé (`pub use`) | `RequirementsExecPolicy`, `RequirementsExecPolicyToml`, `RequirementsExecPolicyDecisionToml`, `RequirementsExecPolicyPatternTokenToml`, `RequirementsExecPolicyPrefixRuleToml`, `RequirementsExecPolicyParseError`. |
| `thread_config/proto/` | privé (prost) | Fichier généré `coder.thread_config.v1.rs` (messages Protobuf). |

## 4. Inventaire complet (pub + privé — sélection)

### 4.1 Struct `ConfigToml` — champs clés

`ConfigToml` est la struct principale (~100 champs) désérialisée depuis
`config.toml`. Champs notables :

| Champ | Type | Rôle |
|-------|------|------|
| `model` | `Option<String>` | Modèle par défaut. |
| `approval_policy` | `Option<AskForApproval>` | Politique d'approbation globale. |
| `sandbox_mode` | `Option<SandboxMode>` | Mode sandbox (`read-only`, `workspace-write`, `danger-full-access`). |
| `sandbox_workspace_write` | `Option<SandboxWorkspaceWrite>` | Racines inscriptibles + accès réseau + tmpdir. |
| `default_permissions` | `Option<String>` | Profil de permissions par défaut. |
| `permissions` | `Option<PermissionsToml>` | Profils de permissions nommés. |
| `mcp_servers` | `HashMap<String, McpServerConfig>` | Serveurs MCP. |
| `model_providers` | `HashMap<String, ModelProviderInfo>` | Fournisseurs de modèles personnalisés. |
| `hooks` | `Option<HooksToml>` | Hooks de cycle de vie inline. |
| `plugins` | `HashMap<String, PluginConfig>` | Configuration des plugins. |
| `agents` | `Option<AgentsToml>` | Paramètres multi-agents (max_threads, rôles). |
| `memories` | `Option<MemoriesToml>` | Sous-système de mémoires. |
| `skills` | `Option<SkillsConfig>` | Compétences utilisateur. |
| `tui` | `Option<Tui>` | Paramètres TUI (animations, keymaps, thème, pet). |
| `otel` | `Option<OtelConfigToml>` | Observabilité OpenTelemetry. |
| `features` | `Option<FeaturesToml>` | Feature flags centralisés. |
| `projects` | `Option<HashMap<String, ProjectConfig>>` | Trust map par chemin de projet. |
| `profiles` | `HashMap<String, ConfigProfile>` | Profils nommés. |
| `profile` | `Option<String>` | Profil actif. |
| `history` | `Option<History>` | Paramètres de l'historique (`history.jsonl`). |
| `sqlite_home` | `Option<AbsolutePathBuf>` | Répertoire de la base SQLite. |
| `log_dir` | `Option<AbsolutePathBuf>` | Répertoire des logs. |
| `debug` | `Option<DebugToml>` | Config lockfile (debug/replay). |

### 4.2 Couches de configuration et leur ordre

| Priorité | Source | Description |
|----------|--------|-------------|
| 0 (plus haute) | **admin** (macOS MDM) | Préférences managées macOS (`core-foundation`). |
| 1 | **système** | `/etc/coder/config.toml` (Unix) ou `%ProgramData%\OpenAI\Coder\config.toml` (Windows). |
| 2 | **cloud** | Enterprise-managed cloud config bundle (`CloudConfigFragment`). |
| 3 | **utilisateur** | `$AILIANCE_CODER_HOME/config.toml`. |
| 4 | **profil** | `$AILIANCE_CODER_HOME/<name>.config.toml` si `profile` défini. |
| 5 | **cwd** | `$PWD/config.toml` (désactivé si répertoire non fiable). |
| 6 | **tree** | `.ailiance_coder/config.toml` dans les dossiers parents jusqu'à la racine. |
| 7 | **repo** | `$(git rev-parse --show-toplevel)/.ailiance_coder/config.toml`. |
| 8 (plus basse) | **runtime** | Flags CLI (`--config`), sélecteur de modèle en UI. |

La liste noire `PROJECT_LOCAL_CONFIG_DENYLIST` empêche les couches projet/repo
de modifier : `openai_base_url`, `chatgpt_base_url`, `model_provider`,
`model_providers`, `notify`, `profile`, `profiles`, `otel`, etc.

### 4.3 Fonctions publiques clés

| Signature | Module | Rôle |
|-----------|--------|------|
| `load_config_layers_state(fs, coder_home, cwd, cli_overrides, options, thread_config_loader, …) -> ConfigLayerStack` | `loader` | Charge toutes les couches de config et les fusionne. |
| `load_requirements_toml(fs, coder_home, …) -> ConfigRequirementsToml` | `loader` | Charge uniquement les couches de requirements (admin, système, cloud) sans la config complète. |
| `project_trust_key(path) -> String` | `loader` | Normalise un chemin absolu en clé de trust map (pour `ConfigToml::projects`). |
| `resolve_relative_paths_in_config_toml(config, base_dir) -> ConfigToml` | `loader` | Résout les chemins relatifs dans une `ConfigToml` (sqlite_home, log_dir, etc.) par rapport à `base_dir`. |
| `ConfigToml::derive_permission_profile(sandbox_mode_override, windows_sandbox_level, active_project, constraint) -> PermissionProfile` | `config_toml` | Dérive le profil de permissions effectif depuis la config (méthode `async`). |
| `validate_reserved_model_provider_ids(model_providers) -> Result<(), String>` | `config_toml` | Vérifie qu'aucun ID de fournisseur ne chevauche les IDs réservés (`amazon-bedrock`, `openai`, `ollama`, `lmstudio`). |
| `ConfigToml::get_active_project(resolved_cwd, repo_root) -> Option<ProjectConfig>` | `config_toml` | Résout le projet actif depuis la trust map. |
| `validate_model_providers(model_providers) -> Result<(), String>` | `config_toml` | Valide les fournisseurs de modèles personnalisés (IDs réservés, AWS, nom vide). |
| `validate_oss_provider(provider: &str) -> io::Result<()>` | `config_toml` | Vérifie que le fournisseur OSS est `lmstudio` ou `ollama`. |
| `compose_requirements(layers) -> ConfigRequirements` | `requirements_layers` | Compose les couches de requirements par fusion TOML + traitement spécialisé (hooks, règles, deny-read). |
| `sandbox_mode_requirement_for_permission_profile(profile) -> SandboxModeRequirement` | `config_requirements` | Calcule le mode sandbox requis par un profil de permissions. |
| `ConfigEditsBuilder::new(coder_home) -> Self` | `mcp_edit` | Construit un éditeur in-place de `config.toml`. |
| `ConfigEditsBuilder::replace_mcp_servers(servers) -> Self` | `mcp_edit` | Remplace les serveurs MCP dans la config. |
| `ConfigEditsBuilder::apply(self) -> io::Result<()>` | `mcp_edit` | Applique les éditions dans le fichier TOML en préservant le formatage. |
| `load_global_mcp_servers(coder_home) -> io::Result<BTreeMap<String, McpServerConfig>>` | `mcp_edit` | Charge les serveurs MCP depuis `config.toml`. |
| `build_cli_overrides_layer(cli_overrides) -> TomlValue` | `overrides` | Construit une couche TOML depuis les flags CLI `--config key=value`. |
| `merge_toml_values(base, overlay) -> TomlValue` | `merge` | Fusionne deux valeurs TOML (patch sémantique : tables mergées, scalaires remplacés). |
| `version_for_toml(config) -> String` | `fingerprint` | SHA-256 de la sérialisation JSON canonique d'un `TomlValue`. |
| `host_name() -> String` | `host_name` | Résout le FQDN de la machine (UNIX DNS + macOS fallback). |
| `overlay_network_domain_permissions(base, overlay) -> NetworkDomainPermissionsToml` | `permissions_toml` | Fusionne deux politiques de domaines réseau. |
| `record_user_marketplace(coder_home, name, config) -> io::Result<()>` | `marketplace_edit` | Enregistre/met à jour un marketplace dans `config.toml`. |
| `apply_user_plugin_config_edits(coder_home, edits) -> io::Result<()>` | `plugin_edit` | Applique des éditions de config plugin. |
| `format_config_error(error, source_content) -> String` | `diagnostics` | Formate une erreur de config avec contexte (ligne surlignée). |

### 4.4 Constantes / statiques

| Symbole | Module | Valeur / Rôle |
|---------|--------|---------------|
| `CONFIG_TOML_FILE` | `lib` | `"config.toml"` |
| `DEFAULT_PROJECT_DOC_MAX_BYTES` | `config_toml` | `32 * 1024` (taille max AGENTS.md) |
| `DEFAULT_MCP_SERVER_ENVIRONMENT_ID` | `mcp_types` | `"local"` |
| `DEFAULT_OTEL_ENVIRONMENT` | `types` | `"dev"` |
| `DEFAULT_MEMORIES_MAX_ROLLOUTS_PER_STARTUP` | `types` | `2` |
| `DEFAULT_MEMORIES_MAX_ROLLOUT_AGE_DAYS` | `types` | `10` |
| `DEFAULT_MEMORIES_MIN_ROLLOUT_IDLE_HOURS` | `types` | `6` |
| `DEFAULT_MEMORIES_MIN_RATE_LIMIT_REMAINING_PERCENT` | `types` | `25` |
| `DEFAULT_MEMORIES_MAX_RAW_MEMORIES_FOR_CONSOLIDATION` | `types` | `256` |
| `DEFAULT_MEMORIES_MAX_UNUSED_DAYS` | `types` | `30` |
| `DEFAULT_TERMINAL_RESIZE_REFLOW_FALLBACK_MAX_ROWS` | `types` | `1_000` |
| `SYSTEM_CONFIG_TOML_FILE_UNIX` | `loader` | `"/etc/coder/config.toml"` |
| `PROJECT_LOCAL_CONFIG_DENYLIST` | `loader` | Liste des clés interdites aux couches projet |
| `RESERVED_MODEL_PROVIDER_IDS` | `config_toml` | `["amazon-bedrock", "openai", "ollama", "lmstudio"]` — **privé** (`const`, non réexporté) |

### 4.5 Réexports publics notables (`pub use`)

La crate réexporte directement à sa racine (en plus des symboles de ses propres modules) :

| Réexport | Source |
|----------|--------|
| `ProfileV2Name`, `ProfileV2NameParseError` | `coder-protocol::config_types` |
| `ConfigLayerSource` | `coder-app-server-protocol` |
| `AbsolutePathBuf` | `coder-utils-absolute-path` |
| `TomlValue` | `toml::Value` |

### 4.7 Trait `ThreadConfigLoader`

```rust
#[async_trait]
pub trait ThreadConfigLoader: Send + Sync {
    async fn load(
        &self,
        context: ThreadConfigContext,
    ) -> Result<Vec<ThreadConfigSource>, ThreadConfigLoadError>;

    async fn load_config_layers(
        &self,
        context: ThreadConfigContext,
    ) -> Result<Vec<ConfigLayerEntry>, ThreadConfigLoadError>;
}
```

Implémentations fournies : `NoopThreadConfigLoader`, `StaticThreadConfigLoader`
(tests), `RemoteThreadConfigLoader` (gRPC via tonic).

### 4.8 `Constrained<T>` — type générique de contrainte

```rust
pub struct Constrained<T> {
    value: T,
    validators: Vec<Box<dyn Fn(&T) -> ConstraintResult<()> + Send + Sync>>,
}
```

Méthodes : `new`, `allow_any`, `allow_only`, `allow_any_from_default`,
`get`, `value`, `can_set`, `add_validator`, `set`, `normalized`.
Utilisé pour exprimer les contraintes admin sur les permissions, le sandbox,
les exécuteurs, etc.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_config"]
        LIB["lib.rs\n(réexports)"]

        subgraph schema_toml["Schéma TOML"]
            CT["config_toml.rs\nConfigToml\nAgentsToml · ProjectConfig\nRealtimeToml · ToolsToml"]
            TYPES["types.rs\nTui · MemoriesToml · OtelConfigToml\nHistory · PluginConfig · Notice"]
            PROFILE["profile_toml.rs\nConfigProfile · ProfileTui"]
        end

        subgraph loading["Chargement"]
            LOADER["loader/mod.rs\nload_config_layers_state\nload_requirements_toml\nproject_trust_key"]
            LAYER_IO["loader/layer_io.rs\nLoadedConfigLayers\nI/O fichiers"]
            MACOS["loader/macos.rs\nMDM preferences macOS"]
            STATE["state.rs\nConfigLayerStack\nConfigLayerEntry\nConfigLoadOptions · LoaderOverrides"]
        end

        subgraph constraints["Contraintes"]
            REQS["config_requirements.rs\nConfigRequirements\nConfigRequirementsToml\nFilesystemConstraints\nNetworkConstraints"]
            REQ_LAYERS["requirements_layers/\ncompose_requirements\nRequirementsLayerEntry"]
            CONSTRAINED["constraint.rs\nConstrained[T]\nConstraintError"]
        end

        subgraph mcp_sub["MCP"]
            MCP_T["mcp_types.rs\nMcpServerConfig\nMcpServerTransportConfig\nAppToolApproval"]
            MCP_E["mcp_edit.rs\nConfigEditsBuilder\nload_global_mcp_servers"]
        end

        subgraph hooks_sub["Hooks"]
            HOOKS["hook_config.rs\nHooksToml · HookEventsToml\nMatcherGroup · HookHandlerConfig"]
        end

        subgraph perms_sub["Permissions TOML"]
            PERMS["permissions_toml.rs\nPermissionsToml\nPermissionProfileToml\nNetworkMitmToml"]
        end

        subgraph thread_cfg["Thread config"]
            TC["thread_config.rs\nThreadConfigLoader (trait)\nRemoteThreadConfigLoader\nSessionThreadConfig"]
        end

        subgraph cloud["Cloud config"]
            CCB["cloud_config_bundle.rs\nCloudConfigBundle\nCloudConfigBundleLoader"]
            CCL["cloud_config_layers.rs\nCloudConfigFragment\ncloud_config_layers_from_fragments"]
        end

        subgraph aux["Auxiliaires"]
            DIAG["diagnostics.rs\nConfigError · ConfigLoadError\nTextPosition · TextRange"]
            MERGE["merge.rs\nmerge_toml_values"]
            FP["fingerprint.rs\nversion_for_toml"]
            SKILLS["skills_config.rs\nSkillsConfig · BundledSkillsConfig"]
            SCHEMA["schema.rs\nschémas JSON"]
        end
    end

    LIB --> schema_toml & loading & constraints & mcp_sub & hooks_sub & perms_sub & thread_cfg & cloud & aux

    LOADER --> STATE & LAYER_IO & MACOS
    LOADER --> CCB & TC & REQS
    CT --> TYPES & PROFILE
    REQ_LAYERS --> REQS
    CONSTRAINED --> REQS

    crate -.->|"AbsolutePathBuf"| APB["coder-utils-absolute-path"]
    crate -.->|"PermissionProfile"| PROT["coder-protocol"]
    crate -.->|"ExecutorFileSystem"| FS["coder-file-system"]
    crate -.->|"FeaturesToml"| FEAT["coder-features"]
    crate -.->|"ModelProviderInfo"| MPI["coder-model-provider-info"]
    crate -.->|"grpc thread config"| TONIC["tonic + prost"]
```

## 6. Diagramme de flux (chargement d'une stack de config)

```mermaid
flowchart TD
    A["load_config_layers_state(fs, coder_home, cwd, cli_overrides, options)"]
    A --> B["Chargement couche admin\n(macOS MDM via core-foundation)"]
    B --> C["Chargement couche système\n/etc/coder/config.toml"]
    C --> D["Chargement cloud config bundle\n(CloudConfigBundleLoader::load_layers)"]
    D --> E["Chargement config utilisateur\nAILIANCE_CODER_HOME/config.toml"]
    E --> F{"Profil sélectionné ?"}
    F -->|oui| G["Chargement couche profil\nAILIANCE_CODER_HOME/name.config.toml"]
    F -->|non| H["—"]
    G --> H
    H --> I{"cwd fourni ?"}
    I -->|oui| J["Résolution trust Git\nresolve_root_git_project_for_trust"]
    J --> K{"Répertoire fiable ?"}
    K -->|oui| L["Chargement couches cwd + tree + repo\n.ailiance_coder/config.toml"]
    K -->|non| M["Couches chargées mais disabled_reason mis"]
    I -->|non| N["—"]
    L --> O["Chargement config thread distante\n(ThreadConfigLoader::load_config_layers)"]
    M --> O
    N --> O
    O --> P["Ajout couche runtime\n(build_cli_overrides_layer)"]
    P --> Q["merge_toml_values en ordre de priorité"]
    Q --> R["ConfigLayerStack\n(stack finale)"]
    R --> S["Désérialisation vers ConfigToml\n(strict ou permissif)"]
    S --> T["compose_requirements\n(config admin + system + cloud)"]
    T --> U["ConfigRequirements\n(contraintes admin effectives)"]
```

## 7. Diagramme de séquence (résolution du profil de permissions)

```mermaid
sequenceDiagram
    participant Caller as "coder-app-server ou coder-core"
    participant CT as "ConfigToml"
    participant CL as "ConfigLayerStack"
    participant REQ as "ConfigRequirements"
    participant PP as "PermissionProfile"

    Caller->>CL: load_config_layers_state(fs, coder_home, cwd, ...)
    CL-->>Caller: ConfigLayerStack

    Caller->>CL: to_config_toml()
    CL-->>Caller: ConfigToml

    Caller->>REQ: compose_requirements(requirement_layers)
    REQ-->>Caller: ConfigRequirements

    Caller->>CT: derive_permission_profile(sandbox_mode_override, windows_level, active_project, constraint)
    CT->>CT: resolve sandbox_mode (override > config > project trust)
    CT->>CT: map SandboxMode -> PermissionProfile base
    alt "ConfigRequirements contraint le profil"
        CT->>REQ: constraint.can_set(permission_profile)?
        REQ-->>CT: Err(ConstraintError)
        CT->>CT: fallback vers PermissionProfile::read_only()
    else "Pas de contrainte ou profil conforme"
        CT->>CT: conserver le profil résolu
    end
    CT-->>Caller: PermissionProfile effectif

    Caller->>CT: get_active_project(resolved_cwd, repo_root)
    CT->>CT: normalized_project_lookup_keys(cwd)
    CT->>CT: project_config_for_lookup_key(projects, key)
    CT-->>Caller: Option(ProjectConfig)
```

## 8. Points d'attention

- **`ConfigToml` n'est jamais le "bon endroit" pour la logique métier** : la
  struct est intentionnellement limitée à des définitions simples de types
  sans logique complexe (commentaire en tête de `types.rs`). La logique de
  résolution vit dans `loader/` et `config_requirements.rs`.

- **Liste noire des couches projet** : `PROJECT_LOCAL_CONFIG_DENYLIST` protège
  l'utilisateur contre des dépôts malveillants qui chercheraient à rediriger
  les requêtes API (`openai_base_url`, `chatgpt_base_url`) ou à exécuter des
  commandes via `notify`. Tout nouveau champ sensible doit y figurer.

- **Mode strict** (`strict_config: true`) : active `serde_ignored` pour
  rejeter les champs inconnus dans `config.toml`. Utile pour détecter les
  fautes de frappe. En mode normal, les champs inconnus génèrent un
  avertissement non bloquant.

- **Empreinte de config** (`version_for_toml`) : SHA-256 du JSON canonique.
  Utilisée pour détecter les changements de config entre des chargements
  successifs et invalider les caches.

- **`ConfigEditsBuilder` édite en place** via `toml_edit` : préserve les
  commentaires et le formatage du fichier existant. N'utilise jamais de
  désérialisation + resérialisation qui perdrait la mise en forme.

- **MCP OAuth `callback_port` / `callback_url`** : le port éphémère par défaut
  ; `mcp_oauth_callback_url` permet de forcer l'URI envoyée au serveur OAuth
  tout en gardant le listener local (utile derrière un reverse proxy ou en
  environnement conteneurisé).

- **Protobuf thread config** : `thread_config/proto/` contient du code généré
  par `prost`. L'exemple `generate-proto` dans `examples/` régénère ce fichier
  depuis la définition `.proto`. Ne pas éditer `coder.thread_config.v1.rs` à
  la main.

- **`MemoriesToml` vs `MemoriesConfig`** : le pattern TOML-vs-effectif est
  systématique dans cette crate — `*Toml` est la forme désérialisée avec des
  `Option<T>`, `*Config` est la forme résolue avec des defaults appliqués et
  des clamps de validation.

- **macOS uniquement** : `loader/macos.rs` dépend de `core-foundation` via
  `#[cfg(target_os = "macos")]`. Les tests qui exercent les préférences MDM
  doivent passer `managed_preferences_base64: Some(String::new())` via
  `LoaderOverrides` pour ne pas lire les préférences système réelles.

- **`GhostSnapshotToml`** est purement de compatibilité (champs `ignore_large_untracked_files`,
  `ignore_large_untracked_dirs`, `disable_warnings`) — tous marqués
  `Option<i64>` / `Option<bool>`, ignorés au runtime, conservés uniquement
  pour ne pas rejeter les configs existantes.
