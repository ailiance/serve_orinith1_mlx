# coder-features

> Registre centralisé des feature flags et logique de résolution de l'ensemble
> de fonctionnalités effectif à partir des sources de configuration TOML,
> des toggles legacy et des overrides runtime.

| | |
|---|---|
| **Couche** | 7 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-features` est le **registre unique** de tous les flags de fonctionnalité
de l'application. Elle répond à trois besoins :

1. **Déclarer** chaque feature avec son identifiant (`Feature`), sa clé TOML
   canonique, son cycle de vie (`Stage`) et son état par défaut (`FeatureSpec` /
   tableau `FEATURES`).
2. **Résoudre** l'ensemble effectif à partir de plusieurs couches :
   configuration de base, profil, legacy toggles et overrides runtime
   (`Features::from_sources`).
3. **Sérialiser / désérialiser** la table `[features]` du TOML de configuration,
   y compris les features à configuration riche (`FeatureToml<T>` avec structs
   dédiées pour `MultiAgentV2`, `AppsMcpPathOverride`, `NetworkProxy`).

**Ce que la crate ne fait PAS** :
- Elle ne lit pas les fichiers de configuration depuis le disque.
- Elle n'implémente pas la logique métier des fonctionnalités (pas de code
  d'activation de code-mode, de proxy réseau, etc.).
- Elle n'expose pas d'API HTTP ni de commandes CLI.

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-otel` — `SessionTelemetry` pour `Features::emit_metrics`.
  - `coder-protocol` — `Event`, `EventMsg`, `WarningEvent` pour
    `unstable_features_warning_event`.
- **Dépendances externes notables** :
  - `schemars` + `serde` — sérialisation / schéma JSON de `FeaturesToml` et
    des structs de config.
  - `toml` — `Table` et `Value` pour `unstable_features_warning_event` et les
    tests.
  - `tracing` — avertissements sur les clés legacy et inconnues.
- **Crates dépendantes** :
  `coder-app-server`, `coder-cli`, `coder-config`, `coder-core`,
  `coder-core-api`, `coder-image-generation-extension`,
  `coder-memories-extension`, `coder-memories-write`, `coder-tools`,
  `coder-tui`, `coder-web-search-extension`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les types principaux (`Feature`, `Stage`, `Features`, `FeaturesToml`, `FeatureSpec`, `FEATURES`), la logique de résolution, et les fonctions utilitaires publiques. |
| `feature_configs` | privé (pub use de ses types) | Structs de configuration riche : `MultiAgentV2ConfigToml`, `AppsMcpPathOverrideConfigToml`, `NetworkProxyConfigToml`, enums associés. |
| `legacy` | privé (pub use de `legacy_feature_keys`) | Table `ALIASES` (clés legacy → `Feature`), `LegacyFeatureToggles`, `feature_for_key` legacy. |
| `tests` | privé (`#[cfg(test)]`) | Suite complète de tests unitaires et d'intégration (~60 tests). |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

