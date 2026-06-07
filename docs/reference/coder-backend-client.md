# `coder-backend-client`

> Crate `lib` — dossier `coder-rs/backend-client`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (3)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/client.rs` | — | `enum RequestError`, `fn status`, `fn is_unauthorized`, `enum AddCreditsNudgeCreditType`, `enum PathStyle`, `fn from_base_url`, `struct Client`, `fn new`, `fn from_auth`, `fn with_auth_provider`, `fn with_user_agent`, `fn with_chatgpt_account_id`, `fn with_fedramp_routing_header`, `fn with_path_style`, `fn get_rate_limits`, `fn get_rate_limits_many`, `fn get_accounts_check`, `fn send_add_credits_nudge_email`, `fn list_tasks`, `fn get_task_details`, `fn get_task_details_with_body`, `fn list_sibling_turns`, `fn get_config_bundle`, `fn create_task` |
| `src/lib.rs` | — | `use client`, `use types` |
| `src/types.rs` | — | `use coder_backend_openapi_models`, `struct AccountsCheckResponse`, `struct AccountEntry`, `struct CodeTaskDetailsResponse`, `struct Turn`, `struct TurnItem`, `enum ContentFragment`, `struct StructuredContent`, `struct DiffPayload`, `struct Worklog`, `struct WorklogMessage`, `struct Author`, `struct WorklogContent`, `struct TurnError`, `trait CodeTaskDetailsResponseExt`, `struct TurnAttemptsSiblingTurnsResponse` |
