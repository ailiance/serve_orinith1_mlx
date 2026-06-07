# coder-plugin

> Identificateurs stables de plugins, résultats de chargement et métadonnées
> de télémétrie partagés entre toutes les couches qui manipulent le système de
> plugins (CLI, TUI, MCP, hooks, analytics).

| | |
|---|---|
| **Couche** | 20 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-plugin` est la **crate de définitions partagées** du système de plugins.
Elle centralise :

- L'**identifiant structuré** d'un plugin (`PluginId` = `<nom>@<marketplace>`) et
  sa validation (segments ASCII alphanumériques + `-` + `_`).
- Le **résultat de chargement** d'un ensemble de plugins depuis le disque
  (`LoadedPlugin<M>`, `PluginLoadOutcome<M>`) et les vues agrégées qu'on en tire
  (racines de skills, serveurs MCP, connecteurs d'applications, sources de hooks).
- Les **métadonnées de télémétrie** exposées vers la couche analytics
  (`PluginTelemetryMetadata`, `PluginCapabilitySummary`).
- Les **sources de hooks** d'un plugin (`PluginHookSource`).

**Ce que la crate ne fait PAS** : elle ne charge pas les plugins depuis le
disque (responsabilité des crates consommatrices : `coder-core`, `coder-hooks`,
etc.), ne déclenche pas les hooks, et n'implémente aucune logique MCP. Le
paramètre générique `M` dans `LoadedPlugin<M>` / `PluginLoadOutcome<M>` permet
à chaque crate consommatrice de typer la configuration MCP à sa convenance sans
créer de couplage.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-config` — fournit `HookEventsToml` (liste d'événements hooks déclarés
    dans le manifeste TOML du plugin).
  - `coder-utils-absolute-path` — fournit `AbsolutePathBuf`, utilisé pour tous
    les chemins disque (racines, chemins de sources de hooks).
  - `coder-utils-plugins` — fournit `PluginSkillRoot` et les utilitaires
    `mention_syntax` / `plugin_namespace_for_skill_path` (réexportés à plat).
