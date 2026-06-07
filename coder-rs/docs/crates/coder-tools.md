# coder-tools

> Crate pivot pour la mécanique d'outil côté hôte : définit les contrats
> exécutables (`ToolExecutor`, `ToolOutput`, `ToolCall`), les schémas Responses
> API (`ToolSpec`, `JsonSchema`, `ResponsesApiTool`…), les adaptateurs MCP /
> outils dynamiques, la découverte et l'installation de plugins, ainsi que les
> utilitaires de configuration shell et d'historique de conversation.

| | |
|---|---|
| **Couche** | 8 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-tools` regroupe la **machinerie d'outil côté hôte** partageable entre
plusieurs consommateurs du workspace, sans inclure l'orchestration de session,
le flux d'approbation ni le runtime d'exécution de `coder-core`.

Responsabilités principales :

- **Contrat exécutable** : trait `ToolExecutor<Invocation>` (async, dyn-safe),
  enum `ToolExposure` (Direct / Deferred / DirectModelOnly / Hidden), struct
  `ToolCall` (point d'entrée d'un appel) et trait `ToolOutput` (sortie
  model-facing avec hooks `PostToolUse`).
- **Modèles Responses API** : `ToolSpec` (enum sérialisée comme outil OpenAI),
  `ResponsesApiTool`, `ResponsesApiNamespace`, `LoadableToolSpec`,
  `FreeformTool`.
- **JSON Schema** : `JsonSchema` (sous-ensemble structuré), parsing /
  sanitisation / compaction de grands schémas, élagage des définitions non
  atteignables.
- **Adaptateurs** : `parse_mcp_tool` (rmcp → `ToolDefinition`),
  `parse_dynamic_tool` (`DynamicToolSpec` → `ToolDefinition`),
  `tool_definition_to_responses_api_tool`.
- **Code-mode** : augmentation des descriptions d'outils avec des exemples
  d'appel code-mode, conversion `ToolSpec` → `CodeModeToolDefinition`.
- **Découverte et installation de plugins** : `DiscoverableTool`,
  `DiscoverablePluginInfo`, `RequestPluginInstallEntry`,
  `build_request_plugin_install_elicitation_request`.
- **Configuration shell** : `ShellCommandBackendConfig`,
  `UnifiedExecFeatureMode`, `ToolUserShellType`, `ZshForkConfig`,
  `ToolEnvironmentMode`, fonctions de résolution par feature flags.
- **Historique de conversation** : `retain_tail_from_last_n_user_messages`,
  `truncate_assistant_output_text_to_token_budget`.
- **Recherche d'outils** : `ToolSearchEntry`, `ToolSearchInfo`,
  `default_tool_search_text`.
- **Détail d'image** : `normalize_output_image_detail`,
  `sanitize_original_image_detail`, `can_request_original_image_detail`.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas l'exécution des outils shell, patch, MCP, etc.
  (c'est `coder-core` / les crates d'extension).
- Elle ne contient pas la logique de session, d'approbation, de tour ou de
  contexte agent.
- Elle n'effectue pas d'I/O réseau ni de lecture de fichiers.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-app-server-protocol` — `AppInfo`, types d'élicitation MCP
    (`McpServerElicitationRequestParams`, `McpElicitationSchema`…).
  - `coder-code-mode` — `CodeModeToolDefinition`, `CodeModeToolKind`,
    `augment_tool_definition`, `is_code_mode_nested_tool`.
  - `coder-features` — `Feature`, `Features` (résolution des feature flags
    shell/exec).
  - `coder-protocol` — `ToolName`, `DynamicToolSpec`, `TruncationPolicy`,
    `ResponseItem`, `ContentItem`, `ImageDetail`, `ModelInfo`…
  - `coder-utils-absolute-path` — `AbsolutePathBuf` (chemins shell).
  - `coder-utils-output-truncation` — `TruncationPolicy`, `approx_token_count`,
    `truncate_text`.
  - `coder-utils-pty` — `conpty_supported` (détection ConPTY Windows).
  - `coder-utils-string` — `take_bytes_at_char_boundary` (aperçu télémétrie).
- **Dépendances externes notables** :
  - `async-trait` — `#[async_trait]` sur `ToolExecutor`.
  - `jsonptr` + `urlencoding` — résolution des `$ref` locaux dans les schémas.
  - `rmcp` (features `base64`, `macros`, `schemars`, `server`) — types MCP
    (`rmcp::model::Tool`).
  - `serde` + `serde_json` — sérialisation de tous les modèles.
  - `thiserror` — `FunctionCallError`.
  - `tracing` — warnings dans `UnifiedExecShellMode::for_session`.
- **Dépendances dev** :
  - `coder-utils-cargo-bin` — tests d'intégration.
  - `pretty_assertions` — assertions de tests lisibles.
- **Crates dépendantes** (qui utilisent `coder-tools`) :
  `coder-app-server`, `coder-core`, `coder-extension-api`,
  `coder-goal-extension`, `coder-image-generation-extension`,
  `coder-memories-extension`, `coder-web-search-extension`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique : déclare tous les modules privés et réexporte l'API à plat. |
