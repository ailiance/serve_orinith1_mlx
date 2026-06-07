# coder-image-generation-extension

Extension feature-gatée qui expose l'outil `image_gen.imagegen` au modèle pour
la génération et l'édition d'images en mode standalone, via le backend
`ImagesClient` de `coder-api`.

**Documentation détaillée** : [`docs/crates/coder-image-generation-extension.md`](../../docs/crates/coder-image-generation-extension.md)

## Rôle

- Enregistre `ThreadLifecycleContributor`, `ConfigContributor` et
  `ToolContributor` dans le framework d'extension.
- N'expose l'outil que si `Feature::ImageGenExt` est activé, le provider est
  OpenAI, et l'auth utilise le backend Coder.
- Gère deux actions : `generate` (nouvelle image) et `edit` (modification
  d'images existantes dans l'historique, max 5 images en contexte).
- Émet des `ExtensionTurnItem::ImageGeneration` pour le suivi UI.

## Utilisation

```rust
coder_image_generation_extension::install(&mut registry, auth_manager);
```

## Dépendances internes

`coder-api` · `coder-core` · `coder-extension-api` · `coder-features` ·
`coder-login` · `coder-model-provider` · `coder-model-provider-info` ·
`coder-protocol` · `coder-tools`
