# coder-api

> Clients typés des APIs Coder/OpenAI (Responses, Compaction, Memories, Search, Images, Models, Realtime) bâtis sur le transport générique de `coder-client` : modèles de requête/réponse, configuration de provider, injection d'authentification, parsing SSE/WebSocket en `ResponseEvent`/`ResponseStream` et mapping des erreurs et rate-limits.

- **Couche** : 4 · **Type** : lib
- **Dépend de** (interne) : coder-client, coder-protocol, coder-utils-rustls-provider
- **Utilisée par** : coder-core, coder-mcp, coder-model-provider, coder-otel, coder-cli… (14 crates)

📖 Documentation détaillée : [docs/crates/coder-api.md](../docs/crates/coder-api.md)
