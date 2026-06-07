# coder-config

> Chargement, fusion et validation des couches de configuration Coder
> (TOML multi-niveaux, MDM admin, cloud config enterprise, thread config
> distante). Expose `ConfigToml`, `ConfigLayerStack`, `ConfigRequirements`,
> les types MCP, hooks, permissions, skills et contraintes.

- **Couche** : 8 · **Type** : lib + exemple (`generate-proto`)
- **Dépend de** (interne) : `coder-app-server-protocol`, `coder-execpolicy`,
  `coder-features`, `coder-file-system`, `coder-git-utils`,
  `coder-model-provider-info`, `coder-network-proxy`, `coder-protocol`,
  `coder-utils-absolute-path`, `coder-utils-path`
- **Utilisée par** : `coder-core`, `coder-cli`, `coder-tui`,
  `coder-app-server`, `coder-app-server-client`, `coder-app-server-transport`,
  `coder-hooks`, `coder-exec`, `coder-cloud-config`, `coder-mcp-server`,
  `coder-mcp`, `coder-core-api`, `coder-login`, `coder-plugin`,
  `coder-rmcp-client`, `coder-core-skills`, `coder-message-history`,
  `coder-core-plugins` (~18 crates)

📖 Documentation détaillée : [docs/crates/coder-config.md](../docs/crates/coder-config.md)
