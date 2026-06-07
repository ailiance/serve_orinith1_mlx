<!--
Documentation détaillée de la crate coder-code-mode.
Inventaire complet (pub + privé). Symboles extraits du code réel.
Rédaction en français ; identifiants Rust et extraits de code conservés.
-->

# coder-code-mode

> Moteur d'exécution « code mode » : évalue du JavaScript fourni par le modèle
> dans un isolat V8 jetable, expose les outils imbriqués sur un objet global
> `tools`, et orchestre la collecte de sortie (texte/images), les appels d'outils,
> les timers et la persistance de valeurs entre cellules d'une même session.

| | |
|---|---|
| **Couche** | 4 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-code-mode` implémente le mécanisme **« code mode »** de Coder : au lieu
d'appeler chaque outil isolément, le modèle écrit un fragment de **JavaScript**
qui orchestre/compose plusieurs appels d'outils, puis ce fragment est évalué
dans un **isolat V8 frais** comme module ES asynchrone. La crate couvre trois
responsabilités :

1. **Description des outils** (`description.rs`) : génère les descriptions des
   deux outils publics (`exec`, `wait`), traduit les **JSON Schema** des outils
   imbriqués en **déclarations TypeScript** lisibles par le modèle, normalise les
   noms d'outils en identifiants JavaScript valides, et parse la **pragma de
   première ligne** `// @exec: {...}` qui configure `yield_time_ms` et
   `max_output_tokens`.

2. **Runtime V8** (`runtime/`) : exécute le code source sur un **thread dédié**
   propriétaire de l'isolat, installe les globales (`tools`, `ALL_TOOLS`,
   `text`, `image`, `store`, `load`, `notify`, `setTimeout`, `clearTimeout`,
   `yield_control`, `exit`), supprime les globales sensibles (`console`,
   `Atomics`, `SharedArrayBuffer`, `WebAssembly`), refuse tout `import`, gère le
   cycle de vie du module et la résolution asynchrone des appels d'outils et des
   timers via des canaux.

3. **Service de session** (`service.rs`) : `CodeModeService` (alias
   `CodeModeSession`) gère plusieurs **cellules** (`CellId`) concurrentes au sein
   d'une session, leur boucle de contrôle Tokio (`run_cell_control`), le partage
   des **valeurs stockées** entre cellules, les modes `execute` / `wait` /
   `terminate` / `shutdown`, ainsi que le mode « to-pending » (pause à la
   frontière quiescente) consommé par `coder-rollout-trace`.

**Frontières (ce que la crate ne fait PAS)** :

- Aucun accès réseau, système de fichiers, `console`, ni `import` : le runtime
  est volontairement *sandboxé* au niveau du langage (un `feature` `sandbox`
  active en plus le sandbox mémoire de V8).
- Elle n'**exécute pas** réellement les outils imbriqués : elle délègue chaque
  appel à un `CodeModeSessionDelegate` fourni par l'hôte (`coder-core`).
- Elle ne définit pas le protocole des outils (`ToolName` vient de
  `coder-protocol`) ni la stratégie de troncature de sortie (déléguée à l'hôte
  via `max_output_tokens`, simple budget transporté).

## 2. Position architecturale

- **Couche** : 4.
- **Dépendances internes** (crates du workspace) : `coder-protocol`
  (uniquement, pour le type `ToolName`).
- **Dépendances externes notables** :
  - `v8` (`=147.4.0`) — moteur JavaScript embarqué (isolat, contexte, modules ES,
    promesses, timers, ICU). Feature `sandbox` ⇒ `v8/v8_enable_sandbox`.
  - `deno_core_icudata` (`0.77.0`) — données ICU (`ICU_DATA`) pour
    l'internationalisation (`Intl`, `Date.toLocaleString`).
  - `tokio` (features `macros`, `rt`, `sync`, `time`) — boucle de contrôle des
    cellules, `Mutex`, canaux `mpsc`/`oneshot`, `JoinSet`, timers de yield.
  - `tokio-util` (feature `rt`) — `CancellationToken` pour l'annulation
    coopérative des appels d'outils et des notifications.
  - `serde` + `serde_json` — sérialisation des requêtes/réponses, conversion
    JSON ↔ valeurs V8, parsing de la pragma.
  - `tracing` — journalisation des échecs de notification.
  - `pretty_assertions` (dev) — assertions de test lisibles.
