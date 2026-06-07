# `coder-tools`

> Crate `lib` — dossier `coder-rs/tools`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Shared tool definitions and Responses API tool primitives that can live outside `coder-core`.

## Fichiers (31)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/code_mode.rs` | — | `fn augment_tool_spec_for_code_mode`, `fn tool_spec_to_code_mode_tool_definition`, `fn collect_code_mode_tool_definitions`, `fn collect_code_mode_exec_prompt_tool_definitions`, `fn code_mode_name_for_tool_name` |
| `src/code_mode_tests.rs` | _tests_ | — |
| `src/dynamic_tool.rs` | — | `fn parse_dynamic_tool` |
| `src/dynamic_tool_tests.rs` | _tests_ | — |
| `src/function_call_error.rs` | — | `enum FunctionCallError` |
| `src/image_detail.rs` | — | `fn can_request_original_image_detail`, `fn normalize_output_image_detail`, `fn sanitize_original_image_detail` |
| `src/image_detail_tests.rs` | _tests_ | — |
| `src/json_schema.rs` | — | `enum JsonSchemaPrimitiveType`, `enum JsonSchemaType`, `struct JsonSchema`, `fn any_of`, `fn boolean`, `fn string`, `fn number`, `fn integer`, `fn null`, `fn string_enum`, `fn array`, `fn object`, `enum AdditionalProperties`, `fn parse_tool_input_schema`, `fn parse_tool_input_schema_without_compaction` |
| `src/json_schema_tests.rs` | _tests_ | — |
| `src/lib.rs` | Shared tool definitions and Responses API tool primitives that can live outside `coder-core`. | `use code_mode`, `use coder_protocol`, `use dynamic_tool`, `use function_call_error`, `use image_detail`, `use json_schema`, `use mcp_tool`, `use request_plugin_install`, `use response_history`, `use responses_api`, `use tool_call`, `use tool_config`, `use tool_definition`, `use tool_discovery`, `use tool_executor`, `use tool_output`, `use tool_payload`, `use tool_search`, `use tool_spec` |
| `src/mcp_tool.rs` | — | `fn parse_mcp_tool`, `fn mcp_call_tool_result_output_schema` |
| `src/mcp_tool_tests.rs` | _tests_ | — |
| `src/request_plugin_install.rs` | — | `const REQUEST_PLUGIN_INSTALL_APPROVAL_KIND_VALUE`, `const REQUEST_PLUGIN_INSTALL_PERSIST_KEY`, `const REQUEST_PLUGIN_INSTALL_PERSIST_ALWAYS_VALUE`, `struct RequestPluginInstallArgs`, `struct RequestPluginInstallResult`, `struct RequestPluginInstallMeta`, `fn build_request_plugin_install_elicitation_request`, `fn all_requested_connectors_picked_up`, `fn verified_connector_install_completed` |
| `src/request_plugin_install_tests.rs` | _tests_ | — |
| `src/response_history.rs` | — | `fn retain_tail_from_last_n_user_messages`, `fn truncate_assistant_output_text_to_token_budget` |
| `src/responses_api.rs` | — | `struct FreeformTool`, `struct FreeformToolFormat`, `struct ResponsesApiTool`, `enum LoadableToolSpec`, `struct ResponsesApiNamespace`, `fn default_namespace_description`, `enum ResponsesApiNamespaceTool`, `fn dynamic_tool_to_responses_api_tool`, `fn coalesce_loadable_tool_specs`, `fn mcp_tool_to_responses_api_tool`, `fn mcp_tool_to_deferred_responses_api_tool`, `fn tool_definition_to_responses_api_tool` |
| `src/responses_api_tests.rs` | _tests_ | — |
| `src/tool_call.rs` | — | `struct ConversationHistory`, `fn new`, `fn items`, `type TurnItemEmissionFuture`, `enum ExtensionTurnItem`, `trait TurnItemEmitter`, `struct NoopTurnItemEmitter`, `struct ToolCall`, `fn function_arguments` |
| `src/tool_config.rs` | — | `enum ShellCommandBackendConfig`, `enum UnifiedExecFeatureMode`, `enum ToolUserShellType`, `fn request_user_input_available_modes`, `fn shell_command_backend_for_features`, `fn unified_exec_feature_mode_for_features`, `fn shell_type_for_model_and_features`, `enum UnifiedExecShellMode`, `struct ZshForkConfig`, `fn for_session`, `enum ToolEnvironmentMode`, `fn from_count`, `fn has_environment` |
| `src/tool_config_tests.rs` | _tests_ | — |
| `src/tool_definition.rs` | — | `struct ToolDefinition`, `fn renamed`, `fn into_deferred` |
| `src/tool_definition_tests.rs` | _tests_ | — |
| `src/tool_discovery.rs` | — | `const TOOL_SEARCH_TOOL_NAME`, `const TOOL_SEARCH_DEFAULT_LIMIT`, `const LIST_AVAILABLE_PLUGINS_TO_INSTALL_TOOL_NAME`, `const REQUEST_PLUGIN_INSTALL_TOOL_NAME`, `struct ToolSearchSourceInfo`, `enum DiscoverableToolType`, `enum DiscoverableToolAction`, `enum DiscoverableTool`, `fn tool_type`, `fn id`, `fn name`, `fn install_url`, `fn filter_request_plugin_install_discoverable_tools_for_client`, `struct DiscoverablePluginInfo`, `struct RequestPluginInstallEntry`, `struct ListAvailablePluginsToInstallResult`, `fn collect_request_plugin_install_entries` |
| `src/tool_discovery_tests.rs` | _tests_ | — |
| `src/tool_executor.rs` | — | `enum ToolExposure`, `fn is_direct`, `trait ToolExecutor` |
| `src/tool_output.rs` | — | `trait ToolOutput`, `struct JsonToolOutput`, `fn new`, `fn with_success` |
| `src/tool_payload.rs` | — | `enum ToolPayload`, `fn log_payload` |
| `src/tool_search.rs` | — | `struct ToolSearchEntry`, `struct ToolSearchInfo`, `fn from_tool_spec`, `fn from_spec`, `fn default_tool_search_text` |
| `src/tool_spec.rs` | — | `enum ToolSpec`, `fn name`, `fn create_tools_json_for_responses_api`, `struct ResponsesApiWebSearchFilters`, `struct ResponsesApiWebSearchUserLocation` |
| `src/tool_spec_tests.rs` | _tests_ | — |
| `tests/json_schema_policy_fixtures.rs` | _tests_ | — |