#### Racine (`lib.rs`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum Stage` | **pub** | Cycle de vie d'une feature : `UnderDevelopment`, `Experimental { name, menu_description, announcement }`, `Stable`, `Deprecated`, `Removed`. |
| `impl Stage` | **pub** | `experimental_menu_name()`, `experimental_menu_description()`, `experimental_announcement()` → `Option<&'static str>`. |
| `enum Feature` | **pub** | 81 variantes représentant tous les toggles connus (stables, expérimentaux, dépréciés, supprimés). `Copy + Eq + Ord + Hash`. |
| `impl Feature` | **pub** | `key() -> &'static str`, `stage() -> Stage`, `default_enabled() -> bool`. `info()` privé → `&'static FeatureSpec`. |
| `struct FeatureSpec` | **pub** | `id: Feature`, `key: &'static str`, `stage: Stage`, `default_enabled: bool`. Entrée dans `FEATURES`. |
| `struct Features` | **pub** | Ensemble effectif activé : `enabled: BTreeSet<Feature>`, `legacy_usages: BTreeSet<LegacyFeatureUsage>`. |
| `impl Features` | **pub** | Voir §4.2. |
| `struct LegacyFeatureUsage` | **pub** | `alias: String`, `feature: Feature`, `summary: String`, `details: Option<String>`. |
| `struct FeatureOverrides` | **pub** | `web_search_request: Option<bool>`. Overrides runtime (non-TOML). |
| `struct FeatureConfigSource<'a>` | **pub** | `features: Option<&'a FeaturesToml>`, `experimental_use_unified_exec_tool: Option<bool>`. |
| `struct FeaturesToml` | **pub** | Table TOML `[features]` : champs structurés pour `multi_agent_v2`, `apps_mcp_path_override`, `network_proxy`, plus `entries: BTreeMap<String, bool>` (flatten). Sérialisable. |
| `impl FeaturesToml` | **pub** | `entries() -> BTreeMap<String, bool>`, `materialize_resolved_enabled(&mut self, features: &Features)`. |
| `enum FeatureToml<T>` | **pub** | `Enabled(bool)` ou `Config(T)`. Gère les features à config riche dans TOML. `#[serde(untagged)]`. |
| `impl<T: FeatureConfig> FeatureToml<T>` | **pub** | `enabled() -> Option<bool>`, `set_enabled(bool)`. |
| `trait FeatureConfig` | **pub** | `enabled(&self) -> Option<bool>`, `set_enabled(&mut self, bool)`. Impl par les structs de config riche. |

#### Module `feature_configs`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct MultiAgentV2ConfigToml` | **pub** | Config riche pour `multi_agent_v2` : `enabled`, `max_concurrent_threads_per_session`, `min/max/default_wait_timeout_ms`, `usage_hint_enabled`, `usage_hint_text`, `root/subagent_agent_usage_hint_text`, `tool_namespace`, `hide_spawn_agent_metadata`, `non_code_mode_only`. `deny_unknown_fields`. |
| `impl FeatureConfig for MultiAgentV2ConfigToml` | **pub** | `enabled()` → `self.enabled` ; `set_enabled` → `self.enabled = Some(v)`. |
| `struct AppsMcpPathOverrideConfigToml` | **pub** | `enabled: Option<bool>`, `path: Option<String>`. |
| `impl FeatureConfig for AppsMcpPathOverrideConfigToml` | **pub** | `enabled()` → `self.enabled.or(path.is_some() → true)`. |
| `struct NetworkProxyConfigToml` | **pub** | `enabled`, `proxy_url`, `enable_socks5`, `socks_url`, `enable_socks5_udp`, `allow_upstream_proxy`, `dangerously_allow_non_loopback_proxy`, `dangerously_allow_all_unix_sockets`, `mode: Option<NetworkProxyModeToml>`, `domains: BTreeMap<String, NetworkProxyDomainPermissionToml>`, `unix_sockets: BTreeMap<String, NetworkProxyUnixSocketPermissionToml>`, `allow_local_binding`. |
| `impl FeatureConfig for NetworkProxyConfigToml` | **pub** | `enabled()` → `self.enabled`. |
| `enum NetworkProxyModeToml` | **pub** | `Limited`, `Full`. `serde(rename_all = "lowercase")`. |
| `enum NetworkProxyDomainPermissionToml` | **pub** | `Allow`, `Deny`. |
| `enum NetworkProxyUnixSocketPermissionToml` | **pub** | `Allow`, `Deny`. |

#### Module `legacy`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Alias` | privé | `legacy_key: &'static str`, `feature: Feature`. |
| `const ALIASES: &[Alias]` | privé | 9 entrées : `connectors→Apps`, `enable_experimental_windows_sandbox→WindowsSandbox`, `experimental_use_unified_exec_tool→UnifiedExec`, `request_permissions→ExecPermissionApprovals`, `web_search→WebSearchRequest`, `collab→Collab`, `memory_tool→MemoryTool`, `telepathy→Chronicle`, `coder_hooks→CoderHooks`. |
| `struct LegacyFeatureToggles` | `pub(crate)` | `experimental_use_unified_exec_tool: Option<bool>`. |
| `impl LegacyFeatureToggles` | `pub(crate)` | `apply(&self, features: &mut Features)` : applique les toggles legacy de premier niveau. |