- **Dépendances externes notables** :
  - `thiserror` — dérivation de `std::error::Error` pour `PluginIdError`.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-analytics`, `coder-app-server`, `coder-cli`, `coder-core`,
  `coder-core-plugins`, `coder-hooks`, `coder-mcp`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade : déclare `mod load_outcome` et `mod plugin_id`, réexporte toute l'API publique, définit `AppConnectorId`, `PluginCapabilitySummary`, `PluginHookSource`, `PluginTelemetryMetadata` et leurs impls. |
| `load_outcome` | privé (`mod load_outcome`) | `LoadedPlugin<M>`, `PluginLoadOutcome<M>`, `EffectiveSkillRoots`, `prompt_safe_plugin_description` — logique d'agrégation des résultats de chargement. |
| `plugin_id` | privé (`mod plugin_id`) | `PluginId`, `PluginIdError`, `validate_plugin_segment` — parsing et validation des identifiants. |
| `load_outcome::tests` | privé (`cfg(test)`) | Tests unitaires sur `effective_plugin_skill_roots` (déduplication de racines partagées). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct AppConnectorId(pub String)` | **pub** | racine | Newtype opaque identifiant un connecteur d'application déclaré par un plugin. Dérivé : `Debug, Clone, PartialEq, Eq, Hash`. |
| `struct PluginCapabilitySummary` | **pub** | racine | Résumé des capacités d'un plugin actif (nom, description, présence de skills, noms des serveurs MCP, connecteurs d'apps). Utilisé côté télémétrie et rendu UI. Dérivé : `Debug, Clone, Default, PartialEq, Eq`. |
| `struct PluginHookSource` | **pub** | racine | Décrit un fichier de hook déclaré par un plugin : identifiant plugin, chemins absolus (racine plugin, racine données, chemin source), chemin relatif et événements TOML. Dérivé : `Debug, Clone, PartialEq, Eq`. |
| `struct PluginTelemetryMetadata` | **pub** | racine | Métadonnées envoyées à la couche analytics : `PluginId` local, identifiant distant optionnel (cache plugin distant), résumé de capacités optionnel. Dérivé : `Debug, Clone, PartialEq, Eq`. |
| `impl PluginTelemetryMetadata` | **pub** | racine | Voir méthodes §4.2. |
| `impl PluginCapabilitySummary` | **pub** | racine | Voir méthodes §4.2. |
| `struct LoadedPlugin<M>` | **pub** | `load_outcome` | Plugin chargé depuis le disque, générique sur le type de configuration MCP `M`. Contient toutes les données issues du manifeste + état de chargement (`enabled`, `error`). Dérivé : `Debug, Clone, PartialEq`. |
| `impl<M> LoadedPlugin<M>` | **pub** | `load_outcome` | Voir `is_active` §4.2. |
| `struct PluginLoadOutcome<M>` | **pub** | `load_outcome` | Ensemble de `LoadedPlugin<M>` avec vue précalculée des `PluginCapabilitySummary` actifs. Constructeur canonique : `from_plugins`. Dérivé : `Debug, Clone, PartialEq`. |
| `impl<M: Clone> PluginLoadOutcome<M>` | **pub** | `load_outcome` | Voir méthodes §4.2. |
| `impl<M: Clone> Default for PluginLoadOutcome<M>` | **pub** | `load_outcome` | Renvoie `from_plugins(Vec::new())`. |
| `trait EffectiveSkillRoots` | **pub** | `load_outcome` | Abstraction sans paramètre générique pour extraire les racines de skills d'un `PluginLoadOutcome<M>` quelconque (évite la propagation du `M` aux crates ne connaissant pas le type MCP). |
| `impl<M: Clone> EffectiveSkillRoots for PluginLoadOutcome<M>` | **pub** | `load_outcome` | Délègue aux méthodes concrètes de `PluginLoadOutcome`. |
| `enum PluginIdError` | **pub** | `plugin_id` | Erreur de validation d'identifiant plugin. Variante unique : `Invalid(String)`. Dérivé via `thiserror::Error`. |
| `struct PluginId` | **pub** | `plugin_id` | Identifiant structuré `<plugin_name>@<marketplace_name>`. Les deux segments sont des chaînes ASCII alphanumériques + `-_`. Dérivé : `Debug, Clone, PartialEq, Eq`. |
| `impl PluginId` | **pub** | `plugin_id` | Voir méthodes §4.2. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `PluginTelemetryMetadata::from_plugin_id(plugin_id: &PluginId) -> Self` | **pub** | racine | Construit un `PluginTelemetryMetadata` minimal (sans `remote_plugin_id` ni `capability_summary`). |
| `PluginCapabilitySummary::telemetry_metadata(&self) -> Option<PluginTelemetryMetadata>` | **pub** | racine | Parse `config_name` en `PluginId` et construit un `PluginTelemetryMetadata` complet. Renvoie `None` si `config_name` n'est pas un identifiant valide. |
| `LoadedPlugin<M>::is_active(&self) -> bool` | **pub** | `load_outcome` | Renvoie `true` si le plugin est `enabled` et ne porte pas d'erreur de chargement. |
| `plugin_capability_summary_from_loaded<M>(plugin: &LoadedPlugin<M>) -> Option<PluginCapabilitySummary>` | privé | `load_outcome` | Construit un `PluginCapabilitySummary` depuis un plugin actif ; renvoie `None` si inactif ou si le plugin n'expose aucune capacité (pas de skills, pas de serveurs MCP, pas de connecteurs). |
| `prompt_safe_plugin_description(description: Option<&str>) -> Option<String>` | **pub** | `load_outcome` | Normalise une description de plugin pour inclusion dans les résumés du modèle : collapse les espaces, tronque à `MAX_CAPABILITY_SUMMARY_DESCRIPTION_LEN` (1024) caractères, renvoie `None` si vide. |
| `PluginLoadOutcome<M>::from_plugins(plugins: Vec<LoadedPlugin<M>>) -> Self` | **pub** | `load_outcome` | Constructeur canonique : calcule les `capability_summaries` à la construction. |
| `PluginLoadOutcome<M>::effective_skill_roots(&self) -> Vec<AbsolutePathBuf>` | **pub** | `load_outcome` | Agrège les `skill_roots` de tous les plugins actifs, trie et déduplique. |
| `PluginLoadOutcome<M>::effective_plugin_skill_roots(&self) -> Vec<PluginSkillRoot>` | **pub** | `load_outcome` | Agrège les `skill_roots` en `PluginSkillRoot` (avec attribution du premier plugin ayant déclaré chaque racine), trie par chemin, déduplique. |
| `PluginLoadOutcome<M>::effective_mcp_servers(&self) -> HashMap<String, M>` | **pub** | `load_outcome` | Fusionne les serveurs MCP de tous les plugins actifs ; en cas de nom en double, le premier plugin actif l'emporte (`or_insert_with`). |
| `PluginLoadOutcome<M>::effective_apps(&self) -> Vec<AppConnectorId>` | **pub** | `load_outcome` | Agrège les connecteurs d'applications de tous les plugins actifs (déduplication par insertion dans `HashSet`). |
| `PluginLoadOutcome<M>::effective_plugin_hook_sources(&self) -> Vec<PluginHookSource>` | **pub** | `load_outcome` | Agrège les `hook_sources` de tous les plugins actifs (sans déduplication). |
| `PluginLoadOutcome<M>::effective_plugin_hook_warnings(&self) -> Vec<String>` | **pub** | `load_outcome` | Agrège les avertissements de chargement de hooks des plugins actifs. |
| `PluginLoadOutcome<M>::capability_summaries(&self) -> &[PluginCapabilitySummary]` | **pub** | `load_outcome` | Accès en lecture aux résumés précalculés. |
| `PluginLoadOutcome<M>::plugins(&self) -> &[LoadedPlugin<M>]` | **pub** | `load_outcome` | Accès en lecture à la liste brute des plugins chargés. |
| `EffectiveSkillRoots::effective_skill_roots(&self) -> Vec<AbsolutePathBuf>` | **pub** | `load_outcome` | Méthode de trait — voir implémentation sur `PluginLoadOutcome`. |
| `EffectiveSkillRoots::effective_plugin_skill_roots(&self) -> Vec<PluginSkillRoot>` | **pub** | `load_outcome` | Méthode de trait — voir implémentation sur `PluginLoadOutcome`. |
| `PluginId::new(plugin_name: String, marketplace_name: String) -> Result<Self, PluginIdError>` | **pub** | `plugin_id` | Construit un `PluginId` après validation des deux segments. |
| `PluginId::parse(plugin_key: &str) -> Result<Self, PluginIdError>` | **pub** | `plugin_id` | Découpe `plugin_key` sur le dernier `@` puis valide chaque segment. |
| `PluginId::as_key(&self) -> String` | **pub** | `plugin_id` | Reconstruit la clé canonique `<nom>@<marketplace>`. |
| `validate_plugin_segment(segment: &str, kind: &str) -> Result<(), String>` | **pub** | `plugin_id` | Valide qu'un segment est non vide et ne contient que `[A-Za-z0-9_-]`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `MAX_CAPABILITY_SUMMARY_DESCRIPTION_LEN` | privé `const usize` | `load_outcome` | `1024` — longueur maximale (en caractères) d'une description de plugin dans un résumé de capacités. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `mention_syntax` | `coder_utils_plugins::mention_syntax` |
| `plugin_namespace_for_skill_path` | `coder_utils_plugins::plugin_namespace_for_skill_path` |
| `EffectiveSkillRoots` | `load_outcome::EffectiveSkillRoots` |
| `LoadedPlugin` | `load_outcome::LoadedPlugin` |
| `PluginLoadOutcome` | `load_outcome::PluginLoadOutcome` |
| `prompt_safe_plugin_description` | `load_outcome::prompt_safe_plugin_description` |
| `PluginId` | `plugin_id::PluginId` |
| `PluginIdError` | `plugin_id::PluginIdError` |
| `validate_plugin_segment` | `plugin_id::validate_plugin_segment` |

