# coder-shell-command

> Parsing et classification de sécurité des commandes shell pilotées par le modèle : extraction du script depuis un wrapper `bash -lc` / `pwsh -Command`, lecture AST (tree-sitter-bash, parseur PowerShell), résumé lisible des actions et heuristiques « commande sûre » / « commande dangereuse ».

- **Couche** : 4 · **Type** : lib
- **Dépend de** (interne) : coder-protocol, coder-utils-absolute-path
- **Utilisée par** : coder-core, coder-tui, coder-app-server, coder-app-server-protocol, coder-mcp-server, coder-memories-read, coder-utils-cli

📖 Documentation détaillée : [docs/crates/coder-shell-command.md](../docs/crates/coder-shell-command.md)