### 4.2 Fonctions et méthodes

#### `impl Features` (pub)

| Signature | Rôle |
|-----------|------|
| `with_defaults() -> Self` | Construit un `Features` avec tous les flags à leur valeur par défaut. |
| `enabled(&self, f: Feature) -> bool` | Test d'activation. |
| `apps_enabled_for_auth(&self, has_chatgpt_auth: bool) -> bool` | `Apps` activé ET auth ChatGPT présente. |
| `use_legacy_landlock(&self) -> bool` | Raccourci pour `enabled(Feature::UseLegacyLandlock)`. |
| `enable(&mut self, f: Feature) -> &mut Self` | Active un flag. |
| `disable(&mut self, f: Feature) -> &mut Self` | Désactive un flag. |
| `set_enabled(&mut self, f: Feature, enabled: bool) -> &mut Self` | Active ou désactive selon `enabled`. |
| `record_legacy_usage_force(&mut self, alias: &str, feature: Feature)` | Enregistre un usage legacy inconditionnellement. |
| `record_legacy_usage(&mut self, alias: &str, feature: Feature)` | Enregistre uniquement si `alias != feature.key()`. |
| `legacy_feature_usages(&self) -> impl Iterator<Item = &LegacyFeatureUsage>` | Itère les usages legacy enregistrés. |
| `emit_metrics(&self, otel: &SessionTelemetry)` | Émet un compteur OTEL pour chaque feature non-Removed dont l'état diffère du défaut. |
| `apply_map(&mut self, m: &BTreeMap<String, bool>)` | Applique un dictionnaire clé → bool (config TOML parsée). Gère les clés legacy, les clés supprimées (no-op), les clés inconnues (warn). |
| `from_sources(base: FeatureConfigSource, profile: FeatureConfigSource, overrides: FeatureOverrides) -> Self` | Point d'entrée principal : défauts → source base → source profil → overrides → normalize_dependencies. |
| `enabled_features(&self) -> Vec<Feature>` | Liste des features actives. |
| `normalize_dependencies(&mut self)` | Règles de dépendances : `SpawnCsv → Collab`, `CodeModeOnly → CodeMode`. |

#### `impl Features` (privé)

| Signature | Rôle |
|-----------|------|
| `apply_toml(&mut self, features: &FeaturesToml)` | Délègue à `apply_map` après `features.entries()`. |

#### Fonctions libres (pub)

| Signature | Rôle |
|-----------|------|
| `feature_for_key(key: &str) -> Option<Feature>` | Résout une clé canonique ou legacy en `Feature`. |
| `canonical_feature_for_key(key: &str) -> Option<Feature>` | Résout uniquement les clés canoniques (pas les alias legacy). |
| `is_known_feature_key(key: &str) -> bool` | Vrai si la clé est connue (canonique ou legacy). |
| `unstable_features_warning_event(effective_features: Option<&Table>, suppress: bool, features: &Features, config_path: &str) -> Option<Event>` | Génère un `EventMsg::Warning` si des features `UnderDevelopment` sont activées et non supprimées. |

#### Fonctions libres (privées)

| Signature | Rôle |
|-----------|------|
| `legacy_usage_notice(alias: &str, feature: Feature) -> (String, Option<String>)` | Formate `(summary, details)` selon le type de feature dépréciée. |
| `web_search_details() -> &'static str` | Message explicatif pour les features web search dépréciées. |
| `materialize_resolved_feature_enabled<T: FeatureConfig>(feature: &mut Option<FeatureToml<T>>, enabled: bool)` | Met à jour un `Option<FeatureToml<T>>` avec l'état résolu sans écraser la config existante. |