| `code_mode` | privé | Augmentation des `ToolSpec` avec exemples code-mode ; collecte des `CodeModeToolDefinition` ; calcul du nom code-mode d'un `ToolName`. |
| `dynamic_tool` | privé | `parse_dynamic_tool` : `DynamicToolSpec` → `ToolDefinition`. |
| `function_call_error` | privé | `FunctionCallError` (enum `RespondToModel` / `Fatal`). |
| `image_detail` | privé | Normalisation et sanitisation du détail d'image selon les capacités du modèle. |
| `json_schema` | privé | `JsonSchema`, `JsonSchemaType`, `JsonSchemaPrimitiveType`, `AdditionalProperties` ; parsing, sanitisation, compaction et élagage de schémas. |
| `mcp_tool` | privé | `parse_mcp_tool` : `rmcp::model::Tool` → `ToolDefinition` ; `mcp_call_tool_result_output_schema`. |
| `request_plugin_install` | privé | Types et helpers d'installation de plugin : `RequestPluginInstallArgs`, `RequestPluginInstallResult`, `RequestPluginInstallMeta`, `build_request_plugin_install_elicitation_request`, `verified_connector_install_completed`. |
| `response_history` | privé | `retain_tail_from_last_n_user_messages`, `truncate_assistant_output_text_to_token_budget`. |
| `responses_api` | privé | `ResponsesApiTool`, `ResponsesApiNamespace`, `ResponsesApiNamespaceTool`, `LoadableToolSpec`, `FreeformTool`, `FreeformToolFormat` ; fonctions de conversion et de coalescence. |
| `tool_call` | privé | `ToolCall`, `ConversationHistory`, `TurnItemEmitter`, `NoopTurnItemEmitter`, `ExtensionTurnItem`, `TurnItemEmissionFuture`. |
| `tool_config` | privé | `ShellCommandBackendConfig`, `UnifiedExecFeatureMode`, `UnifiedExecShellMode`, `ZshForkConfig`, `ToolUserShellType`, `ToolEnvironmentMode` ; résolution par feature flags et modèle. |
| `tool_definition` | privé | `ToolDefinition` (métadonnées + schémas) ; `renamed`, `into_deferred`. |
| `tool_discovery` | privé | `DiscoverableTool`, `DiscoverablePluginInfo`, `DiscoverableToolType`, `DiscoverableToolAction`, `RequestPluginInstallEntry`, `ListAvailablePluginsToInstallResult` ; constantes de noms d'outils. |
| `tool_executor` | privé | Trait `ToolExecutor<Invocation>`, enum `ToolExposure`. |
| `tool_output` | privé | Trait `ToolOutput`, impl `JsonToolOutput`, impl pour `coder_protocol::mcp::CallToolResult` ; aperçu télémétrie. |
| `tool_payload` | privé | `ToolPayload` (`Function` / `ToolSearch` / `Custom`). |
| `tool_search` | privé | `ToolSearchEntry`, `ToolSearchInfo`, `default_tool_search_text` ; construction du texte de recherche depuis un `ToolSpec`. |
| `tool_spec` | privé | `ToolSpec` (enum sérialisée OpenAI), `ResponsesApiWebSearchFilters`, `ResponsesApiWebSearchUserLocation`, `create_tools_json_for_responses_api`. |
| Tests (`*_tests.rs`) | privé (`#[cfg(test)]`) | Un fichier de test par module logique : `code_mode_tests`, `dynamic_tool_tests`, `image_detail_tests`, `json_schema_tests`, `mcp_tool_tests`, `request_plugin_install_tests`, `responses_api_tests`, `tool_call` (inline), `tool_config_tests`, `tool_definition_tests`, `tool_discovery_tests`, `tool_spec_tests`, `response_history` (inline). |
| `tests/json_schema_policy_fixtures.rs` | privé (intégration) | Tests de politique de compaction de schéma sur des fixtures réelles (Google Calendar, Drive, Outlook, Notion, Slack). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits)

**`tool_executor`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum ToolExposure` | pub | `Direct`, `Deferred`, `DirectModelOnly`, `Hidden` — contrôle l'exposition initiale au modèle. |
| `impl ToolExposure` — `is_direct(self) -> bool` | pub | Vrai pour `Direct` et `DirectModelOnly`. |
| `trait ToolExecutor<Invocation>` | pub | Contrat runtime async pour les outils model-visible : `tool_name`, `spec`, `exposure`, `search_info`, `supports_parallel_tool_calls`, `handle`. |

**`tool_call`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ConversationHistory` | pub | Snapshot immuable de l'historique de réponse (Arc slice de `ResponseItem`). |
| `type TurnItemEmissionFuture<'a>` | pub | `Pin<Box<dyn Future<Output = ()> + Send + 'a>>`. |
| `enum ExtensionTurnItem` | pub | `WebSearch(WebSearchItem)`, `ImageGeneration(ImageGenerationItem)` — items visibles publiables par les outils d'extension. |
| `trait TurnItemEmitter` | pub | `emit_started`, `emit_completed` — capacité hôte pour émettre des turn-items visibles. |
| `struct NoopTurnItemEmitter` | pub | Implémentation no-op de `TurnItemEmitter` (Copy). |
| `struct ToolCall` | pub | Point d'entrée d'un appel outil : `turn_id`, `call_id`, `tool_name`, `model`, `truncation_policy`, `conversation_history`, `turn_item_emitter`, `payload`. |
| `impl ToolCall` — `function_arguments(&self) -> Result<&str, FunctionCallError>` | pub | Extrait les arguments JSON d'un payload `Function`. |

**`tool_output`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `trait ToolOutput` | pub | `log_preview`, `success_for_logging`, `to_response_item`, `post_tool_use_id`, `post_tool_use_input`, `post_tool_use_response`, `code_mode_result`. |
| `impl<T: ToolOutput> ToolOutput for Box<T>` | pub (blanket) | Délègue toutes les méthodes à `**self`. |
| `struct JsonToolOutput` | pub | Sortie JSON simple : `value: JsonValue`, `success: Option<bool>`. |
| `impl ToolOutput for JsonToolOutput` | pub | Produit un `FunctionCallOutput` ou `CustomToolCallOutput` selon le payload. |
| `impl ToolOutput for coder_protocol::mcp::CallToolResult` | pub | Produit un `McpToolCallOutput`. |
| `fn telemetry_preview(content: &str) -> String` | privé | Tronque à 2 Ko / 64 lignes avec notice. |
| `fn response_input_to_code_mode_result(response: ResponseInputItem) -> JsonValue` | privé | Convertit un `ResponseInputItem` en valeur JSON pour code-mode. |
| `fn content_items_to_code_mode_result(items: &[…]) -> JsonValue` | privé | Concatène textes et URL d'images non vides. |

