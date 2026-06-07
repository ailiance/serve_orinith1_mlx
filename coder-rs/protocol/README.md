# coder-protocol

> Crate pivot du workspace : définit le protocole de session client ↔ agent
> (modèle SQ/EQ avec `Op` et `EventMsg`) et tous les types partagés
> (items de conversation, sandbox/permissions, modèles, MCP, approbations,
> erreurs, encodage de sortie d'exécution, voix temps-réel).

- **Couche** : 3 · **Type** : lib
- **Dépend de** (interne) : `coder-async-utils`, `coder-execpolicy`,
  `coder-network-proxy`, `coder-utils-absolute-path`, `coder-utils-image`,
  `coder-utils-string`
- **Utilisée par** : pratiquement tout le workspace de haut niveau (~55 crates :
  `coder-core`, `coder-cli`, `coder-tui`, `coder-config`, `coder-app-server`,
  `coder-tools`, `coder-exec`, `coder-sandboxing`, `coder-mcp-server`…)

📖 Documentation détaillée : [docs/crates/coder-protocol.md](../docs/crates/coder-protocol.md)
