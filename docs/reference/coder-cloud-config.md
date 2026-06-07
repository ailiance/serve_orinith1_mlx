# `coder-cloud-config`

> Crate `lib` — dossier `coder-rs/cloud-config`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Cloud-hosted configuration data for Coder. This crate owns transport, caching, and refresh behavior for cloud-delivered config data. Parsing and composition remain in `coder-config`.

## Fichiers (9)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/backend.rs` | — | — |
| `src/bundle_loader.rs` | — | `fn cloud_config_bundle_loader`, `fn cloud_config_bundle_loader_for_storage` |
| `src/cache.rs` | Signed on-disk cache for cloud config bundles. The cache is scoped to the authenticated ChatGPT user and account, has a short TTL, and is HMAC-signed so malformed or edited files fail closed. | — |
| `src/cache_tests.rs` | _tests_ | — |
| `src/lib.rs` | Cloud-hosted configuration data for Coder. This crate owns transport, caching, and refresh behavior for cloud-delivered config data. Parsing and composition remain in `coder-config`. | `use bundle_loader` |
| `src/metrics.rs` | — | — |
| `src/service.rs` | Cloud config bundle lifecycle orchestration. Startup loads a single shared bundle from cache or backend, and a background refresher keeps the cache warm for future app starts without changing the already-snapshotted runtime config. | — |
| `src/service_tests.rs` | _tests_ | — |
| `src/validation.rs` | — | — |