**`tool_payload`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum ToolPayload` | pub | `Function { arguments: String }`, `ToolSearch { arguments: SearchToolCallParams }`, `Custom { input: String }`. |
| `impl ToolPayload` — `log_payload(&self) -> Cow<'_, str>` | pub | Renvoie la chaîne de log du payload. |

**`tool_definition`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ToolDefinition` | pub | `name`, `description`, `input_schema: JsonSchema`, `output_schema: Option<JsonValue>`, `defer_loading: bool`. |
| `impl ToolDefinition` — `renamed(self, name) -> Self` | pub | Remplace le nom. |
| `impl ToolDefinition` — `into_deferred(self) -> Self` | pub | Efface `output_schema` et active `defer_loading`. |

**`json_schema`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum JsonSchemaPrimitiveType` | pub | `String`, `Number`, `Boolean`, `Integer`, `Object`, `Array`, `Null`. |
| `enum JsonSchemaType` | pub | `Single(JsonSchemaPrimitiveType)`, `Multiple(Vec<…>)` — union de types JSON Schema. |
| `struct JsonSchema` | pub | Sous-ensemble JSON Schema : `schema_ref`, `schema_type`, `description`, `enum_values`, `items`, `properties`, `required`, `additional_properties`, `any_of`, `defs`, `definitions`. |
| `impl JsonSchema` — constructeurs | pub | `any_of`, `boolean`, `string`, `number`, `integer`, `null`, `string_enum`, `array`, `object`; `typed` (privé). |
| `enum AdditionalProperties` | pub | `Boolean(bool)`, `Schema(Box<JsonSchema>)`. |
| `enum DefinitionTraversal` | privé | `Include` / `Skip` — contrôle le parcours des tables de définitions. |
| `struct DefinitionPointer` | privé | `table: &'static str`, `name: String` — pointeur vers une définition locale. |
| `type LargeSchemaCompactionPass` | privé | `fn(&mut JsonValue)` — type des passes de compaction. |

**`responses_api`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct FreeformTool` | pub | `name`, `description`, `format: FreeformToolFormat`. |
| `struct FreeformToolFormat` | pub | `type_`, `syntax`, `definition`. |
| `struct ResponsesApiTool` | pub | `name`, `description`, `strict: bool`, `defer_loading: Option<bool>`, `parameters: JsonSchema`, `output_schema: Option<Value>` (skip). |
| `enum LoadableToolSpec` | pub | `Function(ResponsesApiTool)`, `Namespace(ResponsesApiNamespace)` — spécification chargeable à la demande. |
| `struct ResponsesApiNamespace` | pub | `name`, `description`, `tools: Vec<ResponsesApiNamespaceTool>`. |
| `enum ResponsesApiNamespaceTool` | pub | `Function(ResponsesApiTool)`. |

**`tool_spec`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum ToolSpec` | pub | `Function(ResponsesApiTool)`, `Namespace(ResponsesApiNamespace)`, `ToolSearch { execution, description, parameters }`, `ImageGeneration { output_format }`, `WebSearch { external_web_access?, filters?, user_location?, search_context_size?, search_content_types? }`, `Freeform(FreeformTool)`. |
| `impl ToolSpec` — `name(&self) -> &str` | pub | Nom de la variante pour dispatch. |
| `impl From<LoadableToolSpec> for ToolSpec` | pub | Conversion directe. |
| `struct ResponsesApiWebSearchFilters` | pub | `allowed_domains: Option<Vec<String>>`. |
| `struct ResponsesApiWebSearchUserLocation` | pub | `type_`, `country?`, `region?`, `city?`, `timezone?`. |

**`tool_search`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ToolSearchEntry` | pub | `search_text: String`, `output: LoadableToolSpec`. |
| `struct ToolSearchInfo` | pub | `entry: ToolSearchEntry`, `source_info: Option<ToolSearchSourceInfo>`. |
| `impl ToolSearchInfo` — `from_tool_spec`, `from_spec` | pub | Construction depuis un `ToolSpec` (marque `defer_loading`, efface `output_schema`). |

**`tool_discovery`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ToolSearchSourceInfo` | pub | `name: String`, `description: Option<String>`. |
| `enum DiscoverableToolType` | pub | `Connector`, `Plugin`. |
| `enum DiscoverableToolAction` | pub | `Install`, `Enable`. |
| `enum DiscoverableTool` | pub | `Connector(Box<AppInfo>)`, `Plugin(Box<DiscoverablePluginInfo>)`. |
| `impl DiscoverableTool` | pub | `tool_type`, `id`, `name`, `install_url`. |
| `impl From<AppInfo> for DiscoverableTool` | pub | — |
| `impl From<DiscoverablePluginInfo> for DiscoverableTool` | pub | — |
| `struct DiscoverablePluginInfo` | pub | `id`, `name`, `description?`, `has_skills`, `mcp_server_names`, `app_connector_ids`. |
| `struct RequestPluginInstallEntry` | pub | Entrée sérialisable pour la liste des plugins installables. |
| `struct ListAvailablePluginsToInstallResult` | pub | `tools: Vec<RequestPluginInstallEntry>`. |

**`request_plugin_install`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RequestPluginInstallArgs` | pub | `tool_type`, `action_type`, `tool_id`, `suggest_reason` — arguments désérialisés de l'appel outil. |
| `struct RequestPluginInstallResult` | pub | `completed`, `user_confirmed`, `tool_type`, `action_type`, `tool_id`, `tool_name`, `suggest_reason`. |
| `struct RequestPluginInstallMeta<'a>` | pub | Métadonnées d'élicitation sérialisées dans le JSON d'approbation. |

