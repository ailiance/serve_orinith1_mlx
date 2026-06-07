# `coder-model-provider`

> Crate `lib` — dossier `coder-rs/model-provider`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (9)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/amazon_bedrock/auth.rs` | — | — |
| `src/amazon_bedrock/catalog.rs` | — | — |
| `src/amazon_bedrock/mantle.rs` | — | — |
| `src/amazon_bedrock/mod.rs` | — | — |
| `src/auth.rs` | — | `fn unauthenticated_auth_provider`, `fn auth_provider_from_auth` |
| `src/bearer_auth_provider.rs` | — | `struct BearerAuthProvider`, `fn new`, `fn for_test` |
| `src/lib.rs` | — | `use auth`, `use bearer_auth_provider`, `use coder_protocol`, `use provider` |
| `src/models_endpoint.rs` | — | — |
| `src/provider.rs` | — | `struct ProviderCapabilities`, `struct ProviderAccountState`, `enum ProviderAccountError`, `type ProviderAccountResult`, `const DEFAULT_APPROVAL_REVIEW_PREFERRED_MODEL`, `trait ModelProvider`, `type SharedModelProvider`, `fn create_model_provider` |
