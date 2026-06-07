# `coder-ollama`

> Crate `lib` — dossier `coder-rs/ollama`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (5)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/client.rs` | — | `struct OllamaClient`, `fn try_from_oss_provider`, `fn fetch_models`, `fn fetch_version`, `fn pull_model_stream`, `fn pull_with_reporter` |
| `src/lib.rs` | — | `use client`, `use pull`, `const DEFAULT_OSS_MODEL`, `fn ensure_oss_ready`, `fn ensure_responses_supported` |
| `src/parser.rs` | — | — |
| `src/pull.rs` | — | `enum PullEvent`, `trait PullProgressReporter`, `struct CliProgressReporter`, `fn new`, `struct TuiProgressReporter` |
| `src/url.rs` | — | `fn base_url_to_host_root` |