**`tool_config`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum ShellCommandBackendConfig` | pub | `Classic`, `ZshFork`. |
| `enum UnifiedExecFeatureMode` | pub | `Disabled`, `Direct`, `ZshFork`. |
| `enum ToolUserShellType` | pub | `Zsh`, `Bash`, `PowerShell`, `Sh`, `Cmd`. |
| `enum UnifiedExecShellMode` | pub | `Direct`, `ZshFork(ZshForkConfig)`. |
| `struct ZshForkConfig` | pub | `shell_zsh_path: AbsolutePathBuf`, `main_execve_wrapper_exe: AbsolutePathBuf`. |
| `impl UnifiedExecShellMode` — `for_session(…) -> Self` | pub | Résout le mode runtime selon feature flags, shell utilisateur et chemins. |
| `enum ToolEnvironmentMode` | pub | `None`, `Single`, `Multiple`. |
| `impl ToolEnvironmentMode` | pub | `from_count(count) -> Self`, `has_environment(self) -> bool`. |

**`image_detail`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| (types réexportés depuis `coder-protocol`) | — | Fonctions uniquement — voir §4.2. |

**`function_call_error`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum FunctionCallError` | pub | `RespondToModel(String)`, `Fatal(String)` — erreurs retournées par `ToolExecutor::handle`. |

### 4.2 Fonctions et méthodes (modules)

**`json_schema`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `parse_tool_input_schema(input_schema: &JsonValue) -> Result<JsonSchema, serde_json::Error>` | pub | Prépare + compacte + désérialise. |
| `parse_tool_input_schema_without_compaction(input_schema: &JsonValue) -> Result<JsonSchema, serde_json::Error>` | pub | Prépare + désérialise sans compaction. |
| `compact_large_tool_schema(value: &mut JsonValue)` | privée | 3 passes progressivement destructives si > 4 000 octets. |
| `sanitize_json_schema(value: &mut JsonValue)` | privée | Normalise `type`, `const`→`enum`, infère le type par heuristique, vide les objets non reconnus. |
| `prune_unreachable_definitions(value: &mut JsonValue)` | privée | Élague les entrées `$defs`/`definitions` non référencées. |
| `strip_schema_descriptions(value: &mut JsonValue)` | privée | Passe 1 : supprime toutes les `description`. |
| `drop_schema_definitions(value: &mut JsonValue)` | privée | Passe 2 : réécrit les `$ref` locaux en `{}` puis supprime les tables. |
| `collapse_deep_schema_objects(value: &mut JsonValue, depth: usize)` | privée | Passe 3 : remplace les objets complexes au-delà de `MAX_COMPACT_TOOL_SCHEMA_DEPTH` = 2 par `{}`. |
| `parse_local_definition_ref(schema_ref: &str) -> Option<DefinitionPointer>` | privée | Décode un `#/$defs/Foo` en `DefinitionPointer` via `jsonptr` + `urlencoding`. |

**`responses_api`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `tool_definition_to_responses_api_tool(def: ToolDefinition) -> ResponsesApiTool` | pub | Convertit `ToolDefinition` → `ResponsesApiTool`. |
| `dynamic_tool_to_responses_api_tool(tool: &DynamicToolSpec) -> Result<ResponsesApiTool, serde_json::Error>` | pub | `DynamicToolSpec` → `ResponsesApiTool` via `parse_dynamic_tool`. |
| `mcp_tool_to_responses_api_tool(name: &ToolName, tool: &rmcp::model::Tool) -> Result<…>` | pub | `rmcp::model::Tool` → `ResponsesApiTool` (non-différé). |
| `mcp_tool_to_deferred_responses_api_tool(name, tool) -> Result<…>` | pub | Idem avec `defer_loading = true`. |
| `coalesce_loadable_tool_specs(specs) -> Vec<LoadableToolSpec>` | pub | Fusionne les `Namespace` de même nom dans une seule entrée. |
| `default_namespace_description(namespace_name: &str) -> String` | pub | `"Tools in the {name} namespace."`. |

**`mcp_tool`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `parse_mcp_tool(tool: &rmcp::model::Tool) -> Result<ToolDefinition, serde_json::Error>` | pub | Parse un outil MCP en `ToolDefinition` ; injecte `properties: {}` si absent. |
| `mcp_call_tool_result_output_schema(structured_content_schema: JsonValue) -> JsonValue` | pub | Construit le schéma de sortie MCP (`content`, `structuredContent`, `isError`, `_meta`). |

**`dynamic_tool`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `parse_dynamic_tool(tool: &DynamicToolSpec) -> Result<ToolDefinition, serde_json::Error>` | pub | Parse un outil dynamique en `ToolDefinition`. |

**`code_mode`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `augment_tool_spec_for_code_mode(spec: ToolSpec) -> ToolSpec` | pub | Augmente la description d'un `ToolSpec` avec l'exemple code-mode. |
| `tool_spec_to_code_mode_tool_definition(spec: &ToolSpec) -> Option<CodeModeToolDefinition>` | pub | Convertit un `ToolSpec` en `CodeModeToolDefinition` si c'est un outil imbriqué code-mode. |
| `collect_code_mode_tool_definitions<'a>(specs) -> Vec<CodeModeToolDefinition>` | pub | Collecte toutes les définitions code-mode (avec augmentation), triées et dédupliquées. |
| `collect_code_mode_exec_prompt_tool_definitions<'a>(specs) -> Vec<CodeModeToolDefinition>` | pub | Idem sans augmentation (pour le prompt exec). |
| `code_mode_name_for_tool_name(tool_name: &ToolName) -> String` | pub | `namespace__name` ou `namespace_name` selon la convention de séparateur. |
| `code_mode_tool_definitions_for_spec(spec: &ToolSpec) -> Vec<CodeModeToolDefinition>` | privé | Produit les définitions code-mode d'un `ToolSpec` (Function / Freeform / Namespace). |

