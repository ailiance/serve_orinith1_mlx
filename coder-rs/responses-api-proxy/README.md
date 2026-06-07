# coder-responses-api-proxy

> Proxy HTTP minimaliste qui intercepte les requêtes locales de la CLI coder,
> injecte un en-tête `Authorization: Bearer <clé>` lu depuis stdin, puis les
> transmet vers l'API OpenAI Responses (ou tout endpoint configurable).

- **Couche** : 1 · **Type** : lib + bin
- **Dépend de** (interne) : `coder-process-hardening`
- **Utilisée par** : `coder-cli`

📖 Documentation détaillée : [docs/crates/coder-responses-api-proxy.md](../docs/crates/coder-responses-api-proxy.md)
