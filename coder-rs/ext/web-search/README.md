# coder-web-search-extension

Extension feature-gatée qui expose l'outil de recherche web standalone
`web.run` au modèle via la Responses API, avec sortie chiffrée opaque.

**Documentation détaillée** : [`docs/crates/coder-web-search-extension.md`](../../docs/crates/coder-web-search-extension.md)

## Rôle

- Enregistre `ThreadLifecycleContributor`, `ConfigContributor` et
  `ToolContributor` dans le framework d'extension.
- N'expose l'outil que si `Feature::StandaloneWebSearch` est activé, le
  provider est OpenAI, et le mode n'est pas `Disabled`.
- Accepte des commandes JSON `SearchCommands` (recherche, image, navigation,
  find, screenshot, finance, météo, sports, heure).
- Construit un contexte conversationnel réduit (2 turns user + 1 000 tokens
  assistant) pour la requête de recherche.
- Retourne une sortie chiffrée opaque réinjectée directement dans le contexte.
- Supporte les appels d'outils parallèles (`supports_parallel_tool_calls = true`).

## Utilisation

```rust
coder_web_search_extension::install(&mut registry, auth_manager);
```

## Dépendances internes

`coder-api` · `coder-core` · `coder-extension-api` · `coder-features` ·
`coder-login` · `coder-model-provider` · `coder-model-provider-info` ·
`coder-protocol` · `coder-tools`
