# coder-model-provider-info

Registre des fournisseurs de modèles supportés par Coder. Définit la structure
`ModelProviderInfo`, les fournisseurs intégrés (Ailiance/OpenAI, Amazon Bedrock,
Ollama, LM Studio) et les fonctions de construction et de fusion du catalogue.

**Couche 6** — dépend de `coder-api`, `coder-app-server-protocol`, `coder-protocol`.

## Fournisseurs intégrés

| ID | Nom | Notes |
|----|-----|-------|
| `ailiance` | Ailiance | OpenAI-compatible, WebSockets activés |
| `amazon-bedrock` | Amazon Bedrock | AWS SigV4, Mantle endpoint |
| `ollama` | gpt-oss | Port 11434 par défaut |
| `lmstudio` | gpt-oss | Port 1234 par défaut |

## Types clés

- `ModelProviderInfo` — configuration complète d'un fournisseur (URL, auth, retry, timeouts)
- `ModelProviderAwsAuthInfo` — profil et région AWS pour SigV4
- `WireApi` — protocole filaire (`Responses` uniquement ; `chat` rejeté)

## Fonctions principales

```rust
// Catalogue intégré
let providers = built_in_model_providers(openai_base_url);

// Fusion avec la configuration utilisateur
let merged = merge_configured_model_providers(providers, configured)?;

// Conversion vers la couche réseau
let api_provider = info.to_api_provider(auth_mode)?;
```

Documentation détaillée : [`../docs/crates/coder-model-provider-info.md`](../docs/crates/coder-model-provider-info.md)
