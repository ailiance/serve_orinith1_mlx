# `coder-cloud-tasks-client`

> Crate `lib` — dossier `coder-rs/cloud-tasks-client`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (3)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/api.rs` | — | `type Result`, `enum CloudTaskError`, `struct TaskId`, `enum TaskStatus`, `struct TaskSummary`, `enum AttemptStatus`, `struct TurnAttempt`, `enum ApplyStatus`, `struct ApplyOutcome`, `struct CreatedTask`, `struct TaskListPage`, `struct DiffSummary`, `struct TaskText`, `trait CloudBackend` |
| `src/http.rs` | — | `struct HttpClient`, `fn new`, `fn with_user_agent`, `fn with_auth_provider`, `fn with_chatgpt_account_id` |
| `src/lib.rs` | — | `use api`, `use http` |
