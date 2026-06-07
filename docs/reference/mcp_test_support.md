# `mcp_test_support`

> Crate `bin` — dossier `coder-rs/mcp-server/tests/common`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (4)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `lib.rs` | — | `use core_test_support`, `use mcp_process`, `use mock_model_server`, `use responses`, `fn to_response` |
| `mcp_process.rs` | — | `struct McpProcess`, `fn new`, `fn new_with_env`, `fn initialize`, `fn send_codex_tool_call`, `fn send_response`, `fn read_stream_until_request_message`, `fn read_stream_until_response_message`, `fn read_stream_until_legacy_task_complete_notification` |
| `mock_model_server.rs` | — | `fn create_mock_responses_server` |
| `responses.rs` | — | `fn create_shell_command_sse_response`, `fn create_final_assistant_message_sse_response`, `fn create_apply_patch_sse_response` |
