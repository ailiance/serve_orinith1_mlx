# `coder-skills-extension`

> Crate `lib` — dossier `coder-rs/ext/skills`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (9)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/catalog.rs` | — | `enum SkillSourceKind`, `fn custom`, `struct SkillAuthority`, `fn new`, `struct SkillPackageId`, `struct SkillResourceId`, `struct SkillCatalogEntry`, `fn with_short_description`, `fn with_display_path`, `fn with_dependencies`, `fn disabled`, `fn hidden_from_prompt`, `struct SkillCatalog`, `fn extend`, `fn push_entry`, `struct SkillReadResult`, `struct SkillSearchResult`, `struct SkillSearchMatch`, `struct SkillProviderError`, `type SkillProviderResult` |
| `src/extension.rs` | — | `fn install`, `fn install_with_providers` |
| `src/lib.rs` | — | `mod catalog`, `mod provider`, `use extension`, `use sources` |
| `src/provider.rs` | — | `struct SkillListQuery`, `struct SkillReadRequest`, `struct SkillSearchRequest`, `type SkillProviderFuture`, `trait SkillProvider` |
| `src/render.rs` | — | — |
| `src/selection.rs` | — | — |
| `src/sources.rs` | — | `struct SkillProviderSource`, `fn new`, `fn host`, `fn executor`, `fn remote`, `struct SkillProviders`, `fn with_provider`, `fn with_host_provider`, `fn with_executor_provider`, `fn with_remote_provider`, `fn search` |
| `src/state.rs` | — | — |
| `tests/skills_extension.rs` | _tests_ | — |