**`tool_search`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `default_tool_search_text(tool_name: &ToolName, spec: &ToolSpec) -> String` | pub | Construit le texte de recherche : nom, variantes avec espaces, namespace, descriptions et noms de propriétés. |

**`tool_discovery`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `collect_request_plugin_install_entries(tools: &[DiscoverableTool]) -> Vec<RequestPluginInstallEntry>` | pub | Mappe `DiscoverableTool` → `RequestPluginInstallEntry`. |
| `filter_request_plugin_install_discoverable_tools_for_client(tools, client_name) -> Vec<DiscoverableTool>` | pub | Filtre les plugins (non-connectors) pour le client TUI. |

**`request_plugin_install`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `build_request_plugin_install_elicitation_request(server, thread_id, turn_id, args, reason, tool) -> McpServerElicitationRequestParams` | pub | Construit la requête d'élicitation MCP pour une demande d'installation. |
| `all_requested_connectors_picked_up(expected_ids, accessible) -> bool` | pub | Vérifie que tous les connecteurs demandés sont maintenant accessibles. |
| `verified_connector_install_completed(tool_id, accessible) -> bool` | pub | Vérifie qu'un connecteur donné est accessible après installation. |
| `build_request_plugin_install_meta<'a>(…) -> RequestPluginInstallMeta<'a>` | privé | Construit les métadonnées d'approbation. |

**`response_history`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `retain_tail_from_last_n_user_messages(items: &mut Vec<ResponseItem>, count: usize)` | pub | Tronque l'historique aux `count` derniers messages utilisateur (inclus) et supprime ce qui suit le plus récent. |
| `truncate_assistant_output_text_to_token_budget(items: &mut Vec<ResponseItem>, max_tokens: usize)` | pub | Tronque les `OutputText` des messages assistant pour tenir dans un budget de tokens partagé. |

**`image_detail`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `can_request_original_image_detail(model_info: &ModelInfo) -> bool` | pub | `model_info.supports_image_detail_original`. |
| `normalize_output_image_detail(model_info, detail: Option<ImageDetail>) -> Option<ImageDetail>` | pub | Remplace `Original` par `None` si le modèle ne le supporte pas. |
| `sanitize_original_image_detail(can_request_original: bool, items: &mut [FunctionCallOutputContentItem])` | pub | Remplace `Original` par `DEFAULT_IMAGE_DETAIL` dans les items si non supporté. |

**`tool_spec`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `create_tools_json_for_responses_api(tools: &[ToolSpec]) -> Result<Vec<Value>, serde_json::Error>` | pub | Sérialise une liste de `ToolSpec` en `Vec<serde_json::Value>`. |

**`tool_config`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `request_user_input_available_modes(features: &Features) -> Vec<ModeKind>` | pub | Filtre les modes de collaboration TUI autorisant `request_user_input`. |
| `shell_command_backend_for_features(features: &Features) -> ShellCommandBackendConfig` | pub | `Classic` ou `ZshFork` selon les feature flags. |
| `unified_exec_feature_mode_for_features(features: &Features) -> UnifiedExecFeatureMode` | pub | Détermine le mode unified-exec sans tenir compte du runtime (platform, shell). |
| `shell_type_for_model_and_features(model_info, features) -> ConfigShellToolType` | pub | Résout le type de shell final (ShellCommand / UnifiedExec / Disabled) en combinant modèle, feature flags et ConPTY. |
| `UnifiedExecShellMode::for_session(feature_mode, user_shell_type, shell_zsh_path?, main_execve_wrapper_exe?) -> Self` | pub | Résout le mode runtime session : `ZshFork` uniquement sous Unix + zsh + chemins valides. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `TOOL_SEARCH_TOOL_NAME` | pub `const &str` | `tool_discovery` | `"tool_search"` |
| `TOOL_SEARCH_DEFAULT_LIMIT` | pub `const usize` | `tool_discovery` | `8` |
| `LIST_AVAILABLE_PLUGINS_TO_INSTALL_TOOL_NAME` | pub `const &str` | `tool_discovery` | `"list_available_plugins_to_install"` |
| `REQUEST_PLUGIN_INSTALL_TOOL_NAME` | pub `const &str` | `tool_discovery` | `"request_plugin_install"` |
| `REQUEST_PLUGIN_INSTALL_APPROVAL_KIND_VALUE` | pub `const &str` | `request_plugin_install` | `"tool_suggestion"` |
| `REQUEST_PLUGIN_INSTALL_PERSIST_KEY` | pub `const &str` | `request_plugin_install` | `"persist"` |
| `REQUEST_PLUGIN_INSTALL_PERSIST_ALWAYS_VALUE` | pub `const &str` | `request_plugin_install` | `"always"` |
| `TUI_CLIENT_NAME` | privé `const &str` | `tool_discovery` | `"coder-tui"` |
| `MAX_COMPACT_TOOL_SCHEMA_BYTES` | privé `const usize` | `json_schema` | `4_000` — budget de taille pour la compaction |
| `MAX_COMPACT_TOOL_SCHEMA_DEPTH` | privé `const usize` | `json_schema` | `2` — profondeur max avant collapse |
| `DEFINITION_TABLE_KEYS` | privé `const [&str; 2]` | `json_schema` | `["$defs", "definitions"]` |
| `SCHEMA_CHILD_KEYS` | privé `const [&str; 2]` | `json_schema` | `["items", "anyOf"]` |
| `LARGE_SCHEMA_COMPACTION_PASSES` | privé `const &[LargeSchemaCompactionPass]` | `json_schema` | 3 passes : `strip_schema_descriptions`, `drop_schema_definitions`, `collapse_deep_schema_objects_from_root` |
| `TELEMETRY_PREVIEW_MAX_BYTES` | privé `const usize` | `tool_output` | `2 * 1024` |
| `TELEMETRY_PREVIEW_MAX_LINES` | privé `const usize` | `tool_output` | `64` |
| `TELEMETRY_PREVIEW_TRUNCATION_NOTICE` | privé `const &str` | `tool_output` | `"[... telemetry preview truncated ...]"` |

