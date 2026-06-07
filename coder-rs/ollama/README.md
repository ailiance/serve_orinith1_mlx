# coder-ollama

Client pour un serveur Ollama local : découverte et pull de modèles avec
progression, vérification de la version minimale requise pour la Responses API,
et préparation de l'environnement OSS.

**Documentation détaillée** : [`docs/crates/coder-ollama.md`](../docs/crates/coder-ollama.md)

## Rôle

- Vérifie qu'un serveur Ollama est accessible (mode natif ou compatible OpenAI).
- Liste les modèles disponibles localement et déclenche un pull si nécessaire.
- Vérifie la version du serveur (minimum 0.13.4 pour la Responses API).
- Fournit `CliProgressReporter` et `TuiProgressReporter` pour afficher la
  progression du pull en temps réel.

## Utilisation

```rust
// Préparation complète de l'environnement OSS
coder_ollama::ensure_oss_ready(&config).await?;

// Vérification de la version seule
coder_ollama::ensure_responses_supported(&provider).await?;

// Accès bas niveau
let client = OllamaClient::try_from_oss_provider(&config).await?;
let models = client.fetch_models().await?;
client.pull_with_reporter("gpt-oss:20b", &mut CliProgressReporter::new()).await?;
```

## Dépendances internes

`coder-core` · `coder-model-provider-info`
