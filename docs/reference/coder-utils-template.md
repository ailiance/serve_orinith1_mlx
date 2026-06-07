# `coder-utils-template`

> Crate `lib` — dossier `coder-rs/utils/template`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Minimal strict templating for prompt and text assets. Supported syntax: - `{{ name }}` placeholder interpolation - `{{{{` for a literal `{{` - `}}}}` for a literal `}}`

## Fichiers (1)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | Minimal strict templating for prompt and text assets. Supported syntax: - `{{ name }}` placeholder interpolation - `{{{{` for a literal `{{` - `}}}}` for a literal `}}` | `enum TemplateParseError`, `enum TemplateRenderError`, `enum TemplateError`, `struct Template`, `fn parse`, `fn placeholders`, `fn render` |
