# `app_test_support`

> Crate `bin` — dossier `coder-rs/app-server/tests/common`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (9)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `analytics_server.rs` | — | `fn start_analytics_events_server` |
| `auth_fixtures.rs` | — | `struct ChatGptAuthFixture`, `fn new`, `fn refresh_token`, `fn account_id`, `fn plan_type`, `fn chatgpt_user_id`, `fn chatgpt_account_id`, `fn email`, `fn last_refresh`, `fn claims`, `struct ChatGptIdTokenClaims`, `fn encode_id_token`, `fn write_chatgpt_auth` |
| `config.rs` | — | `fn write_mock_responses_config_toml`, `fn write_mock_responses_config_toml_with_chatgpt_base_url` |
| `lib.rs` | — | `use analytics_server`, `use auth_fixtures`, `use config`, `use core_test_support`, `use mock_model_server`, `use models_cache`, `use responses`, `use rollout`, `use test_app_server`, `fn to_response` |
| `mock_model_server.rs` | — | `fn create_mock_responses_server_sequence`, `fn create_mock_responses_server_sequence_unchecked`, `fn create_mock_responses_server_repeating_assistant` |
| `models_cache.rs` | — | `fn write_models_cache`, `fn write_models_cache_with_models` |
| `responses.rs` | — | `fn create_shell_command_sse_response`, `fn create_final_assistant_message_sse_response`, `fn create_apply_patch_sse_response`, `fn create_exec_command_sse_response`, `fn create_request_user_input_sse_response`, `fn create_request_permissions_sse_response` |
| `rollout.rs` | — | `fn rollout_path`, `fn create_fake_rollout`, `fn create_fake_rollout_with_token_usage`, `fn create_fake_rollout_with_source`, `fn create_fake_parented_rollout_with_source`, `fn create_fake_rollout_with_text_elements` |
| `test_app_server.rs` | — | `struct TestAppServer`, `const DEFAULT_CLIENT_NAME`, `const DISABLE_PLUGIN_STARTUP_TASKS_ARG`, `fn new`, `fn new_without_managed_config`, `fn new_without_managed_config_with_env`, `fn new_with_plugin_startup_tasks`, `fn new_with_env_and_plugin_startup_tasks`, `fn new_with_args`, `fn new_with_env`, `fn new_with_program_and_env`, `fn initialize`, `fn initialize_with_client_info`, `fn initialize_with_capabilities`, `fn send_get_auth_status_request`, `fn send_get_conversation_summary_request`, `fn send_get_account_rate_limits_request`, `fn send_add_credits_nudge_email_request`, `fn send_get_account_request`, `fn send_chatgpt_auth_tokens_login_request`, `fn send_feedback_upload_request`, `fn send_thread_start_request`, `fn send_thread_resume_request`, `fn send_thread_fork_request`, `fn send_thread_archive_request` … (+100) |
