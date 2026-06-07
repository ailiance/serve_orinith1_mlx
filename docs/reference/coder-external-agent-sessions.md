# `coder-external-agent-sessions`

> Crate `lib` — dossier `coder-rs/external-agent-sessions`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Parsing and export helpers for external-agent session histories.

## Fichiers (5)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/detect.rs` | — | `fn detect_recent_sessions` |
| `src/export.rs` | — | `fn load_session_for_import` |
| `src/ledger.rs` | — | `fn has_current_session_been_imported`, `fn record_imported_session` |
| `src/lib.rs` | Parsing and export helpers for external-agent session histories. | `use detect`, `use export`, `use ledger`, `use records`, `struct ExternalAgentSessionMigration`, `struct ImportedExternalAgentSession`, `struct PendingSessionImport`, `enum PrepareSessionImportsError`, `fn prepare_pending_session_imports`, `fn prepare_validated_session_imports` |
| `src/records.rs` | — | `struct SessionSummary`, `fn summarize_session` |