### 4.4 API publique exportée (`pub use`)

Tous les symboles suivants sont réexportés à plat depuis `lib.rs` :

| Réexport | Source |
|----------|--------|
| `augment_tool_spec_for_code_mode` | `code_mode` |
| `code_mode_name_for_tool_name` | `code_mode` |
| `collect_code_mode_exec_prompt_tool_definitions` | `code_mode` |
| `collect_code_mode_tool_definitions` | `code_mode` |
| `tool_spec_to_code_mode_tool_definition` | `code_mode` |
| `ToolName` | `coder_protocol::ToolName` |
| `parse_dynamic_tool` | `dynamic_tool` |
| `FunctionCallError` | `function_call_error` |
| `can_request_original_image_detail` | `image_detail` |
| `normalize_output_image_detail` | `image_detail` |
| `sanitize_original_image_detail` | `image_detail` |
| `AdditionalProperties` | `json_schema` |
| `JsonSchema` | `json_schema` |
| `JsonSchemaPrimitiveType` | `json_schema` |
| `JsonSchemaType` | `json_schema` |
| `parse_tool_input_schema` | `json_schema` |
| `parse_tool_input_schema_without_compaction` | `json_schema` |
| `mcp_call_tool_result_output_schema` | `mcp_tool` |
| `parse_mcp_tool` | `mcp_tool` |
| `REQUEST_PLUGIN_INSTALL_APPROVAL_KIND_VALUE` | `request_plugin_install` |
| `REQUEST_PLUGIN_INSTALL_PERSIST_ALWAYS_VALUE` | `request_plugin_install` |
| `REQUEST_PLUGIN_INSTALL_PERSIST_KEY` | `request_plugin_install` |
| `RequestPluginInstallArgs` | `request_plugin_install` |
| `RequestPluginInstallMeta` | `request_plugin_install` |
| `RequestPluginInstallResult` | `request_plugin_install` |
| `all_requested_connectors_picked_up` | `request_plugin_install` |
| `build_request_plugin_install_elicitation_request` | `request_plugin_install` |
| `verified_connector_install_completed` | `request_plugin_install` |
| `retain_tail_from_last_n_user_messages` | `response_history` |
| `truncate_assistant_output_text_to_token_budget` | `response_history` |
| `FreeformTool` | `responses_api` |
| `FreeformToolFormat` | `responses_api` |
| `LoadableToolSpec` | `responses_api` |
| `ResponsesApiNamespace` | `responses_api` |
| `ResponsesApiNamespaceTool` | `responses_api` |
| `ResponsesApiTool` | `responses_api` |
| `coalesce_loadable_tool_specs` | `responses_api` |
| `default_namespace_description` | `responses_api` |
| `dynamic_tool_to_responses_api_tool` | `responses_api` |
| `mcp_tool_to_deferred_responses_api_tool` | `responses_api` |
| `mcp_tool_to_responses_api_tool` | `responses_api` |
| `tool_definition_to_responses_api_tool` | `responses_api` |
| `ConversationHistory` | `tool_call` |
| `ExtensionTurnItem` | `tool_call` |
| `NoopTurnItemEmitter` | `tool_call` |
| `ToolCall` | `tool_call` |
| `TurnItemEmissionFuture` | `tool_call` |
| `TurnItemEmitter` | `tool_call` |
| `ShellCommandBackendConfig` | `tool_config` |
| `ToolEnvironmentMode` | `tool_config` |
| `ToolUserShellType` | `tool_config` |
| `UnifiedExecFeatureMode` | `tool_config` |
| `UnifiedExecShellMode` | `tool_config` |
| `ZshForkConfig` | `tool_config` |
| `request_user_input_available_modes` | `tool_config` |
| `shell_command_backend_for_features` | `tool_config` |
| `shell_type_for_model_and_features` | `tool_config` |
| `unified_exec_feature_mode_for_features` | `tool_config` |
| `ToolDefinition` | `tool_definition` |
| `DiscoverablePluginInfo` | `tool_discovery` |
| `DiscoverableTool` | `tool_discovery` |
| `DiscoverableToolAction` | `tool_discovery` |
| `DiscoverableToolType` | `tool_discovery` |
| `LIST_AVAILABLE_PLUGINS_TO_INSTALL_TOOL_NAME` | `tool_discovery` |
| `ListAvailablePluginsToInstallResult` | `tool_discovery` |
| `REQUEST_PLUGIN_INSTALL_TOOL_NAME` | `tool_discovery` |
| `RequestPluginInstallEntry` | `tool_discovery` |
| `TOOL_SEARCH_DEFAULT_LIMIT` | `tool_discovery` |
| `TOOL_SEARCH_TOOL_NAME` | `tool_discovery` |
| `ToolSearchSourceInfo` | `tool_discovery` |
| `collect_request_plugin_install_entries` | `tool_discovery` |
| `filter_request_plugin_install_discoverable_tools_for_client` | `tool_discovery` |
| `ToolExecutor` | `tool_executor` |
| `ToolExposure` | `tool_executor` |
| `JsonToolOutput` | `tool_output` |
| `ToolOutput` | `tool_output` |
| `ToolPayload` | `tool_payload` |
| `ToolSearchEntry` | `tool_search` |
| `ToolSearchInfo` | `tool_search` |
| `default_tool_search_text` | `tool_search` |
| `ResponsesApiWebSearchFilters` | `tool_spec` |
| `ResponsesApiWebSearchUserLocation` | `tool_spec` |
| `ToolSpec` | `tool_spec` |
| `create_tools_json_for_responses_api` | `tool_spec` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_tools (lib.rs — façade pub use)"]
        subgraph contrat["Contrat exécutable"]
            EXEC["tool_executor\nToolExecutor, ToolExposure"]
            CALL["tool_call\nToolCall, ConversationHistory\nTurnItemEmitter, ExtensionTurnItem"]
            OUT["tool_output\nToolOutput, JsonToolOutput"]
            PAY["tool_payload\nToolPayload"]
        end

        subgraph spec["Modèles Responses API"]
            TSPEC["tool_spec\nToolSpec (Function/Namespace/\nToolSearch/ImageGeneration/\nWebSearch/Freeform)"]
            RAPI["responses_api\nResponsesApiTool\nResponsesApiNamespace\nLoadableToolSpec\nFreeformTool"]
            TDEF["tool_definition\nToolDefinition"]
        end

        subgraph schema["JSON Schema"]
            JS["json_schema\nJsonSchema, JsonSchemaType\nAdditionalProperties\nparse/sanitize/compact/prune"]
        end

        subgraph adapt["Adaptateurs"]
            MCP["mcp_tool\nparse_mcp_tool\nmcp_call_tool_result_output_schema"]
            DYN["dynamic_tool\nparse_dynamic_tool"]
            CM["code_mode\naugment_tool_spec_for_code_mode\ncollect_code_mode_tool_definitions\ncode_mode_name_for_tool_name"]
        end

        subgraph disco["Découverte & Installation"]
            DISC["tool_discovery\nDiscoverableTool\nDiscoverablePluginInfo\nRequestPluginInstallEntry"]
            RPI["request_plugin_install\nRequestPluginInstallArgs\nbuild_request_plugin_install_\nelicitation_request"]
        end

        subgraph utils["Utilitaires"]
            CFG["tool_config\nShellCommandBackendConfig\nUnifiedExecFeatureMode\nZshForkConfig\nToolEnvironmentMode"]
            HIST["response_history\nretain_tail_from_last_n_user_messages\ntruncate_assistant_output_text_to_token_budget"]
            SRCH["tool_search\nToolSearchEntry, ToolSearchInfo\ndefault_tool_search_text"]
            IMG["image_detail\nnormalize_output_image_detail\nsanitize_original_image_detail"]
            ERR["function_call_error\nFunctionCallError"]
        end
    end

    EXEC -->|"handle -> ToolOutput"| OUT
    EXEC -->|"spec() -> ToolSpec"| TSPEC
    EXEC -->|"search_info -> ToolSearchInfo"| SRCH
    CALL -->|"payload: ToolPayload"| PAY
    CALL -->|"tool_name: ToolName"| EXEC
    TSPEC -->|"Function"| RAPI
    RAPI -->|"parameters: JsonSchema"| JS
    TDEF -->|"input_schema: JsonSchema"| JS
    MCP -->|"parse_tool_input_schema"| JS
    DYN -->|"parse_tool_input_schema"| JS
    MCP -->|"-> ToolDefinition"| TDEF
    DYN -->|"-> ToolDefinition"| TDEF
    RAPI -->|"tool_definition_to_responses_api_tool"| TDEF
    CM -->|"ToolSpec -> CodeModeToolDefinition"| TSPEC
    DISC -->|"DiscoverableTool"| RPI
    SRCH -->|"ToolSearchEntry.output: LoadableToolSpec"| RAPI

    crate -.->|"CodeModeToolDefinition"| CODEMODE["coder-code-mode"]
    crate -.->|"DynamicToolSpec"| PROTO["coder-protocol"]
    crate -.->|"AppInfo, McpElicitation*"| ASP["coder-app-server-protocol"]
    crate -.->|"Feature, Features"| FEAT["coder-features"]
    crate -.->|"TruncationPolicy, approx_token_count"| TRUNC["coder-utils-output-truncation"]
    crate -.->|"AbsolutePathBuf"| APB["coder-utils-absolute-path"]
    crate -.->|"conpty_supported"| PTY["coder-utils-pty"]
    crate -.->|"take_bytes_at_char_boundary"| STR["coder-utils-string"]
    crate -.->|"rmcp::model::Tool"| RMCP["rmcp"]
    crate -.->|"jsonptr, urlencoding"| REF["jsonptr + urlencoding"]
