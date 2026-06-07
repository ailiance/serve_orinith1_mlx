# coder-model-provider

> Abstraction d'exécution pour les backends de modèles IA : trait `ModelProvider`
> unifiant OpenAI-compatible et Amazon Bedrock Mantle, résolution de l'auth par
> requête (AgentAssertion, Bearer, SigV4), catalogue statique Bedrock et
> telémétrie OTEL de l'endpoint `/models`.

- **Couche** : 11 · **Type** : lib
- **Dépend de** (interne) : coder-agent-identity, coder-api, coder-aws-auth, coder-client, coder-feedback, coder-login, coder-model-provider-info, coder-models-manager, coder-otel, coder-protocol, coder-response-debug-context
- **Utilisée par** : coder-analytics, coder-app-server, coder-app-server-transport, coder-backend-client, coder-cli, coder-cloud-tasks, coder-core, coder-core-plugins, coder-core-skills, coder-image-generation-extension, coder-mcp, coder-tui, coder-web-search-extension

📖 Documentation détaillée : [docs/crates/coder-model-provider.md](../docs/crates/coder-model-provider.md)
