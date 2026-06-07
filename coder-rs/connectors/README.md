# coder-connectors

Couche d'accès au répertoire de connecteurs ChatGPT : récupération paginée,
cache mémoire + disque, fusion de sources, filtrage et collecte des connecteurs
accessibles.

Documentation détaillée : [`../docs/crates/coder-connectors.md`](../docs/crates/coder-connectors.md)

## Responsabilités

- Récupération paginée du répertoire via un callback `fetch_page` injecté par
  l'appelant (pas d'appel réseau direct dans la crate).
- Cache bicouche : mémoire vive (singleton `LazyLock<Mutex>`, TTL 1 h) + disque
  JSON (`cache/coder_app_directory/`, versionnage de schéma).
- Fusion des listes publique et workspace, dédupliquée par `id`.
- Filtrage des connecteurs interdits (`DISALLOWED_CONNECTOR_IDS`).
- Collecte des connecteurs accessibles depuis les outils actifs
  (`AccessibleConnectorTool`).
- Fusion finale entre connecteurs du répertoire et connecteurs accessibles/plugin
  (`merge_connectors`, `merge_plugin_connectors`).

## Modules publics

| Module | Contenu principal |
|--------|------------------|
| `accessible` | `collect_accessible_connectors` |
| `filter` | `filter_disallowed_connectors`, `filter_tool_suggest_discoverable_connectors` |
| `merge` | `merge_connectors`, `merge_plugin_connectors`, `plugin_connector_to_app_info` |
| `metadata` | `connector_display_label`, `connector_mention_slug`, `connector_install_url`, `sanitize_name` |

## Dépendances internes

- `coder-app-server-protocol` — types `AppInfo`, `AppBranding`, `AppMetadata`

## Crates dépendantes

- `coder-core`, `coder-tui`