```

## 6. Diagramme de flux (adaptation et exposition d'un outil MCP)

```mermaid
flowchart TD
    A["rmcp::model::Tool\n(input_schema, output_schema, name, description)"]
    A --> B["parse_mcp_tool(tool)"]
    B --> B1{"properties absent\nou null ?"}
    B1 -->|oui| B2["injecter properties: {}"]
    B1 -->|non| B3
    B2 --> B3["parse_tool_input_schema(input_schema)"]
    B3 --> B3a["sanitize_json_schema"]
    B3a --> B3b["prune_unreachable_definitions"]
    B3b --> B3c{"taille > 4 000 octets ?"}
    B3c -->|oui| B3d["compact_large_tool_schema\npasses : strip_descriptions\ndrop_definitions\ncollapse_deep_objects"]
    B3c -->|non| B3e
    B3d --> B3e["serde_json::from_value -> JsonSchema"]
    B3e --> C["ToolDefinition\n{ name, description, input_schema, output_schema, defer_loading=false }"]
    C --> D{"expose direct\nou différé ?"}
    D -->|"direct (mcp_tool_to_responses_api_tool)"| E["ResponsesApiTool\n{ name, description, strict=false,\nparameters: JsonSchema, output_schema }"]
    D -->|"différé (mcp_tool_to_deferred)"| F["ResponsesApiTool\n{ defer_loading=true, output_schema=None }"]
    E --> G["ToolSpec::Function(ResponsesApiTool)"]
    F --> H["LoadableToolSpec::Function(ResponsesApiTool)\n→ ToolSearchEntry (index de recherche)"]
    G --> I["create_tools_json_for_responses_api\n→ Vec<serde_json::Value>"]
    I --> J["Requête Responses API (OpenAI)"]