#### Module `legacy` (pub / pub(crate))

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `legacy_feature_keys() -> impl Iterator<Item = &'static str>` | **pub** | Itère les clés legacy connues (pour nettoyage lors de la sérialisation). |
| `feature_for_key(key: &str) -> Option<Feature>` | `pub(crate)` | Résout une clé legacy et journalise l'utilisation. |
| `LegacyFeatureToggles::apply(self, features: &mut Features)` | `pub(crate)` | Applique `experimental_use_unified_exec_tool` si présent. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `FEATURES: &[FeatureSpec]` | **pub** `const` | `lib.rs` | Registre complet : ~75 entrées couvrant tous les cycles de vie. Source de vérité pour clés, défauts et stages. |
| `ALIASES: &[Alias]` | privé `const` | `legacy` | 9 aliases legacy → `Feature`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `AppsMcpPathOverrideConfigToml` | `feature_configs::AppsMcpPathOverrideConfigToml` |
| `MultiAgentV2ConfigToml` | `feature_configs::MultiAgentV2ConfigToml` |
| `NetworkProxyConfigToml` | `feature_configs::NetworkProxyConfigToml` |
| `NetworkProxyDomainPermissionToml` | `feature_configs::NetworkProxyDomainPermissionToml` |
| `NetworkProxyModeToml` | `feature_configs::NetworkProxyModeToml` |
| `NetworkProxyUnixSocketPermissionToml` | `feature_configs::NetworkProxyUnixSocketPermissionToml` |
| `legacy_feature_keys` | `legacy::legacy_feature_keys` |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_features"]
        LIB["lib.rs\nFeature · Stage · FeatureSpec\nFeatures · FeaturesToml · FeatureToml\nFeatureConfig · FeatureOverrides\nFeatureConfigSource · FEATURES\nfeature_for_key · is_known_feature_key\nunstable_features_warning_event"]

        subgraph configs["feature_configs (privé — pub use)"]
            MAV2["MultiAgentV2ConfigToml"]
            AMPS["AppsMcpPathOverrideConfigToml"]
            NET["NetworkProxyConfigToml\nNetworkProxyModeToml\nNetworkProxyDomainPermissionToml\nNetworkProxyUnixSocketPermissionToml"]
        end

        subgraph leg["legacy (privé — pub use legacy_feature_keys)"]
            ALIASES["ALIASES: 9 clés legacy"]
            LGTOGGLES["LegacyFeatureToggles"]
        end

        TESTS["tests (cfg test)\n~60 cas"]
    end

    LIB --> configs
    LIB --> leg
    LIB --> TESTS

    crate -.->|"SessionTelemetry"| OTEL["coder-otel"]
    crate -.->|"Event · EventMsg · WarningEvent"| PROTO["coder-protocol"]
    crate -.->|"serde + schemars"| SER["serde / schemars"]
    crate -.->|"Table + Value"| TOML_DEP["toml"]
    crate -.->|"warn! info!"| TRACE["tracing"]
```

---

## 6. Diagramme de flux (résolution de l'ensemble effectif)

```mermaid
flowchart TD
    A["Features::from_sources(base, profile, overrides)"] --> B["Features::with_defaults()\n(FEATURES où default_enabled=true)"]

    B --> C["Pour chaque source in [base, profile]"]
    C --> D["LegacyFeatureToggles::apply\n(experimental_use_unified_exec_tool)"]
    D --> E{"source.features présent ?"}
    E -->|oui| F["Features::apply_toml\n→ apply_map(entries)"]
    E -->|non| G

    F --> G["Itération sur BTreeMap clé→bool"]
    G --> H{"Clé connue ?"}
    H -->|"clé supprimée/no-op"| I["continue (ignoré silencieusement)"]
    H -->|"clé dépréciée"| J["record_legacy_usage_force\npuis enable/disable"]
    H -->|"clé canonique"| K["enable/disable"]
    H -->|"clé legacy alias"| L["record_legacy_usage\npuis enable/disable"]
    H -->|"clé inconnue"| M["tracing::warn!"]

    I --> N
    J --> N
    K --> N
    L --> N
    M --> N["Source suivante (profil)"]

    N --> O["overrides.apply(features)\n(web_search_request override)"]
    O --> P["features.normalize_dependencies()\n(SpawnCsv→Collab, CodeModeOnly→CodeMode)"]
    P --> Q["Retourner Features"]
