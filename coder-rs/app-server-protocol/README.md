# coder-app-server-protocol

> Contrat « câble » JSON-RPC entre l'app-server Coder et ses clients (VS Code,
> Desktop, CLI) : enums `ClientRequest`/`ServerRequest`/`ServerNotification`,
> types versionnés v1 (legacy) / v2 (courant), gating des APIs expérimentales,
> et génération de bindings TypeScript + JSON Schema depuis les types Rust.

- **Couche** : 5 · **Type** : lib (+ binaires `export`, `write_schema_fixtures`)
- **Dépend de** (interne) : `coder-protocol`, `coder-experimental-api-macros`, `coder-shell-command`, `coder-utils-absolute-path`
- **Utilisée par** : `coder-app-server`, `coder-app-server-client`, `coder-app-server-daemon`, `coder-app-server-transport`, `coder-app-server-test-client`, `coder-cli`, `coder-config`, `coder-core`, `coder-core-api`, `coder-core-plugins`, `coder-core-skills`, `coder-exec`, `coder-exec-server`, `coder-external-agent-sessions`, `coder-login`, `coder-models-manager`, `coder-model-provider-info`, `coder-connectors`, `coder-tools`, `coder-tui`, `coder-otel`, `coder-analytics`

📖 Documentation détaillée : [../docs/crates/coder-app-server-protocol.md](../docs/crates/coder-app-server-protocol.md)
