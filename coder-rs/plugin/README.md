# coder-plugin

Identificateurs stables de plugins, résultats de chargement et métadonnées de
télémétrie, partagés entre toutes les couches du système de plugins (CLI, TUI,
MCP, hooks, analytics).

## Rôle

Cette crate est la **brique de définitions communes** du système de plugins. Elle
ne charge pas les plugins depuis le disque — elle fournit les types qui
décrivent le résultat de ce chargement.

Trois responsabilités principales :

- **Identification** : `PluginId` (`<nom>@<marketplace>`) et sa validation
  (`validate_plugin_segment`).
- **Résultat de chargement** : `LoadedPlugin<M>` (un plugin chargé, générique
  sur le type de configuration MCP) et `PluginLoadOutcome<M>` (l'ensemble
  agrégé avec vues filtrées : racines de skills, serveurs MCP, connecteurs
  d'apps, sources de hooks).
- **Télémétrie** : `PluginCapabilitySummary` et `PluginTelemetryMetadata` pour
  la couche analytics.

## Utilisation

```rust
use coder_plugin::{PluginId, PluginLoadOutcome, LoadedPlugin};

// Valider et parser un identifiant de plugin
let id = PluginId::parse("my-plugin@marketplace")?;
assert_eq!(id.as_key(), "my-plugin@marketplace");

// Agréger des plugins chargés
let outcome: PluginLoadOutcome<MyMcpConfig> =
    PluginLoadOutcome::from_plugins(vec![/* ... */]);

// Obtenir les racines de skills actives (triées, dédupliquées)
let skill_roots = outcome.effective_skill_roots();

// Obtenir les serveurs MCP fusionnés (premier plugin actif gagne en cas de doublon)
let mcp_servers = outcome.effective_mcp_servers();
```

## Dépendances internes

- `coder-config` (HookEventsToml)
- `coder-utils-absolute-path` (AbsolutePathBuf)
- `coder-utils-plugins` (PluginSkillRoot, mention_syntax)

## Documentation détaillée

Voir [`docs/crates/coder-plugin.md`](../docs/crates/coder-plugin.md).