- **Crates dépendantes** (qui l'utilisent) : `coder-core`,
  `coder-rollout-trace`, `coder-tools` (plus le `Cargo.toml` racine du
  workspace).

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade : déclare les modules privés, réexporte l'API publique (voir §4.4), définit les constantes `PUBLIC_TOOL_NAME = "exec"` et `WAIT_TOOL_NAME = "wait"`. |
| `description` | privé (`mod description`) | Descriptions des outils `exec`/`wait`, parsing de la pragma `// @exec:`, normalisation d'identifiants, rendu JSON Schema → TypeScript, métadonnées d'outils. API partiellement réexportée à la racine. |
| `response` | privé (`mod response`) | Types de contenu de sortie (`FunctionCallOutputContentItem`, `ImageDetail`) et constante `DEFAULT_IMAGE_DETAIL`. |
| `runtime` | privé (`mod runtime`) | Pilotage de l'isolat V8 : config, état, événements, commandes, boucle de thread. Sous-modules privés `callbacks`, `globals`, `module_loader`, `timers`, `value`. |
| `runtime::callbacks` | privé (`mod callbacks`) | Implémentations des fonctions globales JS (`text`, `image`, `store`, `load`, `notify`, `setTimeout`, `clearTimeout`, `yield_control`, `exit`, dispatch d'outil). |
| `runtime::globals` | privé (`mod globals`) | Construction de l'objet `tools`, de `ALL_TOOLS`, installation des helpers et suppression des globales sensibles. |
| `runtime::module_loader` | privé (`mod module_loader`) | Compilation/instanciation/évaluation du module ES, résolution des réponses d'outil, état de complétion, blocage des `import`. |
| `runtime::timers` | privé (`mod timers`) | `setTimeout`/`clearTimeout` : planification sur thread auxiliaire et déclenchement des callbacks. |
| `runtime::value` | privé (`mod value`) | Conversions valeur V8 ↔ JSON, sérialisation de texte de sortie, normalisation d'image (URL, data URL, bloc MCP), extraction de message d'erreur. |
| `service` | privé (`mod service`) | `CodeModeService`, traits `CodeModeSession`/`CodeModeSessionDelegate`/`CodeModeSessionProvider`, boucle `run_cell_control`, gestion des cellules et valeurs stockées. |

> Tous les modules sont **privés** ; l'API publique est exposée à plat à la
> racine via `pub use` (voir §4.4). Les tests vivent dans des `mod tests`
> `cfg(test)` au sein de `description.rs`, `service.rs` et `runtime/mod.rs`.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

#### Module `description`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum CodeModeToolKind { Function, Freeform }` | **pub** | Distingue un outil à arguments structurés (`args`) d'un outil texte libre (`input`). `serde(rename_all = "snake_case")`. |
| `struct ToolDefinition` | **pub** | Définition complète d'un outil imbriqué : `name`, `tool_name: ToolName`, `description`, `kind`, `input_schema`, `output_schema` (`Option<JsonValue>`). |
| `struct ToolNamespaceDescription` | **pub** | Description d'un namespace d'outils (`name`, `description`). |
| `struct CodeModeExecPragma` | privé | Forme désérialisée de la pragma : `yield_time_ms: Option<u64>`, `max_output_tokens: Option<usize>`. `serde(deny_unknown_fields)`. |
| `struct ParsedExecSource` | **pub** | Résultat du parsing : `code`, `yield_time_ms`, `max_output_tokens`. |
| `struct EnabledToolMetadata` | **pub** | Métadonnées transmises au runtime : `tool_name`, `global_name`, `description`, `kind`. `Serialize`. |

#### Module `response`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum ImageDetail { Auto, Low, High, Original }` | **pub** | Niveau de détail d'image. `serde(rename_all = "lowercase")`. |
| `enum FunctionCallOutputContentItem` | **pub** | Item de sortie : `InputText { text }` ou `InputImage { image_url, detail: Option<ImageDetail> }`. `serde(tag = "type", rename_all = "snake_case")`. |

#### Module `runtime` (`runtime/mod.rs`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ExecuteRequest` | **pub** | Requête d'exécution : `tool_call_id`, `enabled_tools: Vec<ToolDefinition>`, `source`, `yield_time_ms`, `max_output_tokens`. |
| `struct WaitRequest` | **pub** | Requête d'attente : `cell_id`, `yield_time_ms`. |
| `struct WaitToPendingRequest` | **pub** | Requête de reprise jusqu'à quiescence : `cell_id`. |
| `enum WaitOutcome { LiveCell(RuntimeResponse), MissingCell(RuntimeResponse) }` | **pub** | Résultat d'un `wait` ; porte la provenance (cellule vivante vs absente). |
| `enum ExecuteToPendingOutcome { Pending { cell_id, content_items, pending_tool_call_ids }, Completed(RuntimeResponse) }` | **pub** | Exécution jusqu'à frontière quiescente ou état terminal. |
| `enum WaitToPendingOutcome { LiveCell(ExecuteToPendingOutcome), MissingCell(RuntimeResponse) }` | **pub** | Reprise d'une cellule jusqu'à complétion ou nouvelle quiescence. |
| `impl From<WaitOutcome> for RuntimeResponse` | **pub** | Déballe la réponse, quelle que soit la variante. |
| `enum RuntimeResponse { Yielded {..}, Terminated {..}, Result {..} }` | **pub** | Réponse modèle-facing d'une cellule. `Serialize`. |
| `struct CodeModeNestedToolCall` | **pub** | Appel d'outil imbriqué émis par une cellule : `cell_id`, `runtime_tool_call_id`, `tool_name`, `tool_kind`, `input`. |
| `enum RuntimeCommand { ToolResponse {..}, ToolError {..}, TimeoutFired { id }, Terminate }` | `pub(crate)` | Commandes envoyées au thread runtime. |
| `enum PendingRuntimeMode { Continue, PauseUntilResumed }` | `pub(crate)` | Comportement du runtime quand sa file de commandes est vide. |
| `enum RuntimeControlCommand { Resume, Terminate }` | `pub(crate)` | Canal de contrôle utilisé en mode `PauseUntilResumed`. |
| `enum RuntimeEvent { Started, Pending, ContentItem(..), YieldRequested, ToolCall {..}, Notify {..}, Result {..} }` | `pub(crate)` | Événements émis du runtime vers la boucle de contrôle. |
| `struct RuntimeConfig` | privé | Config copiée vers le thread : `tool_call_id`, `enabled_tools`, `source`, `stored_values`. |
| `struct RuntimeState` | `pub(super)` | État vivant dans un slot V8 : promesses d'outils en attente, timeouts, valeurs stockées + écritures, outils, compteurs d'ids, `exit_requested`, etc. |
| `enum CompletionState { Pending, Completed {..} }` | `pub(super)` | État de complétion du module principal. |

#### Module `runtime::timers`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ScheduledTimeout { callback: v8::Global<v8::Function> }` | `pub(super)` | Timeout en attente, conservant son callback global. |

#### Module `service`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct CellId(String)` | **pub** | Identifiant de cellule (newtype). `Hash`, `Eq`, `Serialize`, `Deserialize`. |
| `impl CellId` / `impl AsRef<str>` / `impl Display` | **pub** | `new`, `as_str`, et conversions/affichage. |
| `struct StartedCell { cell_id, initial_response_rx }` | **pub** | Poignée d'une cellule démarrée ; `initial_response()` attend la première réponse. |
| `trait CodeModeSessionDelegate` | **pub** | Callbacks hôte : `invoke_tool`, `notify`, `cell_closed`. |
| `struct NoopCodeModeSessionDelegate` | **pub** | Délégué par défaut : outils indisponibles, notifications ignorées. |
| `impl CodeModeSessionDelegate for NoopCodeModeSessionDelegate` | **pub** | Implémentation triviale. |
| `trait CodeModeSession` | **pub** | Session durable d'un thread Coder : `execute`, `wait`, `terminate`, `shutdown`. |
| `trait CodeModeSessionProvider` | **pub** | Fabrique de sessions : `create_session(delegate)`. |
| `struct InProcessCodeModeSessionProvider` | **pub** | Fournisseur in-process (`Default`). |
| `impl CodeModeSessionProvider for InProcessCodeModeSessionProvider` | **pub** | Crée une `CodeModeService` enveloppée. |
| `struct CellHandle { control_tx, runtime_tx, cancellation_token }` | privé | Poignée interne d'une cellule vivante. |
| `struct Inner { stored_values, cells, delegate, shutting_down, next_cell_id }` | privé | État partagé `Arc`-é de la session. |
| `struct CodeModeService { inner: Arc<Inner> }` | **pub** | Implémentation concrète de `CodeModeSession`. |
| `impl CodeModeService` | **pub** / privé | Méthodes (voir §4.2). |
| `impl Default for CodeModeService` | **pub** | `new()`. |
| `impl Drop for CodeModeService` | **pub** | Annule et termine toutes les cellules vivantes. |
| `impl CodeModeSession for CodeModeService` | **pub** | Adapte les méthodes inhérentes vers les futures boxées du trait. |
| `enum CellControlCommand { Poll {..}, PollToPending {..}, Terminate {..} }` | privé | Commandes vers la boucle `run_cell_control`. |
| `enum CellResponseSender { Runtime(..), ExecuteToPending(..) }` | privé | Destination de la réponse terminale. |
| `struct PendingResult { content_items, error_text }` | privé | Résultat tamponné en attente d'un poll. |
| `struct CellControlContext` | privé | Contexte de la boucle : `cell_id`, canaux, mode, handle de terminaison V8, token d'annulation. |

#### Type aliases (module `service`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `type CodeModeSessionResultFuture<'a, T>` | **pub** | `Pin<Box<dyn Future<Output = Result<T, String>> + Send + 'a>>`. |
| `type CodeModeSessionProviderFuture<'a>` | **pub** | Future renvoyant `Arc<dyn CodeModeSession>`. |
| `type ToolInvocationFuture<'a>` | **pub** | Future d'invocation d'outil renvoyant `Result<JsonValue, String>`. |
| `type NotificationFuture<'a>` | **pub** | Future de notification renvoyant `Result<(), String>`. |

### 4.2 Fonctions et méthodes

#### Module `description`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `parse_exec_source(input: &str) -> Result<ParsedExecSource, String>` | **pub** | Sépare le code de la pragma `// @exec:` ; valide JSON, champs autorisés et bornes (`MAX_JS_SAFE_INTEGER`). |
| `is_code_mode_nested_tool(tool_name: &str) -> bool` | **pub** | Vrai si le nom n'est ni `exec` ni `wait`. |
| `build_exec_tool_description(enabled_tools, namespace_descriptions, code_mode_only, deferred_tools_available) -> String` | **pub** | Assemble la description de `exec` (template + guidance différée + référence des outils imbriqués groupés par namespace). |
| `build_wait_tool_description() -> &'static str` | **pub** | Renvoie le template statique de `wait`. |
| `normalize_code_mode_identifier(tool_key: &str) -> String` | **pub** | Convertit un nom d'outil en identifiant JS valide (1er char alpha/`_`/`$`, suivants alphanum/`_`/`$`, sinon `_`). |
| `augment_tool_definition(definition: ToolDefinition) -> ToolDefinition` | **pub** | Réécrit `description` avec l'échantillon TS typé (sauf pour `exec`). |
| `enabled_tool_metadata(definition: &ToolDefinition) -> EnabledToolMetadata` | **pub** | Projette une définition en métadonnées runtime. |
| `render_code_mode_sample(description, tool_name, input_name, input_type, output_type) -> String` | **pub** | Compose `description` + un bloc TypeScript `declare const tools: {...}`. |
| `render_json_schema_to_typescript(schema: &JsonValue) -> String` | **pub** | Point d'entrée public du rendu JSON Schema → TypeScript. |
| `render_code_mode_sample_for_definition(definition: &ToolDefinition) -> String` | privé | Choisit `args`/`input`, dérive les types d'entrée/sortie (gère `CallToolResult<T>` MCP). |
| `render_code_mode_tool_declaration(tool_name, input_name, input_type, output_type) -> String` | privé | Formate `nom(arg: T): Promise<U>;`. |
| `render_tool_heading(global_name, raw_name) -> String` | privé | Titre `### \`nom\`` (avec alias brut si différent). |
| `mcp_structured_content_schema(output_schema: Option<&JsonValue>) -> Option<&JsonValue>` | privé | Détecte une forme `CallToolResult` MCP et renvoie le schéma de `structuredContent`. |
| `render_json_schema_to_typescript_inner(schema: &JsonValue) -> String` | privé | Cœur récursif : `const`, `enum`, `anyOf`/`oneOf`/`allOf`, `type`, objets, tableaux. |
| `render_json_schema_type_keyword(map, schema_type) -> String` | privé | Mappe un mot-clé de type JSON Schema vers TS. |
| `render_json_schema_array(map) -> String` | privé | Rend `Array<T>` / tuple `[...]` / `unknown[]`. |
| `append_additional_properties_line(lines, map, properties, line_prefix)` | privé | Ajoute une ligne `[key: string]: T;` selon `additionalProperties`. |
| `has_property_description(value: &JsonValue) -> bool` | privé | Vrai si la propriété a une `description` non vide. |
| `render_json_schema_object_property(name, value, required) -> String` | privé | Rend `nom?: T;` (optionnalité selon `required`). |
| `render_json_schema_object(map) -> String` | privé | Rend un objet TS (multiligne avec commentaires si descriptions, sinon inline). |
| `render_json_schema_property_name(name) -> String` | privé | Cite le nom de propriété s'il n'est pas un identifiant valide. |
| `render_json_schema_literal(value: &JsonValue) -> String` | privé | Sérialise une valeur littérale (`const`/`enum`). |

#### Module `runtime` (`runtime/mod.rs`)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `spawn_runtime(stored_values, request, event_tx, pending_mode) -> Result<(Sender<RuntimeCommand>, Sender<RuntimeControlCommand>, v8::IsolateHandle), String>` | `pub(crate)` | Initialise V8, lance le thread runtime, renvoie les canaux et le handle de terminaison de l'isolat. |
| `initialize_v8() -> Result<(), String>` | privé | Initialise une seule fois ICU + plateforme + V8 (`OnceLock`). |
| `run_runtime(config, event_tx, command_rx, control_rx, pending_mode, isolate_handle_tx, runtime_command_tx)` | privé | Boucle du thread : crée isolat/contexte, installe globales, évalue le module, traite commandes jusqu'à complétion/terminaison. |
| `next_runtime_command(event_tx, command_rx, control_rx, pending_mode) -> Option<RuntimeCommand>` | privé | Récupère la prochaine commande, émet `Pending` à vide, gère pause/reprise. |
| `capture_scope_send_error(scope, event_tx, error_text)` | privé | Émet un `Result` d'erreur en préservant les écritures de valeurs stockées. |
| `send_result(event_tx, stored_value_writes, error_text)` | privé | Émet l'événement `RuntimeEvent::Result`. |

#### Module `runtime::callbacks`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `tool_callback(scope, args, retval)` | `pub(super)` | Dispatch d'un appel d'outil : crée une promesse, l'enregistre, émet `RuntimeEvent::ToolCall`. |
| `text_callback(scope, args, retval)` | `pub(super)` | Helper `text(...)` : ajoute un item texte. |
| `image_callback(scope, args, retval)` | `pub(super)` | Helper `image(...)` : normalise et ajoute un item image (2ᵉ arg = override de détail). |
| `store_callback(scope, args, retval)` | `pub(super)` | Helper `store(key, value)` : sérialise et mémorise une valeur. |
| `load_callback(scope, args, retval)` | `pub(super)` | Helper `load(key)` : restitue une valeur stockée ou `undefined`. |
| `notify_callback(scope, args, retval)` | `pub(super)` | Helper `notify(...)` : émet `RuntimeEvent::Notify` (texte non vide requis). |
| `set_timeout_callback(scope, args, retval)` | `pub(super)` | Helper `setTimeout(cb, delay)` : planifie et renvoie l'id. |
| `clear_timeout_callback(scope, args, retval)` | `pub(super)` | Helper `clearTimeout(id)`. |
| `yield_control_callback(scope, args, retval)` | `pub(super)` | Helper `yield_control()` : émet `RuntimeEvent::YieldRequested`. |
| `exit_callback(scope, args, retval)` | `pub(super)` | Helper `exit()` : marque `exit_requested` et lève le sentinel `EXIT_SENTINEL`. |

#### Module `runtime::globals`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `install_globals(scope) -> Result<(), String>` | `pub(super)` | Supprime `console`/`Atomics`/`SharedArrayBuffer`/`WebAssembly`, installe `tools`, `ALL_TOOLS` et les helpers. |
| `build_tools_object(scope) -> Result<v8::Local<v8::Object>, String>` | privé | Construit l'objet `tools` (une fonction par outil activé). |
| `build_all_tools_value(scope) -> Result<v8::Local<v8::Value>, String>` | privé | Construit le tableau `ALL_TOOLS` (`{ name, description }`). |
| `helper_function(scope, name, callback) -> Result<v8::Local<v8::Function>, String>` | privé | Crée une fonction helper depuis un `FunctionTemplate`. |
| `tool_function(scope, tool_index) -> Result<v8::Local<v8::Function>, String>` | privé | Crée la fonction d'un outil indexé (données = index). |
| `set_global(scope, global, name, value) -> Result<(), String>` | privé | Pose une propriété sur l'objet global. |
| `delete_global(scope, global, name) -> Result<(), String>` | privé | Supprime une propriété de l'objet global. |

#### Module `runtime::module_loader`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `evaluate_main_module(scope, source_text) -> Result<Option<v8::Global<v8::Promise>>, String>` | `pub(super)` | Compile/instancie/évalue le module `exec_main.mjs` ; gère le sentinel `exit`. |
| `resolve_tool_response(scope, id, response) -> Result<(), String>` | `pub(super)` | Résout/rejette la promesse de l'appel d'outil `id`. |
| `completion_state(scope, pending_promise) -> CompletionState` | `pub(super)` | Inspecte l'état de la promesse principale (pending/fulfilled/rejected). |
| `dynamic_import_callback(scope, ..., specifier, ...) -> Option<v8::Local<v8::Promise>>` | `pub(super)` | Callback d'`import()` dynamique : rejette tout import. |
| `is_exit_exception(scope, exception) -> bool` | privé | Vrai si l'exception est le sentinel `exit`. |
| `script_origin(scope, resource_name_) -> Result<v8::ScriptOrigin, String>` | privé | Construit l'origine du module (marqué comme module). |
| `resolve_module_callback(context, specifier, ...) -> Option<v8::Local<v8::Module>>` | privé | Callback de résolution statique : lève une erreur (imports interdits). |
| `resolve_module(scope, specifier) -> Option<v8::Local<v8::Module>>` | privé | Lève systématiquement « Unsupported import in exec ». |

#### Module `runtime::timers`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `schedule_timeout(scope, args) -> Result<u64, String>` | `pub(super)` | Enregistre un callback et lance un thread `sleep` qui émettra `TimeoutFired`. |
| `clear_timeout(scope, args) -> Result<(), String>` | `pub(super)` | Retire un timeout en attente. |
| `invoke_timeout_callback(scope, timeout_id) -> Result<(), String>` | `pub(super)` | Exécute le callback du timeout (sous `TryCatch`). |
| `timeout_id_from_args(scope, args) -> Result<Option<u64>, String>` | privé | Extrait un id de timeout numérique valide. |
| `normalize_delay_ms(delay_ms: f64) -> u64` | privé | Normalise le délai (non fini/≤0 ⇒ 0, sinon tronqué). |

#### Module `runtime::value`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `serialize_output_text(scope, value) -> Result<String, String>` | `pub(super)` | Convertit une valeur JS en texte (`JSON.stringify` pour les objets). |
| `normalize_output_image(scope, value, detail_override) -> Result<FunctionCallOutputContentItem, ()>` | `pub(super)` | Normalise une URL/objet/bloc MCP image en item de sortie (lève l'erreur côté V8). |
| `parse_non_mcp_output_image(scope, object) -> Result<Option<(String, Option<String>)>, String>` | privé | Lit `{ image_url, detail }`. |
| `parse_mcp_output_image(scope, value) -> Result<(String, Option<String>), String>` | privé | Lit un bloc MCP `{ type:"image", data, mimeType, _meta }` → data URL. |
| `parse_image_detail_value(scope, value) -> Result<Option<String>, String>` | privé | Valide la valeur `detail` (chaîne/null/undefined). |
| `v8_value_to_json(scope, value) -> Result<Option<JsonValue>, String>` | `pub(super)` | Sérialise une valeur V8 en `JsonValue` (via `JSON.stringify`). |
| `json_to_v8(scope, value) -> Option<v8::Local<v8::Value>>` | `pub(super)` | Désérialise un `JsonValue` en valeur V8 (via `JSON.parse`). |
| `value_to_error_text(scope, value) -> String` | `pub(super)` | Extrait la `stack` d'une erreur, sinon le texte de la valeur. |
| `throw_type_error(scope, message)` | `pub(super)` | Lève une exception (chaîne) dans l'isolat. |

#### Module `service`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `CellId::new(value: String) -> Self` / `CellId::as_str(&self) -> &str` | **pub** | Constructeur et accès. |
| `StartedCell::initial_response(self) -> Result<RuntimeResponse, String>` | **pub** (async) | Attend la première réponse de la cellule. |
| `CodeModeService::new() -> Self` | **pub** | Crée un service avec délégué no-op. |
| `CodeModeService::with_delegate(delegate: Arc<dyn CodeModeSessionDelegate>) -> Self` | **pub** | Crée un service avec délégué hôte. |
| `CodeModeService::execute(&self, request) -> Result<StartedCell, String>` | **pub** (async) | Démarre une cellule, renvoie sa poignée. |
| `CodeModeService::execute_to_pending(&self, request) -> Result<ExecuteToPendingOutcome, String>` | **pub** (async) | Exécute jusqu'à frontière quiescente (mode pause). |
| `CodeModeService::wait(&self, request) -> Result<WaitOutcome, String>` | **pub** (async) | Reprend une cellule et attend de la sortie ou la fin. |
| `CodeModeService::terminate(&self, cell_id) -> Result<WaitOutcome, String>` | **pub** (async) | Termine une cellule vivante. |
| `CodeModeService::wait_to_pending(&self, request) -> Result<WaitToPendingOutcome, String>` | **pub** (async) | Reprend une cellule jusqu'à complétion ou nouvelle quiescence. |
| `CodeModeService::shutdown(&self) -> Result<(), String>` | **pub** (async) | Marque l'arrêt, termine toutes les cellules, attend leur fermeture. |
| `CodeModeService::allocate_cell_id(&self) -> CellId` | privé | Attribue un `CellId` incrémental (`AtomicU64`). |
| `CodeModeService::start_cell(&self, cell_id, request, initial_response_tx, initial_yield_time_ms, pending_mode) -> Result<(), String>` | privé (async) | Insère la cellule, lance le runtime et `run_cell_control`. |
| `run_cell_control(inner, context, event_rx, control_rx, initial_response_tx, initial_yield_time_ms)` | privé (async) | Boucle `tokio::select!` : événements runtime, commandes de contrôle, timer de yield, tâches de notification. |
| `drain_notification_tasks(notification_tasks: &mut JoinSet<()>)` | privé (async) | Draine les tâches de notification. |
| `resume_paused_runtime(runtime_control_tx, pending_mode)` | privé | Envoie `Resume` si mode `PauseUntilResumed`. |
| `terminate_paused_runtime(runtime_control_tx, pending_mode)` | privé | Envoie `Terminate` si mode `PauseUntilResumed`. |
| `missing_cell_response(cell_id: CellId) -> RuntimeResponse` | privé | Construit la réponse « cellule absente ». |
| `pending_result_response(cell_id, result: PendingResult) -> RuntimeResponse` | privé | Convertit un `PendingResult` en `RuntimeResponse::Result`. |
| `send_terminal_response(response_tx, response)` | privé | Émet une réponse terminale sur le bon canal. |
| `send_or_buffer_result(cell_id, result, response_tx, pending_result) -> bool` | privé | Envoie immédiatement ou tamponne le résultat. |
| `send_yield_response(cell_id, content_items, response_tx)` | privé | Émet `RuntimeResponse::Yielded` (sauf en mode to-pending). |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `PUBLIC_TOOL_NAME` | **pub** `&str` | `lib` | `"exec"` — nom de l'outil public. |
| `WAIT_TOOL_NAME` | **pub** `&str` | `lib` | `"wait"` — nom de l'outil d'attente. |
| `CODE_MODE_PRAGMA_PREFIX` | **pub** `&str` | `description` | `"// @exec:"` — préfixe de la pragma de configuration. |
| `MAX_JS_SAFE_INTEGER` | privé `const u64` | `description` | `(1 << 53) - 1` — borne des entiers de la pragma. |
| `DEFERRED_NESTED_TOOLS_GUIDANCE` | privé `const &str` | `description` | Texte ajouté quand des outils différés existent. |
| `EXEC_DESCRIPTION_TEMPLATE` | privé `const &str` | `description` | Gabarit principal de la description de `exec`. |
| `WAIT_DESCRIPTION_TEMPLATE` | privé `const &str` | `description` | Gabarit de la description de `wait`. |
| `MCP_TYPESCRIPT_PREAMBLE` | privé `const &str` | `description` | Préambule TS des types MCP (`CallToolResult`, `ContentBlock`, …). |
| `DEFAULT_IMAGE_DETAIL` | **pub** `const ImageDetail` | `response` | `ImageDetail::High`. |
| `DEFAULT_EXEC_YIELD_TIME_MS` | **pub** `const u64` | `runtime` | `10_000`. |
| `DEFAULT_WAIT_YIELD_TIME_MS` | **pub** `const u64` | `runtime` | `10_000`. |
| `DEFAULT_MAX_OUTPUT_TOKENS_PER_EXEC_CALL` | **pub** `const usize` | `runtime` | `10_000`. |
| `EXIT_SENTINEL` | privé `const &str` | `runtime` | `"__coder_code_mode_exit__"` — exception interne d'`exit()`. |
| `IMAGE_HELPER_EXPECTS_MESSAGE` | privé `const &str` | `runtime::value` | Message d'erreur du helper `image`. |
| `AILIANCE_CODER_IMAGE_DETAIL_META_KEY` | privé `const &str` | `runtime::value` | `"coder/imageDetail"` — clé `_meta` MCP pour le détail. |
| `PLATFORM` | privé `static OnceLock<...>` | `runtime` (local à `initialize_v8`) | Cache de l'init plateforme V8/ICU. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `CODE_MODE_PRAGMA_PREFIX` | `description::CODE_MODE_PRAGMA_PREFIX` |
| `CodeModeToolKind` | `description::CodeModeToolKind` |
| `ToolDefinition` | `description::ToolDefinition` |
| `ToolNamespaceDescription` | `description::ToolNamespaceDescription` |
| `augment_tool_definition` | `description::augment_tool_definition` |
| `build_exec_tool_description` | `description::build_exec_tool_description` |
| `build_wait_tool_description` | `description::build_wait_tool_description` |
| `is_code_mode_nested_tool` | `description::is_code_mode_nested_tool` |
| `normalize_code_mode_identifier` | `description::normalize_code_mode_identifier` |
| `parse_exec_source` | `description::parse_exec_source` |
| `render_code_mode_sample` | `description::render_code_mode_sample` |
| `render_json_schema_to_typescript` | `description::render_json_schema_to_typescript` |
| `DEFAULT_IMAGE_DETAIL` | `response::DEFAULT_IMAGE_DETAIL` |
| `FunctionCallOutputContentItem` | `response::FunctionCallOutputContentItem` |
| `ImageDetail` | `response::ImageDetail` |
| `CodeModeNestedToolCall` | `runtime::CodeModeNestedToolCall` |
| `DEFAULT_EXEC_YIELD_TIME_MS` | `runtime::DEFAULT_EXEC_YIELD_TIME_MS` |
| `DEFAULT_MAX_OUTPUT_TOKENS_PER_EXEC_CALL` | `runtime::DEFAULT_MAX_OUTPUT_TOKENS_PER_EXEC_CALL` |
| `DEFAULT_WAIT_YIELD_TIME_MS` | `runtime::DEFAULT_WAIT_YIELD_TIME_MS` |
| `ExecuteRequest` | `runtime::ExecuteRequest` |
| `ExecuteToPendingOutcome` | `runtime::ExecuteToPendingOutcome` |
| `RuntimeResponse` | `runtime::RuntimeResponse` |
| `WaitOutcome` | `runtime::WaitOutcome` |
| `WaitRequest` | `runtime::WaitRequest` |
| `WaitToPendingOutcome` | `runtime::WaitToPendingOutcome` |
| `WaitToPendingRequest` | `runtime::WaitToPendingRequest` |
| `CellId` | `service::CellId` |
| `CodeModeService` | `service::CodeModeService` |
| `CodeModeSession` | `service::CodeModeSession` |
| `CodeModeSessionDelegate` | `service::CodeModeSessionDelegate` |
| `CodeModeSessionProvider` | `service::CodeModeSessionProvider` |
| `CodeModeSessionProviderFuture` | `service::CodeModeSessionProviderFuture` |
| `CodeModeSessionResultFuture` | `service::CodeModeSessionResultFuture` |
| `InProcessCodeModeSessionProvider` | `service::InProcessCodeModeSessionProvider` |
| `NoopCodeModeSessionDelegate` | `service::NoopCodeModeSessionDelegate` |
| `NotificationFuture` | `service::NotificationFuture` |
| `StartedCell` | `service::StartedCell` |
| `ToolInvocationFuture` | `service::ToolInvocationFuture` |

> Note : `EnabledToolMetadata`, `enabled_tool_metadata`, `spawn_runtime`,
> `RuntimeCommand`, `RuntimeControlCommand`, `RuntimeEvent`, `PendingRuntimeMode`,
> `RuntimeState`, `CompletionState`, `ScheduledTimeout` ne sont **pas**
> réexportés à la racine : ils restent `pub`/`pub(crate)`/`pub(super)` internes.
> Les méthodes `execute_to_pending` et `wait_to_pending` de `CodeModeService`
> sont publiques mais hors du trait `CodeModeSession`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_code_mode (lib.rs)"]
        ROOT["Façade racine (pub use, PUBLIC_TOOL_NAME, WAIT_TOOL_NAME)"]
    end

    subgraph desc["mod description (privé)"]
        PARSE["parse_exec_source / pragma"]
        BUILD["build_exec_tool_description / build_wait_tool_description"]
        TS["render_json_schema_to_typescript (+ helpers)"]
        NORM["normalize_code_mode_identifier"]
    end

    subgraph resp["mod response (privé)"]
        RTYPES["FunctionCallOutputContentItem / ImageDetail"]
    end

    subgraph svc["mod service (privé)"]
        CMS["CodeModeService (CodeModeSession)"]
        TRAITS["traits Delegate / Provider"]
        CTRL["run_cell_control (boucle Tokio)"]
        CMS --> CTRL
    end

    subgraph rt["mod runtime (privé)"]
        SPAWN["spawn_runtime / run_runtime (thread V8)"]
        GLOB["globals (install_globals, tools, ALL_TOOLS)"]
        CB["callbacks (text, image, store, load, notify, timers, exit)"]
        ML["module_loader (eval module, imports bloques)"]
        TIM["timers (setTimeout / clearTimeout)"]
        VAL["value (V8 <-> JSON, image, erreurs)"]
        SPAWN --> GLOB
        SPAWN --> ML
        GLOB --> CB
        CB --> TIM
        CB --> VAL
        ML --> VAL
    end

    ROOT --> desc
    ROOT --> resp
    ROOT --> svc
    CTRL -->|"spawn_runtime (via canaux)"| SPAWN
    svc -.->|"types (ToolDefinition)"| desc
    rt -.->|"EnabledToolMetadata"| desc
    rt -.->|"FunctionCallOutputContentItem"| resp
    desc -.->|"ToolName"| PROTO["coder-protocol"]
    rt -.->|"isolat / ICU"| V8DEP["v8 + deno_core_icudata"]
```

## 6. Diagramme de flux (exécution d'une cellule `exec`)

```mermaid
flowchart TD
    A["CodeModeService::execute(ExecuteRequest)"] --> B{"shutting_down ?"}
    B -->|"oui"| Z1["Err (session is shutting down)"]
    B -->|"non"| C["allocate_cell_id + start_cell"]
    C --> D["spawn_runtime (thread V8 dedie)"]
    D --> E["initialize_v8 (ICU + platform, OnceLock)"]
    E --> F["install_globals (tools, helpers ; supprime console/Atomics/...)"]
    F --> G["evaluate_main_module (exec_main.mjs)"]
    G --> H{"completion_state du module"}
    H -->|"Completed"| I["RuntimeEvent::Result (stored_value_writes, error_text)"]
    H -->|"Pending"| J["boucle next_runtime_command"]
    J --> K{"commande recue"}
    K -->|"ToolCall (via JS tools.x)"| L["delegate.invoke_tool -> ToolResponse / ToolError"]
    K -->|"TimeoutFired"| M["invoke_timeout_callback"]
    K -->|"Terminate"| N["arret du thread"]
    L --> H
    M --> H
    I --> O["run_cell_control : bufferise ou envoie le resultat"]
    O --> P{"yield_timer expire avant la fin ?"}
    P -->|"oui"| Q["RuntimeResponse::Yielded -> le modele appelle wait"]
    P -->|"non"| R["RuntimeResponse::Result (texte/images, error_text)"]
    Q --> S["wait : Poll -> reprise jusqu'a Result / Yielded / Terminated"]
```

## 7. Diagramme de séquence (appel d'outil imbriqué depuis le JS)

```mermaid
sequenceDiagram
    participant JS as "Script JS (tools.x(args))"
    participant CB as "tool_callback (thread V8)"
    participant RT as "run_runtime (boucle thread)"
    participant CC as "run_cell_control (Tokio)"
    participant DG as "CodeModeSessionDelegate (hote)"

    JS->>CB: "appel tools.x(args)"
    CB->>CB: "cree PromiseResolver + id (tool-N)"
    CB-->>JS: "retourne une Promise (en attente)"
    CB->>CC: "RuntimeEvent::ToolCall { id, name, kind, input }"
    CC->>DG: "delegate.invoke_tool(CodeModeNestedToolCall, cancellation_token)"
    alt "succes"
        DG-->>CC: "Ok(JsonValue)"
        CC->>RT: "RuntimeCommand::ToolResponse { id, result }"
        RT->>RT: "resolve_tool_response -> resolver.resolve(json_to_v8)"
    else "echec"
        DG-->>CC: "Err(String)"
        CC->>RT: "RuntimeCommand::ToolError { id, error_text }"
        RT->>RT: "resolve_tool_response -> resolver.reject(string)"
    end
    RT->>RT: "perform_microtask_checkpoint + completion_state"
    RT-->>JS: "la Promise se resout/rejette ; le script continue"
```

## 8. Points d'attention

- **Un thread OS par cellule** : chaque cellule démarre un thread dédié
  (`thread::spawn` dans `spawn_runtime`) propriétaire de son isolat V8 ; la
  boucle de contrôle Tokio (`run_cell_control`) communique avec lui par canaux
  `std::sync::mpsc` (commandes) et `tokio::sync::mpsc` (événements). La
  terminaison forcée du code CPU-bound passe par `v8::IsolateHandle::terminate_execution()`.

- **Sandbox au niveau langage, pas processus** : `install_globals` *supprime*
  `console`, `Atomics`, `SharedArrayBuffer`, `WebAssembly` et tous les `import`
  sont rejetés (`resolve_module` / `dynamic_import_callback`). Le code n'a ni
  réseau, ni FS, ni Node. La feature Cargo `sandbox` ajoute en plus le sandbox
  mémoire natif de V8 (`v8/v8_enable_sandbox`).

- **`exit()` via exception sentinel** : `exit()` pose `exit_requested = true` et
  lève la chaîne `EXIT_SENTINEL`. `is_exit_exception` la reconnaît pour la
  traiter comme une **complétion réussie** (et non une erreur). C'est pourquoi
  toute logique après `exit()` est ignorée.

- **Timers réels mais non bloquants pour la fin** : `setTimeout` lance un thread
  `sleep` qui renverra `TimeoutFired`. Les timeouts en attente **ne** maintiennent
  **pas** la cellule en vie : si le module principal se résout, la cellule se
  termine et les callbacks non échus sont silencieusement abandonnés (comme les
  promesses non `await`-ées). Documenté dans `EXEC_DESCRIPTION_TEMPLATE`.

- **Partage des valeurs stockées par session, pas par cellule** : `start_cell`
  clone l'état `stored_values` au démarrage ; les écritures (`store`) sont
  remontées via `stored_value_writes` et fusionnées dans l'`Inner` **à la
  complétion** de la cellule. Deux cellules de la même session se voient ; deux
  sessions distinctes sont isolées (test `stored_values_are_shared_between_cells_but_not_sessions`).

- **`WaitOutcome` porte la provenance** : une cellule réelle en échec et un
  `wait` sur cellule absente produisent toutes deux un
  `RuntimeResponse::Result { error_text: Some(..) }`. L'enveloppe
  `LiveCell` / `MissingCell` permet à l'hôte de ne traiter que la première comme
  un événement de cycle de vie de cellule.

- **Mode « to-pending » (PauseUntilResumed)** : `execute_to_pending` /
  `wait_to_pending` exposent une frontière *quiescente* déterministe (le runtime
  se met en pause quand sa file de commandes est vide). Utilisé pour la trace
  déterministe (`coder-rollout-trace`) ; `pending_tool_call_ids` permet à l'hôte
  de drainer son transport d'appels d'outils avant de surfacer la pause.

- **Rendu JSON Schema → TypeScript best-effort** : `render_json_schema_to_typescript`
  couvre `const`/`enum`/`anyOf`/`oneOf`/`allOf`/`type`/objets/tableaux mais
  retombe sur `unknown` pour les schémas non reconnus. Il détecte aussi la forme
  `CallToolResult` MCP pour produire `CallToolResult<T>`. C'est de la
  documentation pour le modèle, pas une validation de type stricte.

- **Conversions V8 ↔ JSON via `JSON.stringify`/`parse`** : `v8_value_to_json` et
  `json_to_v8` passent par les fonctions JSON natives de V8. Les valeurs non
  sérialisables (fonctions, cycles, `undefined` seul) renvoient `Ok(None)` ou
  échouent — d'où le message « Only plain serializable objects can be stored. ».

- **`unwrap()` dans les tests uniquement** : le code de production évite
  `unwrap`/`expect` (conforme aux contraintes du workspace) ; les seuls usages
  sont dans les `mod tests` `cfg(test)`.

- **Pas de doctests** (`doctest = false`) : les extraits de cette doc ne sont pas
  compilés par `cargo test`. La couverture vient des tests d'intégration V8 dans
  `service.rs`, `runtime/mod.rs` et des tests de rendu dans `description.rs`.
