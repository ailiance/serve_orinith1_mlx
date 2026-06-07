# coder-utils-plugins

Utilitaires partagés pour les plugins Coder :

- **Résolution de namespace** : remonte l'arborescence depuis un chemin de
  skill pour trouver le `plugin.json` le plus proche et en extraire le `name`.
- **Sigils de mention** : constantes `TOOL_MENTION_SIGIL` (`$`) et
  `PLUGIN_TEXT_MENTION_SIGIL` (`@`) pour les mentions en texte brut.
- **Filtrage MCP** : liste de blocage de connecteurs et sanitisation de noms
  en slugs compatibles avec les identifiants MCP.

Documentation détaillée : [`docs/crates/coder-utils-plugins.md`](../../docs/crates/coder-utils-plugins.md)