> `AppConnectorId`, `PluginCapabilitySummary`, `PluginHookSource` et
> `PluginTelemetryMetadata` sont définis directement dans `lib.rs` — pas de
> `pub use` nécessaire.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_plugin (lib.rs)"]
        ROOT["Racine : AppConnectorId\nPluginCapabilitySummary\nPluginHookSource\nPluginTelemetryMetadata"]
        REEXPORT["pub use (façade plate)"]
    end

    subgraph modload["mod load_outcome (privé)"]
        LP["LoadedPlugin (générique M)"]
        PLO["PluginLoadOutcome (générique M)"]
        ESR["trait EffectiveSkillRoots"]
        PSPL["prompt_safe_plugin_description"]
        PCSL["plugin_capability_summary_from_loaded (privé)"]
        PLO --> LP
        PLO --> PCSL
        PLO --> ESR
        PCSL --> PSPL
    end

    subgraph modid["mod plugin_id (privé)"]
        PID["PluginId"]
        PIDERR["PluginIdError"]
        VPS["validate_plugin_segment"]
        PID --> VPS
        PID --> PIDERR
    end

    REEXPORT --> LP
    REEXPORT --> PLO
    REEXPORT --> ESR
    REEXPORT --> PSPL
    REEXPORT --> PID
    REEXPORT --> PIDERR
    REEXPORT --> VPS

    ROOT -.->|utilise| PID
    ROOT -.->|utilise| LP

    DEPS_CFG["coder-config\n(HookEventsToml)"] -.-> ROOT
    DEPS_AP["coder-utils-absolute-path\n(AbsolutePathBuf)"] -.-> modload
    DEPS_PLG["coder-utils-plugins\n(PluginSkillRoot, mention_syntax)"] -.-> modload
    DEPS_TE["thiserror"] -.-> modid