```

---

## 7. Diagramme de séquence (activation via config TOML et émission de métriques)

```mermaid
sequenceDiagram
    participant Config as "coder-config"
    participant API as "coder_features"
    participant OTEL as "coder-otel (SessionTelemetry)"
    participant Proto as "coder-protocol (Event)"

    Config->>API: Features::from_sources(base_source, profile_source, overrides)
    API->>API: with_defaults()
    loop "base puis profil"
        API->>API: LegacyFeatureToggles::apply
        API->>API: apply_toml(FeaturesToml)
        API->>API: apply_map(BTreeMap clé→bool)
    end
    API->>API: overrides.apply
    API->>API: normalize_dependencies
    API-->>Config: Features

    Config->>API: features.emit_metrics(&otel)
    loop "pour chaque FeatureSpec non Removed"
        alt "état != défaut"
            API->>OTEL: counter("coder.feature.state", 1, [feature, value])
        end
    end

    Config->>API: unstable_features_warning_event(table, suppress, features, path)
    API->>API: filtrer features UnderDevelopment activées dans la table
    alt "liste non vide AND NOT suppress"
        API-->>Config: Some(Event { msg: EventMsg::Warning(...) })
    else
        API-->>Config: None
    end
```

---

## 8. Points d'attention

- **`FEATURES` est la source de vérité unique** : chaque feature a exactement une
  entrée dans le tableau `const FEATURES`. L'appel `Feature::info()` utilise
  `unwrap_or_else(|| unreachable!(...))` — l'absence d'une entrée est un bug de
  programmation, non une erreur runtime.

- **Règle stricte sur les défauts** : le test `under_development_features_are_disabled_by_default`
  vérifie que **toute** feature `UnderDevelopment` a `default_enabled = false`.
  Le test `default_enabled_features_are_stable` vérifie que les features activées
  par défaut sont `Stable` ou `Removed` (seule exception : `TerminalResizeReflow`
  qui est `Experimental` mais activée par défaut).

- **Compatibilité ascendante** : les clés supprimées (`GhostCommit/undo`,
  `JsRepl`, `RemoteControl`, etc.) sont silencieusement ignorées dans `apply_map`
  (`continue`) pour que les configs anciennes restent parseable sans erreur.

- **`FeatureToml<T>` est `#[serde(untagged)]`** : une feature peut être
  configurée soit comme `feature = true` (Enabled), soit comme
  `[feature]\nenabled = true\n...` (Config). L'ordre de désérialisation importe :
  `serde` essaie d'abord `Enabled(bool)` puis `Config(T)`.

- **`materialize_resolved_enabled`** préserve la configuration riche existante
  lors de la sérialisation : si `multi_agent_v2` a déjà un `Config(T)` avec des
  paramètres, seul le champ `enabled` est mis à jour — les autres champs sont
  conservés.

- **`normalize_dependencies` est non-idempotente dans le sens inverse** :
  `SpawnCsv → Collab` est une implication à sens unique. Activer `Collab` seul
  n'active pas `SpawnCsv`. Ce comportement est testé explicitement.

- **`apply_map` ignore `Feature::TuiAppServer`** même si la clé est connue
  (double protection après la gestion générique des clés supprimées via
  `continue`). La feature est `Removed` et `default_enabled = true` — elle ne
  doit jamais être désactivée par config utilisateur.

- **Pas de doctests** (`doctest = false`). La couverture est assurée par
  `tests.rs` (~60 cas) qui couvrent désérialisation TOML, résolution multicouches,
  normalisation de dépendances, usages legacy, et génération d'événements
  d'avertissement.