```

## 7. Diagramme de séquence (cycle d'appel outil — de la découverte à la réponse)

```mermaid
sequenceDiagram
    participant Host as "coder-core (hôte)"
    participant Registry as "Registre ToolExecutor"
    participant Exec as "ToolExecutor impl"
    participant Handler as "handle(ToolCall)"
    participant Out as "ToolOutput impl"

    Host->>Registry: collect ToolSpec pour chaque executor\n(exposure == Direct)
    Registry-->>Host: Vec de ToolSpec

    Host->>Host: create_tools_json_for_responses_api(specs)\n→ Vec serde_json::Value

    note over Host: Modèle reçoit les outils et répond\navec un appel de fonction

    Host->>Host: construire ToolCall\n{ turn_id, call_id, tool_name, model,\ntruncation_policy, conversation_history,\nturn_item_emitter, payload }
    Host->>Registry: résoudre executor par tool_name
    Registry-->>Host: Arc dyn ToolExecutor

    Host->>Exec: handle(invocation: ToolCall)
    Exec->>Handler: parse payload.function_arguments()\n→ désérialiser args
    Handler-->>Exec: args typés
    Exec->>Out: retourne Box dyn ToolOutput

    Host->>Out: to_response_item(call_id, payload)\n→ ResponseInputItem
    Host->>Out: post_tool_use_response(call_id, payload)\n→ Option JsonValue
    note over Host: inject dans le prochain tour\n+ déclenche hook PostToolUse si Some

    Host->>Out: log_preview() + success_for_logging()\n→ trace télémétrie
```

## 8. Points d'attention

### Registre d'outils et dispatch

- `ToolExecutor<Invocation>` est générique sur le type d'invocation :
  les implémentations dans `coder-core` et les crates d'extension utilisent
  typiquement `ToolCall` comme `Invocation`, mais rien n'impose ce choix —
  c'est intentionnel pour permettre des contextes d'invocation différents
  (ex. appels de test, wrappers d'orchestration).
- Le dispatch par `ToolName` est de la responsabilité de l'hôte (`coder-core`) ;
  cette crate ne maintient pas de registre global : elle fournit uniquement les
  contrats et les helpers d'exposition (`ToolExposure`, `ToolSearchInfo`).
- `ToolExposure::Deferred` requiert que l'implémentation fournisse une
  `search_info()` non-`None` ; l'implémentation par défaut la dérive de `spec()`
  via `ToolSearchInfo::from_tool_spec`, ce qui fonctionne pour tous les outils
  Function et Namespace.

### Compaction de schémas

- La compaction est **best-effort**, pas un plafond strict : après les 3 passes
  (`strip_descriptions` → `drop_definitions` → `collapse_deep_objects`), le
  schéma peut encore dépasser 4 000 octets si la surface de premier niveau est
  intrinsèquement large.
- Le budget de 4 000 octets est une approximation du budget de 1 000 tokens
  (heuristique `len/4`). Les fixtures de test (`tests/fixtures/json_schema_policy/`)
  couvrent les cas réels : Google Calendar, Drive, Outlook, Notion, Slack.
- `parse_tool_input_schema_without_compaction` est réservé aux outils de
  confiance (internes) pour éviter le coût de la compaction et la perte
  d'information.

### Code-mode

- `code_mode_name_for_tool_name` gère deux conventions de séparateur :
  si le namespace se termine par `_` ou si le nom d'outil commence par `_`,
  la concaténation est directe ; sinon le séparateur est `__`.
- `collect_code_mode_tool_definitions` déduplique par nom après tri : si deux
  `ToolSpec` différents produisent le même nom code-mode, seul le premier est
  conservé.

### Installation de plugins

- Le flux `request_plugin_install` passe par un mécanisme d'élicitation MCP
  (`McpServerElicitationRequestParams`) plutôt qu'une approbation directe. Le
  champ `persist: "always"` indique à l'hôte de mémoriser le consentement
  utilisateur.
- `filter_request_plugin_install_discoverable_tools_for_client` filtre les
  plugins (non-connectors) uniquement pour le client TUI (`coder-tui`) — les
  autres clients reçoivent la liste complète.

### ConPTY et UnifiedExec

- `shell_type_for_model_and_features` consulte `coder_utils_pty::conpty_supported()`
  pour décider si UnifiedExec peut être activé : sur les plateformes sans ConPTY
  (Linux, macOS ou Windows sans ConPTY), le résultat se replie sur
  `ShellCommand` même si les feature flags sont activés.
- `UnifiedExecShellMode::for_session` applique une logique de défense en
  profondeur : Unix + Zsh + feature ZshFork + chemins absolus valides sont
  **tous** requis pour activer `ZshFork` ; tout autre cas produit `Direct`.

### Dette et TODO

- Un TODO dans `tool_spec.rs` signale une anomalie API non résolue : le type
  `web_search` est documenté comme supporté dans l'API Responses d'OpenAI mais
  provoque une erreur en pratique. La variante `WebSearch` existe mais son
  comportement en production est incertain.
- `ResponsesApiTool::strict` est toujours positionné à `false` dans
  `tool_definition_to_responses_api_tool`. Un TODO dans `responses_api.rs` note
  que le mode strict requiert que `required` et `additionalProperties: false`
  soient présents sur tous les objets imbriqués — validation non implémentée.
- Le `README.md` du crate (`tools/README.md`) documente explicitement la
  **migration progressive** depuis `coder-core` : la crate n'est pas un état
  final mais une extraction incrémentale. Ne pas y déplacer l'orchestration
  de session, les flux d'approbation, ni `TurnContext`.
- `lib.rs` doit rester **exports-only** : toute logique nouvelle va dans un
  fichier `foo.rs` avec ses tests dans `foo_tests.rs`.
