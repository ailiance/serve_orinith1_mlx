# coder-lmstudio

Client pour un serveur LM Studio local : vérification de disponibilité,
téléchargement de modèles via la CLI `lms`, chargement en mémoire et
préparation de l'environnement OSS.

**Documentation détaillée** : [`docs/crates/coder-lmstudio.md`](../docs/crates/coder-lmstudio.md)

## Rôle

- Vérifie qu'un serveur LM Studio est accessible (`GET /models`).
- Liste les modèles disponibles et télécharge via `lms get --yes <model>` si absent.
- Charge le modèle en mémoire via un appel Responses API minimal (`max_output_tokens=1`).
- Le chargement est lancé en tâche Tokio background (non bloquant).

## Utilisation

```rust
// Préparation complète de l'environnement OSS
coder_lmstudio::ensure_oss_ready(&config).await?;

// Accès bas niveau
let client = LMStudioClient::try_from_provider(&config).await?;
let models = client.fetch_models().await?;
client.download_model("openai/gpt-oss-20b").await?;
```

## Dépendances internes

`coder-core` · `coder-model-provider-info`

> **Note** : ce crate utilise des versions de dépendances externes fixées
> directement (hors workspace). À harmoniser avec les autres crates de couche 15.
