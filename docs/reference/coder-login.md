# `coder-login`

> Crate `lib` — dossier `coder-rs/login`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (25)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/auth/agent_identity.rs` | — | `struct AgentIdentityAuth`, `fn load`, `fn record`, `fn process_task_id`, `fn account_id`, `fn chatgpt_user_id`, `fn email`, `fn plan_type`, `fn is_fedramp_account` |
| `src/auth/auth_tests.rs` | _tests_ | — |
| `src/auth/default_client.rs` | Default Coder HTTP client: shared `User-Agent`, `originator`, optional residency header, and reqwest/`CoderHttpClient` construction. Use [`crate::default_client`] or [`coder_login::default_client`] from other crates in this workspace. | `use coder_client`, `static USER_AGENT_SUFFIX`, `const DEFAULT_ORIGINATOR`, `const AILIANCE_CODER_INTERNAL_ORIGINATOR_OVERRIDE_ENV_VAR`, `const RESIDENCY_HEADER_NAME`, `use coder_config`, `struct Originator`, `enum SetOriginatorError`, `fn set_default_originator`, `fn set_default_client_residency_requirement`, `fn originator`, `fn is_first_party_originator`, `fn is_first_party_chat_originator`, `fn get_codex_user_agent`, `fn create_client`, `fn build_reqwest_client`, `fn try_build_reqwest_client`, `fn default_headers` |
| `src/auth/default_client_tests.rs` | _tests_ | — |
| `src/auth/error.rs` | — | `use coder_protocol` |
| `src/auth/external_bearer.rs` | — | — |
| `src/auth/manager.rs` | — | `use crate`, `enum CoderAuth`, `struct ApiKeyAuth`, `struct ChatgptAuth`, `struct ChatgptAuthTokens`, `const REFRESH_TOKEN_URL_OVERRIDE_ENV_VAR`, `const REVOKE_TOKEN_URL_OVERRIDE_ENV_VAR`, `enum RefreshTokenError`, `struct ExternalAuthTokens`, `struct ExternalAuthChatgptMetadata`, `fn access_token_only`, `fn chatgpt`, `fn chatgpt_metadata`, `enum ExternalAuthRefreshReason`, `struct ExternalAuthRefreshContext`, `trait ExternalAuth`, `fn failed_reason`, `fn from_auth_storage`, `fn from_agent_identity_jwt`, `fn auth_mode`, `fn api_auth_mode`, `fn is_api_key_auth`, `fn is_chatgpt_auth`, `fn uses_codex_backend`, `fn is_external_chatgpt_tokens` … (+60) |
| `src/auth/mod.rs` | — | `mod default_client`, `mod error`, `use error`, `use manager` |
| `src/auth/revoke.rs` | Best-effort OAuth token revocation for managed auth cleanup. Managed ChatGPT auth stores OAuth tokens locally. Cleanup attempts to revoke the refresh token, falling back to the access token when no refresh token is available, and callers still complete their primary work if the revoke request fails. | — |
| `src/auth/storage.rs` | — | `struct AuthDotJson`, `struct AgentIdentityAuthRecord` |
| `src/auth/storage_tests.rs` | _tests_ | — |
| `src/auth/util.rs` | — | — |
| `src/auth_env_telemetry.rs` | — | `struct AuthEnvTelemetry`, `fn to_otel_metadata`, `fn collect_auth_env_telemetry` |
| `src/device_code_auth.rs` | — | `struct DeviceCode`, `fn request_device_code`, `fn complete_device_code_login`, `fn run_device_code_login` |
| `src/lib.rs` | — | `mod auth`, `mod auth_env_telemetry`, `mod token_data`, `use coder_client`, `use coder_config`, `use device_code_auth`, `use server`, `use auth`, `use auth_env_telemetry`, `use token_data` |
| `src/pkce.rs` | — | `struct PkceCodes`, `fn generate_pkce` |
| `src/server.rs` | Local OAuth callback server for CLI login. This module runs the short-lived localhost server used by interactive sign-in. The callback flow has two competing responsibilities: - preserve enough backend and transport detail for developers, sysadmins, and support   engineers to diagnose failed sign-ins - avoid persisting secrets or sensitive URL/query data into normal application logs This module therefore keeps the user-facing error path and the structured-log path separate. Returned `io::Error` values still carry the detail needed by CLI/browser callers, while structured logs only emit explicitly reviewed fields plus redacted URL/error values. | `struct ServerOptions`, `fn new`, `struct LoginServer`, `fn block_until_done`, `fn cancel`, `fn cancel_handle`, `struct ShutdownHandle`, `fn shutdown`, `fn run_login_server` |
| `src/token_data.rs` | — | `struct TokenData`, `struct IdTokenInfo`, `fn get_chatgpt_plan_type`, `fn get_chatgpt_plan_type_raw`, `fn is_workspace_account`, `fn is_fedramp_account`, `enum IdTokenInfoError`, `fn parse_jwt_expiration`, `fn parse_chatgpt_jwt_claims` |
| `src/token_data_tests.rs` | _tests_ | — |
| `tests/all.rs` | _tests_ | — |
| `tests/suite/auth_refresh.rs` | _tests_ | — |
| `tests/suite/device_code_login.rs` | _tests_ | — |
| `tests/suite/login_server_e2e.rs` | _tests_ | — |
| `tests/suite/logout.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