```

## 6. Diagramme de flux (chargement et agrégation des plugins)

```mermaid
flowchart TD
    A["Vec de LoadedPlugin M\n(fourni par crate consommatrice)"] --> B["PluginLoadOutcome::from_plugins"]
    B --> C{"Pour chaque plugin\nis_active ?"}
    C -->|non| D["ignoré"]
    C -->|oui| E["plugin_capability_summary_from_loaded"]
    E --> F{"skills ou MCP\nou apps ?"}
    F -->|non| D
    F -->|oui| G["PluginCapabilitySummary"]
    G --> H["capability_summaries Vec"]

    B --> PLO["PluginLoadOutcome stocké"]
    PLO --> Q1["effective_skill_roots\n→ Vec AbsolutePathBuf (trié, dédupliqué)"]
    PLO --> Q2["effective_plugin_skill_roots\n→ Vec PluginSkillRoot (premier plugin gagne)"]
    PLO --> Q3["effective_mcp_servers\n→ HashMap nom → M (premier gagne)"]
    PLO --> Q4["effective_apps\n→ Vec AppConnectorId (dédupliqué)"]
    PLO --> Q5["effective_plugin_hook_sources\n→ Vec PluginHookSource"]
    PLO --> Q6["capability_summaries\n→ &[PluginCapabilitySummary]"]
```

## 7. Diagramme de séquence (parsing et validation d'un identifiant plugin)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante"
    participant Parse as "PluginId::parse"
    participant New as "PluginId::new"
    participant Val as "validate_plugin_segment"

    Caller->>Parse: parse("my-plugin@marketplace")
    Parse->>Parse: rsplit_once('@') -> ("my-plugin", "marketplace")
    Parse->>New: new("my-plugin", "marketplace")
    New->>Val: validate("my-plugin", "plugin name")
    Val-->>New: Ok(())
    New->>Val: validate("marketplace", "marketplace name")
    Val-->>New: Ok(())
    New-->>Parse: Ok(PluginId)
    Parse-->>Caller: Ok(PluginId { plugin_name, marketplace_name })

    Caller->>Parse: parse("bad plugin@x")
    Parse->>New: new("bad plugin", "x")
    New->>Val: validate("bad plugin", "plugin name")
    Val-->>New: Err("invalid plugin name: only ASCII...")
    New-->>Parse: Err(PluginIdError::Invalid(...))
    Parse-->>Caller: Err(PluginIdError::Invalid("... in 'bad plugin@x'"))
```

## 8. Points d'attention

- **Paramètre générique `M`** : le type de configuration MCP est délibérément
  laissé ouvert. Cela évite à `coder-plugin` de dépendre d'une représentation
  MCP spécifique, mais implique que les callers doivent propager `M` ou effacer
  le type via le trait `EffectiveSkillRoots`.

- **Stratégie « premier gagne »** pour les doublons : `effective_mcp_servers`,
  `effective_apps` et `effective_plugin_skill_roots` appliquent tous la règle
  « premier plugin actif l'emporte » en cas de clé/chemin partagé. Un test
  unitaire vérifie ce comportement pour `effective_plugin_skill_roots`. Les deux
  autres méthodes ne sont pas couvertes par des tests.

- **`PluginLoadOutcome` est immuable après construction** : les
  `capability_summaries` sont calculées une seule fois dans `from_plugins`.
  Toute modification de la liste de plugins nécessite de reconstruire l'objet.

- **`prompt_safe_plugin_description` est exposée publiquement** malgré son rôle
  interne afin que les crates consommatrices qui construisent leurs propres
  résumés (ex. `coder-core-plugins`) puissent appliquer la même normalisation.

- **Pas de validation de longueur sur `PluginId`** : `validate_plugin_segment`
  n'impose pas de longueur maximale — seuls le jeu de caractères et le
  non-vide sont vérifiés. Un identifiant arbitrairement long est donc valide.

- **Pas de doctests** (`doctest = false`) : la couverture repose uniquement sur
  `#[cfg(test)]` dans `load_outcome.rs`.
