# `coder-secrets`

> Crate `lib` — dossier `coder-rs/secrets`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (3)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | — | `use local`, `use sanitizer`, `struct SecretName`, `fn new`, `fn as_str`, `enum SecretScope`, `fn environment`, `fn canonical_key`, `struct SecretListEntry`, `enum SecretsBackendKind`, `trait SecretsBackend`, `struct SecretsManager`, `fn new_with_keyring_store`, `fn set`, `fn get`, `fn delete`, `fn list`, `fn environment_id_from_cwd` |
| `src/local.rs` | — | `struct LocalSecretsBackend`, `fn new`, `fn set`, `fn get`, `fn delete`, `fn list` |
| `src/sanitizer.rs` | — | `fn redact_secrets` |
