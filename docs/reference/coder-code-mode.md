# `coder-code-mode`

> Crate `lib` — dossier `coder-rs/code-mode`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (10)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/description.rs` | — | `const CODE_MODE_PRAGMA_PREFIX`, `enum CodeModeToolKind`, `struct ToolDefinition`, `struct ToolNamespaceDescription`, `struct ParsedExecSource`, `fn parse_exec_source`, `fn is_code_mode_nested_tool`, `fn build_exec_tool_description`, `fn build_wait_tool_description`, `fn normalize_code_mode_identifier`, `fn augment_tool_definition`, `fn enabled_tool_metadata`, `struct EnabledToolMetadata`, `fn render_code_mode_sample`, `fn render_json_schema_to_typescript` |
| `src/lib.rs` | — | `use description`, `use response`, `use runtime`, `use service`, `const PUBLIC_TOOL_NAME`, `const WAIT_TOOL_NAME` |
| `src/response.rs` | — | `enum ImageDetail`, `const DEFAULT_IMAGE_DETAIL`, `enum FunctionCallOutputContentItem` |
| `src/runtime/callbacks.rs` | — | — |
| `src/runtime/globals.rs` | — | — |
| `src/runtime/mod.rs` | — | `const DEFAULT_EXEC_YIELD_TIME_MS`, `const DEFAULT_WAIT_YIELD_TIME_MS`, `const DEFAULT_MAX_OUTPUT_TOKENS_PER_EXEC_CALL`, `struct ExecuteRequest`, `struct WaitRequest`, `struct WaitToPendingRequest`, `enum WaitOutcome`, `enum ExecuteToPendingOutcome`, `enum WaitToPendingOutcome`, `enum RuntimeResponse`, `struct CodeModeNestedToolCall` |
| `src/runtime/module_loader.rs` | — | — |
| `src/runtime/timers.rs` | — | — |
| `src/runtime/value.rs` | — | — |
| `src/service.rs` | — | `type CodeModeSessionResultFuture`, `type CodeModeSessionProviderFuture`, `type ToolInvocationFuture`, `type NotificationFuture`, `struct CellId`, `fn new`, `fn as_str`, `struct StartedCell`, `fn initial_response`, `trait CodeModeSessionDelegate`, `struct NoopCodeModeSessionDelegate`, `trait CodeModeSession`, `trait CodeModeSessionProvider`, `struct InProcessCodeModeSessionProvider`, `struct CodeModeService`, `fn with_delegate`, `fn execute`, `fn execute_to_pending`, `fn wait`, `fn terminate`, `fn wait_to_pending`, `fn shutdown` |
