# `coder-mcp-server`

> Crate `lib` — dossier `coder-rs/mcp-server`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Prototype MCP server.

## Fichiers (15)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/coder_tool_config.rs` | Configuration object accepted by the `coder` MCP tool-call. | `struct CoderToolCallParam`, `enum CoderToolCallApprovalPolicy`, `enum CoderToolCallSandboxMode`, `fn into_config`, `struct CoderToolCallReplyParam` |
| `src/coder_tool_runner.rs` | Asynchronous worker that executes a **Coder** tool-call inside a spawned Tokio task. Separated from `message_processor.rs` to keep that file small and to make future feature-growth easier to manage. | `fn run_codex_tool_session`, `fn run_codex_tool_session_reply` |
| `src/exec_approval.rs` | — | `struct ExecApprovalElicitRequestParams`, `struct ExecApprovalResponse` |
| `src/lib.rs` | Prototype MCP server. | `use crate`, `fn run_main` |
| `src/main.rs` | — | — |
| `src/message_processor.rs` | — | — |
| `src/outgoing_message.rs` | — | — |
| `src/patch_approval.rs` | — | `struct PatchApprovalElicitRequestParams`, `struct PatchApprovalResponse` |
| `tests/all.rs` | _tests_ | — |
| `tests/common/lib.rs` | _tests_ | — |
| `tests/common/mcp_process.rs` | _tests_ | — |
| `tests/common/mock_model_server.rs` | _tests_ | — |
| `tests/common/responses.rs` | _tests_ | — |
| `tests/suite/coder_tool.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
