# coder-exec

> Sous-commande/mode d'exécution non-interactif (`coder exec`) du CLI Coder.
> Démarre une session agent batch à partir d'un prompt (argument, stdin, ou
> fichier), consomme le flux d'événements de l'app-server in-process et
> produit soit une sortie lisible colorée sur stderr/stdout, soit du JSONL
> structuré sur stdout. Expose aussi `coder exec resume` (reprise de session)
> et `coder exec review` (revue de code).

| | |
|---|---|
| **Couche** | 24 |
| **Type** | lib + bin |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |
| **Binaire** | `coder-exec` (+ dispatch arg0 `coder-linux-sandbox`) |

---

## 1. Rôle et responsabilité

`coder-exec` est le moteur d'exécution **headless** du CLI Coder. Il prend en
charge trois opérations :

- **Nouveau tour** (`coder exec [PROMPT]`) : démarre un thread neuf, envoie le
  prompt (texte + images optionnelles, JSON Schema de sortie optionnel), puis
  consomme les événements jusqu'à `TurnCompleted` ou erreur fatale.
- **Reprise** (`coder exec resume`) : localise un thread existant par UUID,
  nom ou `--last`, le reprend via `thread/resume` et injecte un nouveau tour.
- **Revue** (`coder exec review`) : déclenche une passe de revue de code
  (`review/start`) sur les changements non commités, une branche de base, un
  commit ou des instructions libres.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas la logique agent ni les outils (c'est `coder-core`,
  `coder-app-server`, etc.).
- Elle ne gère pas les approbations interactives : toute demande
  d'approbation (`CommandExecutionRequestApproval`, `FileChangeRequestApproval`,
  `ApplyPatchApproval`, `ExecCommandApproval`, `PermissionsRequestApproval`,
  `ToolRequestUserInput`, `DynamicToolCall`) est rejetée automatiquement avec
  un message d'erreur.
- Les élicitations MCP (`McpServerElicitationRequest`) sont auto-annulées
  (action `Cancel`) sans interaction.
- Elle n'est pas `coder-exec-server` (le serveur d'exécution distant) ; c'est
  le mode batch/headless du CLI.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-app-server-client` — `InProcessAppServerClient`, `EnvironmentManager`,
    `ExecServerRuntimePaths`, `InProcessClientStartArgs`, `InProcessServerEvent`.
  - `coder-app-server-protocol` — `ClientRequest`, `ServerNotification`,
    `ServerRequest`, `ThreadStartParams`, `ThreadResumeParams`, `TurnStartParams`,
    `ReviewStartParams`, `ThreadItem`, `TurnStatus`, et tous les types de statut.
  - `coder-arg0` — `Arg0DispatchPaths`, `arg0_dispatch_or_else` (dispatch binaire
    par arg0 : `coder-linux-sandbox`).
  - `coder-cloud-config` — `cloud_config_bundle_loader_for_storage`.
  - `coder-config` — `ConfigLoadOptions`, `LoaderOverrides`, `format_config_error_with_source`.
  - `coder-core` — `Config`, `ConfigBuilder`, `ConfigOverrides`, `StateDbHandle`,
    `check_execpolicy_for_warnings`, `find_coder_home`, `init_state_db`,
    `find_thread_meta_by_name_str`, `otel_init`.
  - `coder-feedback` — `CoderFeedback`.
  - `coder-git-utils` — `get_git_repo_root` (vérification dépôt Git obligatoire).
  - `coder-login` — `AuthConfig`, `enforce_login_restrictions`,
    `set_default_originator`, `set_default_client_residency_requirement`.
  - `coder-model-provider-info` — `WireApi`, `LMSTUDIO_OSS_PROVIDER_ID`,
    `OLLAMA_OSS_PROVIDER_ID`, `get_default_model_for_oss_provider`.
  - `coder-otel` — `set_parent_from_context`, `traceparent_context_from_env`.
  - `coder-protocol` — `SessionId`, `ThreadId`, `AskForApproval`,
    `SessionConfiguredEvent`, `RolloutLine`, `RolloutItem`, `ReviewRequest`,
    `ReviewTarget`, `UserInput`, `PermissionProfile`, `ActivePermissionProfile`,
    `SandboxMode`, `ApprovalsReviewer`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf`,
    `canonicalize_existing_preserving_symlinks`.
  - `coder-utils-cli` — `SharedCliOptions`, `CliConfigOverrides`.
  - `coder-utils-oss` — `ensure_oss_provider_ready`, `get_default_model_for_oss_provider`.
  - `coder-utils-sandbox-summary` — `summarize_permission_profile` (ligne
    `sandbox:` du résumé de configuration).
- **Dépendances externes notables** :
  - `clap` (features `derive`) — parsing CLI.
  - `owo-colors` — coloration ANSI conditionnelle sur stderr.
  - `serde` / `serde_json` — sérialisation JSONL.
  - `supports-color` — détection automatique du support couleur.
  - `tokio` (features `io-std`, `macros`, `process`, `rt-multi-thread`, `signal`)
    — runtime async, signal Ctrl-C.
  - `tracing` / `tracing-subscriber` — logs filtrés sur stderr + couche OTEL.
  - `ts-rs` — génération de types TypeScript depuis `exec_events`.
  - `uuid` — parsing d'UUID pour la résolution de session.
- **Dépendances de développement** :
  - `assert_cmd`, `predicates` — tests CLI end-to-end.
  - `coder-apply-patch`, `coder-utils-cargo-bin`, `core_test_support` — support
    de test.
  - `wiremock` — mock HTTP pour les tests d'authentification/serveur.
  - `opentelemetry`, `opentelemetry_sdk`, `tracing-opentelemetry` — vérification
    de la propagation de trace dans les tests.
  - `walkdir`, `tempfile`, `libc`, `pretty_assertions` — utilitaires de test.
- **Crates dépendantes** : `coder-cli` (seul consommateur direct de la lib).

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Orchestration complète : chargement config, auth, OTEL, démarrage session, boucle événements, réexporte l'API publique. |
| `main.rs` | — | Point d'entrée binaire : `arg0_dispatch_or_else`, parse `TopCli` (fusion des overrides `-c`), délègue à `run_main`. |
| `cli` | **pub** | `Cli`, `Command`, `ResumeArgs`, `ReviewArgs`, `Color`, `ExecSharedCliOptions`. Interface clap complète. |
| `event_processor` | privé | Trait `EventProcessor` + `CoderStatus` + `handle_last_message` / `write_last_message_file`. |
| `event_processor_with_human_output` | `pub(crate)` | Implémentation humaine : coloration ANSI owo-colors, résumé config, items formatés sur stderr, sortie finale sur stdout si non-TTY. |
| `event_processor_with_jsonl_output` | **pub** (`pub(crate)` dans le module) | Implémentation JSONL : mappage `ServerNotification` → `ThreadEvent`, gestion des `item_id`, `TodoList` courante, collecte pour tests. |
| `exec_events` | **pub** (`pub(crate)` dans le module) | Types de sortie JSONL exportés : `ThreadEvent`, `ThreadItem`, `ThreadItemDetails` et toutes les variantes. Génération TypeScript via `ts-rs`. |
| `lib_tests` | `#[cfg(test)]` | Tests unitaires de `lib.rs` (decode prompt, `should_backfill_turn_completed_items`, etc.). |
| `cli_tests` | `#[cfg(test)]` | Tests unitaires du parsing CLI. |
| `event_processor_with_human_output_tests` | `#[cfg(test)]` | Tests des helpers `should_print_final_message_*`, `blended_total`. |
| `event_processor_with_jsonl_output_tests` | `#[cfg(test)]` | Tests unitaires de la traduction `ServerNotification` → `ThreadEvent`. |
| `main_tests` | `#[cfg(test)]` | Tests de `main.rs`. |
| `tests/all.rs` | intégration | Agrège `suite::*` + `event_processor_with_json_output`. |
| `tests/suite/` | intégration | 12 modules : `add_dir`, `apply_patch`, `approval_policy`, `auth_env`, `ephemeral`, `mcp_required_exit`, `originator`, `output_schema`, `prompt_stdin`, `resume`, `sandbox`, `server_error_exit`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types et traits

**`cli`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Cli` | pub | Struct clap racine : `command?`, `strict_config`, `shared`, `skip_git_repo_check`, `ephemeral`, `ignore_user_config`, `ignore_rules`, `removed_full_auto`, `output_schema?`, `config_overrides`, `color`, `json`, `last_message_file?`, `prompt?`. `Deref<Target=SharedCliOptions>`. |
| `enum Command` | pub | `Resume(ResumeArgs)`, `Review(ReviewArgs)`. Sous-commandes `coder exec`. |
| `struct ResumeArgs` | pub | `session_id?`, `last: bool`, `all: bool`, `images: Vec<PathBuf>`, `prompt?`. Reinterprétation du positional quand `--last`. |
| `struct ResumeArgsRaw` | privé | Forme brute clap de `ResumeArgs` avant reinterprétation du positional. |
| `struct ReviewArgs` | pub | `uncommitted: bool`, `base?`, `commit?`, `commit_title?`, `prompt?`. Arguments pour `coder exec review`. |
| `enum Color` | pub | `Always`, `Never`, `Auto` (défaut). Contrôle couleur ANSI. |
| `struct ExecSharedCliOptions` | pub | Newtype sur `SharedCliOptions` qui marque `model`, `dangerously_bypass_approvals_and_sandbox`, `bypass_hook_trust` comme `global(true)` pour les sous-commandes. |

**`event_processor`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum CoderStatus` | pub (réexport) | `Running` — continuer la boucle ; `InitiateShutdown` — envoyer `thread/unsubscribe` et quitter. |
| `trait EventProcessor` | `pub(crate)` | Abstraction commune : `print_config_summary`, `process_server_notification`, `process_warning`, `print_final_output`. |
| `fn handle_last_message` | `pub(crate)` | Écrit le dernier message agent dans `--output-last-message`. Avertit si absent. |
| `fn write_last_message_file` | privé | `std::fs::write` avec warning sur stderr en cas d'erreur. |

**`event_processor_with_human_output`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct EventProcessorWithHumanOutput` | `pub(crate)` | Rendu humain. Champs : styles owo-colors (`bold`, `cyan`, `dimmed`, `green`, `italic`, `magenta`, `red`, `yellow`), `show_agent_reasoning`, `show_raw_agent_reasoning`, `last_message_path?`, `final_message?`, `final_message_rendered`, `emit_final_message_on_shutdown`, `last_total_token_usage?`. |
| `fn create_with_ansi` | `pub(crate)` | Constructeur : active ou désactive les styles ANSI. |
| `fn render_item_started` | privé | Affiche le début d'item sur stderr (exec, mcp, web search, apply patch, collab). |
| `fn render_item_completed` | privé | Affiche la fin d'item sur stderr avec statut coloré. |
| `fn config_summary_entries` | privé | Construit les paires clé/valeur du résumé (`workdir`, `model`, `provider`, `approval`, `sandbox`, `reasoning effort`?, `session id`). |
| `fn reasoning_text` | privé | Choisit entre contenu brut et résumé de raisonnement selon `show_raw_agent_reasoning`. |
| `fn final_message_from_turn_items` | privé | Cherche le dernier `AgentMessage` puis le dernier `Plan` dans les items du tour. |
| `fn blended_total` | privé | Calcule les tokens facturés (non-cached input + output). |
| `fn should_print_final_message_to_stdout` | privé | Vrai si stdout est redirigé (non-TTY) — cas pipeline. |
| `fn should_print_final_message_to_tty` | privé | Vrai si message non encore rendu et les deux flux sont TTY — cas interactif sans scroll. |

**`event_processor_with_jsonl_output`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct EventProcessorWithJsonOutput` | pub | Processeur JSONL. Champs : `last_message_path?`, `next_item_id: AtomicU64`, `raw_to_exec_item_id: HashMap<String,String>`, `running_todo_list?`, `last_total_token_usage?`, `last_critical_error?`, `final_message?`, `emit_final_message_on_shutdown`. |
| `struct RunningTodoList` | privé | `item_id: String`, `items: Vec<TodoItem>`. État de la todo-list courante entre les `TurnPlanUpdated`. |
| `struct CollectedThreadEvents` | pub | `events: Vec<ThreadEvent>`, `status: CoderStatus`. Résultat retourné par `collect_thread_events` (utilisable dans les tests sans I/O). |
| `fn new` | pub | Constructeur. |
| `fn final_message` | pub | Accesseur `Option<&str>`. |
| `fn next_item_id` | privé | Génère `"item_N"` (compteur atomique). |
| `fn emit` | privé | Sérialise un `ThreadEvent` en JSON et écrit sur stdout (seul `#[allow(clippy::print_stdout)]` de la crate). |
| `fn usage_from_last_total` | privé | Convertit `ThreadTokenUsage` → `Usage`. |
| `fn map_todo_items` | pub | Convertit `Vec<TurnPlanStep>` → `Vec<TodoItem>`. |
| `fn map_item_with_id` | privé | Mappage `ThreadItem` (protocole) → `ExecThreadItem` (exec) avec injection d'id. |
| `fn started_item_id` | privé | Crée ou retrouve l'id d'un item started (table `raw_to_exec_item_id`). |
| `fn completed_item_id` | privé | Retire l'id de la table (ou génère un nouvel id si absent). |
| `fn map_started_item` | privé | Mappe un `ItemStarted` (ignore `AgentMessage`/`Reasoning`). |
| `fn map_completed_item_mut` | privé | Mappe un `ItemCompleted` (émet `AgentMessage`/`Reasoning` directement). |
| `fn reconcile_unfinished_started_items` | privé | Après `TurnCompleted`, émet `ItemCompleted` pour les items still-running non encore fermés. |
| `fn final_message_from_turn_items` | privé | Même logique que dans le processeur humain. |
| `fn thread_started_event` | pub | Construit `ThreadEvent::ThreadStarted` depuis `SessionConfiguredEvent`. |
| `fn collect_warning` | pub | Wrappe un warning en `CollectedThreadEvents` (item `Error`). |
| `fn collect_thread_events` | pub | Traduit une `ServerNotification` en `CollectedThreadEvents` (coeur testable). |

**`exec_events`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum ThreadEvent` | pub | Event racine JSONL : `ThreadStarted`, `TurnStarted`, `TurnCompleted`, `TurnFailed`, `ItemStarted`, `ItemUpdated`, `ItemCompleted`, `Error`. Sérialisé avec `"type"` discriminant. Dérivé `TS`. |
| `struct ThreadStartedEvent` | pub | `thread_id: String`. |
| `struct TurnStartedEvent` | pub | Struct vide (défaut). |
| `struct TurnCompletedEvent` | pub | `usage: Usage`. |
| `struct TurnFailedEvent` | pub | `error: ThreadErrorEvent`. |
| `struct Usage` | pub | `input_tokens`, `cached_input_tokens`, `output_tokens`, `reasoning_output_tokens` (tous `i64`). |
| `struct ItemStartedEvent` | pub | `item: ThreadItem`. |
| `struct ItemCompletedEvent` | pub | `item: ThreadItem`. |
| `struct ItemUpdatedEvent` | pub | `item: ThreadItem`. |
| `struct ThreadErrorEvent` | pub | `message: String`. Erreur fatale ou payload de `TurnFailed`. |
| `struct ThreadItem` | pub | `id: String` + `details: ThreadItemDetails` (`#[serde(flatten)]`). |
| `enum ThreadItemDetails` | pub | `AgentMessage`, `Reasoning`, `CommandExecution`, `FileChange`, `McpToolCall`, `CollabToolCall`, `WebSearch`, `TodoList`, `Error`. Tag `"type"` snake_case. |
| `struct AgentMessageItem` | pub | `text: String`. |
| `struct ReasoningItem` | pub | `text: String`. |
| `struct CommandExecutionItem` | pub | `command`, `aggregated_output`, `exit_code?`, `status: CommandExecutionStatus`. |
| `enum CommandExecutionStatus` | pub | `InProgress`, `Completed`, `Failed`, `Declined`. |
| `struct FileChangeItem` | pub | `changes: Vec<FileUpdateChange>`, `status: PatchApplyStatus`. |
| `struct FileUpdateChange` | pub | `path: String`, `kind: PatchChangeKind`. |
| `enum PatchApplyStatus` | pub | `InProgress`, `Completed`, `Failed`. |
| `enum PatchChangeKind` | pub | `Add`, `Delete`, `Update`. |
| `struct McpToolCallItem` | pub | `server`, `tool`, `arguments: JsonValue`, `result?`, `error?`, `status: McpToolCallStatus`. |
| `enum McpToolCallStatus` | pub | `InProgress`, `Completed`, `Failed`. |
| `struct McpToolCallItemResult` | pub | `content: Vec<JsonValue>`, `meta?`, `structured_content?`. Intentionnellement `JsonValue` (pas `rmcp::model::Content`) pour éviter le couplage rmcp et permettre l'export TS/schema. |
| `struct McpToolCallItemError` | pub | `message: String`. |
| `struct CollabToolCallItem` | pub | `tool`, `sender_thread_id`, `receiver_thread_ids`, `prompt?`, `agents_states: HashMap<String,CollabAgentState>`, `status`. |
| `enum CollabTool` | pub | `SpawnAgent`, `SendInput`, `Wait`, `CloseAgent`. |
| `enum CollabAgentStatus` | pub | `PendingInit`, `Running`, `Interrupted`, `Completed`, `Errored`, `Shutdown`, `NotFound`. |
| `struct CollabAgentState` | pub | `status: CollabAgentStatus`, `message?`. |
| `enum CollabToolCallStatus` | pub | `InProgress`, `Completed`, `Failed`. |
| `struct WebSearchItem` | pub | `id`, `query`, `action: WebSearchAction`. |
| `struct TodoListItem` | pub | `items: Vec<TodoItem>`. |
| `struct TodoItem` | pub | `text: String`, `completed: bool`. |
| `struct ErrorItem` | pub | `message: String`. Item non-fatal. |

**`lib.rs` (types et fonctions privés)**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum InitialOperation` | privé | `UserTurn { items, output_schema? }`, `Review { review_request }`. Discrimine le flux de démarrage. |
| `enum StdinPromptBehavior` | privé | `RequiredIfPiped`, `Forced` (`-`), `OptionalAppend`. Contrôle la lecture stdin. |
| `struct RequestIdSequencer` | privé | Compteur `i64` pour les `RequestId::Integer`. Méthode `next() -> RequestId`. |
| `struct ExecRunArgs` | privé | Agrégat des arguments de `run_exec_session` : `in_process_start_args`, `state_db?`, `command?`, `config`, `dangerously_bypass_approvals_and_sandbox`, `exec_span`, `images`, `json_mode`, `last_message_file?`, `model_provider?`, `oss`, `output_schema_path?`, `prompt?`, `skip_git_repo_check`, `stderr_with_ansi`. |
| `enum PromptDecodeError` | privé | `InvalidUtf8 { valid_up_to }`, `InvalidUtf16 { encoding }`, `UnsupportedBom { encoding }`. Erreurs de décodage stdin. |
| `const DEFAULT_ANALYTICS_ENABLED: bool` | privé | `true`. |
| `const EXEC_DEFAULT_LOG_FILTER: &str` | privé | `"error,opentelemetry_sdk=off,opentelemetry_otlp=off"`. |

### 4.2 Fonctions de `lib.rs`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `pub async fn run_main(cli: Cli, arg0_paths: Arg0DispatchPaths) -> anyhow::Result<()>` | pub | Point d'entrée principal : déstructure le CLI, charge la config, init OTEL, construit `InProcessClientStartArgs`, délègue à `run_exec_session`. |
| `async fn build_exec_config<B,F>(overrides, preserve, build_config) -> io::Result<Config>` | privé | Charge la config avec `approval_policy: Never` par défaut ; si le reviewer résolu est `AutoReview` et que `preserve=false`, recharge sans forcer la politique. |
| `async fn load_config_toml_or_exit(…) -> ConfigToml` | privé | Wrapper autour de `load_config_as_toml_with_cli_and_load_options` avec exit(1) et message d'erreur formaté. |
| `async fn run_exec_session(args: ExecRunArgs) -> anyhow::Result<()>` | privé | Boucle principale : démarre/reprend le thread, envoie le tour, sélectionne le `EventProcessor`, consomme `InProcessServerEvent` en boucle `tokio::select!` (signal Ctrl-C + événements), appelle `shutdown()` et `print_final_output()`. |
| `fn thread_start_params_from_config(config) -> ThreadStartParams` | privé | Construit les paramètres `thread/start` depuis `Config`. |
| `fn thread_resume_params_from_config(config, thread_id) -> ThreadResumeParams` | privé | Construit les paramètres `thread/resume`. |
| `fn permissions_selection_from_config(config) -> Option<String>` | privé | Extrait l'id du profil de permission actif. |
| `fn permission_profile_id_from_active_profile(active) -> String` | privé | Retourne `active.id`. |
| `fn sandbox_mode_from_permission_profile(profile, cwd) -> Option<SandboxMode>` | privé | Traduit un `PermissionProfile` en `SandboxMode` app-server (Disabled→DangerFullAccess, full-disk-write→DangerFullAccess, cwd-writable→WorkspaceWrite, sinon ReadOnly). |
| `fn approvals_reviewer_override_from_config(config) -> Option<ApprovalsReviewer>` | privé | Wraps `config.approvals_reviewer.into()`. |
| `async fn send_request_with_response<T>(client, request, method) -> Result<T,String>` | privé | Appel `client.request_typed` avec message d'erreur préfixé du nom de méthode. |
| `fn session_configured_from_thread_start_response(response, config) -> Result<SessionConfiguredEvent,String>` | privé | Construit `SessionConfiguredEvent` depuis `ThreadStartResponse`. |
| `fn session_configured_from_thread_resume_response(response, config) -> Result<SessionConfiguredEvent,String>` | privé | Idem depuis `ThreadResumeResponse`. |
| `fn session_configured_from_thread_response(…16 args…) -> Result<SessionConfiguredEvent,String>` | privé | Implémentation commune (parse UUIDs, construit l'event). |
| `fn review_target_to_api(target: ReviewTarget) -> ApiReviewTarget` | privé | Mappage 1:1 `coder_protocol::ReviewTarget` → `coder_app_server_protocol::ReviewTarget`. |
| `fn lagged_event_warning_message(skipped: usize) -> String` | privé | Message de warning pour les événements droppés sous backpressure. |
| `fn should_process_notification(notification, thread_id, turn_id) -> bool` | privé | Filtre les notifications par `thread_id`/`turn_id` (certaines comme `ConfigWarning`/`DeprecationNotice` passent inconditionnellement). |
| `async fn maybe_backfill_turn_completed_items(ephemeral, client, ids, notification)` | privé | Sur `TurnCompleted` avec `items` vide et thread non éphémère, fait un `thread/read` pour récupérer les items finaux (recovery de backpressure in-process). |
| `fn should_backfill_turn_completed_items(ephemeral, notification) -> bool` | privé | Vrai si `TurnCompleted` + `items.is_empty()` + `!ephemeral`. |
| `fn turn_items_for_thread(thread, turn_id) -> Option<Vec<ThreadItem>>` | privé | Cherche le tour par id dans `thread.turns`. |
| `fn all_thread_source_kinds() -> Vec<ThreadSourceKind>` | privé | Retourne toutes les variantes (filtre inclusif pour `thread/list`). |
| `async fn latest_thread_cwd(thread) -> PathBuf` | privé | Lit le `TurnContext` le plus récent dans le fichier rollout pour obtenir le cwd du dernier tour. |
| `async fn parse_latest_turn_context_cwd(path) -> Option<PathBuf>` | privé | Lit le fichier rollout JSONL en sens inverse et retourne le premier `TurnContext.cwd` trouvé. |
| `fn cwds_match(current, session) -> bool` | privé | Délègue à `path_utils::paths_match_after_normalization`. |
| `async fn resolve_resume_thread_id(client, config, state_db?, args) -> anyhow::Result<Option<String>>` | privé | Résout l'id de thread à reprendre : par `--last` (scan paginé + filtre cwd), par UUID direct, par nom exact (state_db), par nom dans rollout (`find_thread_meta_by_name_str`), par recherche paginée `thread/list`. |
| `fn resume_lookup_model_providers(config, args) -> Option<Vec<String>>` | privé | Filtre par provider courant quand `--last`, sinon `None` (tous). |
| `fn canceled_mcp_server_elicitation_response() -> Result<Value,String>` | privé | Encode la réponse `McpServerElicitationAction::Cancel`. |
| `async fn request_shutdown(client, ids, thread_id) -> Result<(),String>` | privé | Envoie `thread/unsubscribe`. |
| `async fn resolve_server_request(client, request_id, value, method) -> Result<(),String>` | privé | `client.resolve_server_request`. |
| `async fn reject_server_request(client, request_id, method, reason) -> Result<(),String>` | privé | `client.reject_server_request` avec code `-32000`. |
| `fn server_request_method_name(request) -> String` | privé | Extrait le champ `"method"` via serde pour les logs. |
| `async fn handle_server_request(client, request, error_seen)` | privé | Dispatch des `ServerRequest` : élicitations MCP → Cancel ; toutes les approbations → reject. |
| `fn load_output_schema(path?) -> Option<Value>` | privé | Lit et parse un fichier JSON Schema depuis `--output-schema`. Exit(1) si invalide. |
| `fn decode_prompt_bytes(input: &[u8]) -> Result<String,PromptDecodeError>` | privé | Détecte et décode UTF-8 BOM, UTF-16LE/BE, UTF-32 (rejeté), puis UTF-8 strict. |
| `fn decode_utf16(input, encoding, decode_unit) -> Result<String,PromptDecodeError>` | privé | Décodage UTF-16 générique (LE ou BE). |
| `fn read_prompt_from_stdin(behavior: StdinPromptBehavior) -> Option<String>` | privé | Lit stdin selon le comportement demandé. Exit(1) si absent ou invalide. |
| `fn prompt_with_stdin_context(prompt, stdin_text) -> String` | privé | Combine prompt + bloc `<stdin>...</stdin>`. |
| `fn resolve_prompt(prompt_arg?) -> String` | privé | Résout `"-"` → stdin forcé, absent → stdin requis si non-TTY. |
| `fn resolve_root_prompt(prompt_arg?) -> String` | privé | Prompt racine : stdin optionnel en append si tuyau ouvert. |
| `fn build_review_request(args: &ReviewArgs) -> anyhow::Result<ReviewRequest>` | privé | Construit `ReviewRequest` depuis les flags CLI (`--uncommitted`, `--base`, `--commit`, prompt libre). |
| `fn exec_root_span() -> tracing::Span` | privé | Crée le span racine OTEL `coder.exec` avec champs `thread.id` et `turn.id`. |
| `fn exec_stderr_env_filter() -> EnvFilter` | privé | Filtre par défaut `EXEC_DEFAULT_LOG_FILTER` ou `RUST_LOG`. |

### 4.3 API publique exportée (`pub use` depuis `lib.rs`)

| Réexport | Source |
|----------|--------|
| `Cli` | `cli::Cli` |
| `Command` | `cli::Command` |
| `ReviewArgs` | `cli::ReviewArgs` |
| `CoderStatus` | `event_processor_with_jsonl_output::CoderStatus` |
| `CollectedThreadEvents` | `event_processor_with_jsonl_output::CollectedThreadEvents` |
| `EventProcessorWithJsonOutput` | `event_processor_with_jsonl_output::EventProcessorWithJsonOutput` |
| `AgentMessageItem` | `exec_events` |
| `CollabAgentState` | `exec_events` |
| `CollabAgentStatus` | `exec_events` |
| `CollabTool` | `exec_events` |
| `CollabToolCallItem` | `exec_events` |
| `CollabToolCallStatus` | `exec_events` |
| `CommandExecutionItem` | `exec_events` |
| `CommandExecutionStatus` | `exec_events` |
| `ErrorItem` | `exec_events` |
| `FileChangeItem` | `exec_events` |
| `FileUpdateChange` | `exec_events` |
| `ItemCompletedEvent` | `exec_events` |
| `ItemStartedEvent` | `exec_events` |
| `ItemUpdatedEvent` | `exec_events` |
| `McpToolCallItem` | `exec_events` |
| `McpToolCallItemError` | `exec_events` |
| `McpToolCallItemResult` | `exec_events` |
| `McpToolCallStatus` | `exec_events` |
| `PatchApplyStatus` | `exec_events` |
| `PatchChangeKind` | `exec_events` |
| `ReasoningItem` | `exec_events` |
| `ThreadErrorEvent` | `exec_events` |
| `ThreadEvent` | `exec_events` |
| `ExecThreadItem` (alias de `ThreadItem`) | `exec_events` |
| `ThreadItemDetails` | `exec_events` |
| `ThreadStartedEvent` | `exec_events` |
| `TodoItem` | `exec_events` |
| `TodoListItem` | `exec_events` |
| `TurnCompletedEvent` | `exec_events` |
| `TurnFailedEvent` | `exec_events` |
| `TurnStartedEvent` | `exec_events` |
| `Usage` | `exec_events` |
| `WebSearchItem` | `exec_events` |
| `run_main` | `lib.rs` |

## 5. Diagramme d'architecture (modules et relations)

```mermaid
graph TD
    subgraph bin["binaire coder-exec"]
        MAIN["main.rs\narg0_dispatch_or_else\nTopCli::parse\nrun_main"]
    end

    subgraph lib["lib coder_exec"]
        LIB["lib.rs\nrun_main · run_exec_session\nbuild_exec_config\nresolve_resume_thread_id\nhandle_server_request"]
        CLI["cli.rs\nCli · Command\nResumeArgs · ReviewArgs\nColor · ExecSharedCliOptions"]
        EP["event_processor.rs\ntrait EventProcessor\nCoderStatus\nhandle_last_message"]
        EPH["event_processor_with_human_output.rs\nEventProcessorWithHumanOutput\novo-colors · stderr · stdout"]
        EPJ["event_processor_with_jsonl_output.rs\nEventProcessorWithJsonOutput\nCollectedThreadEvents"]
        EV["exec_events.rs\nThreadEvent · ThreadItem\nThreadItemDetails\n(ts-rs → TypeScript)"]
    end

    MAIN -->|"run_main(Cli, Arg0)"| LIB
    LIB --> CLI
    LIB -->|"Box(dyn EventProcessor)"| EP
    EP -->|"impl"| EPH
    EP -->|"impl"| EPJ
    EPJ -->|"émet"| EV
    LIB -->|"pub use"| EV
    LIB -->|"pub use"| EPJ

    LIB -.->|"thread/start\nthread/resume\nturn/start\nreview/start\nthread/read\nthread/list\nthread/unsubscribe\nturn/interrupt"| ASC["coder-app-server-client\nInProcessAppServerClient"]
    LIB -.->|"Config · ConfigBuilder"| CORE["coder-core"]
    LIB -.->|"enforce_login_restrictions"| LOGIN["coder-login"]
    LIB -.->|"traceparent_context_from_env"| OTEL["coder-otel"]
    LIB -.->|"get_git_repo_root"| GIT["coder-git-utils"]
    EPH -.->|"summarize_permission_profile"| SBS["coder-utils-sandbox-summary"]
```

## 6. Diagramme de flux (cycle de vie d'une session exec)

```mermaid
flowchart TD
    A["CLI parse\nTopCli::parse"] --> B["run_main\nCharge config\nAuth + OTEL"]
    B --> C{"Command ?"}
    C -->|"Review"| DR["build_review_request\nInitialOperation::Review"]
    C -->|"Resume"| RES["resolve_resume_thread_id\nthread/list ou UUID direct\nou state_db name lookup"]
    C -->|"None"| UT["resolve_root_prompt\nInitialOperation::UserTurn"]

    B --> D["InProcessAppServerClient::start"]
    RES -->|"thread_id trouvé"| TR["thread/resume"]
    RES -->|"non trouvé"| TS["thread/start"]
    UT --> TS
    DR --> TS

    TS & TR --> SC["SessionConfiguredEvent\n(depuis réponse start/resume)"]
    SC --> EP["EventProcessor::print_config_summary"]
    EP --> TURN["turn/start ou review/start"]

    TURN --> LOOP["Boucle tokio::select"]
    LOOP -->|"Ctrl-C"| INT["turn/interrupt"]
    INT --> LOOP
    LOOP -->|"ServerRequest"| SR["handle_server_request\nauto-reject approvals\nMCP elicitation → Cancel"]
    SR --> LOOP
    LOOP -->|"ServerNotification"| NOTIF["should_process_notification\nmaybe_backfill_turn_completed_items\nEventProcessor::process_server_notification"]
    NOTIF -->|"Running"| LOOP
    NOTIF -->|"InitiateShutdown"| SHUT["thread/unsubscribe\nprint_final_output\nexit(1) si error_seen"]
    LOOP -->|"canal fermé"| SHUT
```

## 7. Diagramme de séquence (mode `--json`, traduction JSONL)

```mermaid
sequenceDiagram
    participant AppServer as "coder-app-server (in-process)"
    participant RunLoop as "run_exec_session (lib.rs)"
    participant JsonProc as "EventProcessorWithJsonOutput"
    participant Stdout as "stdout (JSONL)"

    AppServer->>RunLoop: ServerNotification::TurnStarted
    RunLoop->>JsonProc: process_server_notification(TurnStarted)
    JsonProc->>Stdout: {"type":"turn.started"}

    AppServer->>RunLoop: ServerNotification::ItemStarted(CommandExecution)
    RunLoop->>JsonProc: process_server_notification(ItemStarted)
    JsonProc->>JsonProc: started_item_id("raw_abc") → "item_0"
    JsonProc->>Stdout: {"type":"item.started","id":"item_0","type":"command_execution",...}

    AppServer->>RunLoop: ServerNotification::TurnPlanUpdated(plan)
    RunLoop->>JsonProc: process_server_notification(TurnPlanUpdated)
    JsonProc->>JsonProc: running_todo_list = Some(RunningTodoList "item_1")
    JsonProc->>Stdout: {"type":"item.started","id":"item_1","type":"todo_list",...}

    AppServer->>RunLoop: ServerNotification::ItemCompleted(CommandExecution)
    RunLoop->>JsonProc: process_server_notification(ItemCompleted)
    JsonProc->>JsonProc: completed_item_id("raw_abc") → "item_0"
    JsonProc->>Stdout: {"type":"item.completed","id":"item_0",...}

    AppServer->>RunLoop: ServerNotification::ItemCompleted(AgentMessage)
    RunLoop->>JsonProc: process_server_notification(ItemCompleted)
    JsonProc->>JsonProc: final_message = Some(text)
    JsonProc->>Stdout: {"type":"item.completed","id":"item_2","type":"agent_message",...}

    AppServer->>RunLoop: ServerNotification::TurnCompleted(Completed)
    RunLoop->>JsonProc: process_server_notification(TurnCompleted)
    JsonProc->>JsonProc: close running_todo_list item_1
    JsonProc->>Stdout: {"type":"item.completed","id":"item_1","type":"todo_list",...}
    JsonProc->>Stdout: {"type":"turn.completed","usage":{...}}
    JsonProc-->>RunLoop: CoderStatus::InitiateShutdown
    RunLoop->>AppServer: thread/unsubscribe
```

## 8. Points d'attention

- **Stdout strictement réservé** : `#![deny(clippy::print_stdout)]` est actif
  sur `lib.rs`. Seuls deux points utilisent `print_stdout` explicitement :
  `EventProcessorWithJsonOutput::emit` (JSONL sur stdout en `--json`) et
  `EventProcessorWithHumanOutput::print_final_output` (dernier message si stdout
  n'est pas un TTY). Tout le reste (logs, avertissements, résumé de config,
  items) va sur stderr.

- **`approval_policy: Never` par défaut** : `run_main` force `AskForApproval::Never`
  dans les `ConfigOverrides`. Si le reviewer résolu est `AutoReview`, `build_exec_config`
  recharge sans forcer la politique (cas where le mode auto-review est intentionnel).
  L'option `--yolo` / `dangerously_bypass_approvals_and_sandbox` court-circuite
  cette logique et disable aussi la vérification de dépôt Git.

- **Backfill des items sous backpressure** : le canal in-process peut dropper
  des notifications `ItemCompleted` sous forte charge. `maybe_backfill_turn_completed_items`
  détecte `TurnCompleted` avec `items` vide et fait un `thread/read` pour
  récupérer les items depuis le rollout. Cette recovery ne fonctionne pas pour
  les threads éphémères (pas de rollout sur disque).

- **Résolution de session à la reprise** : `resolve_resume_thread_id` combine
  quatre stratégies dans l'ordre : scan paginé `thread/list` pour `--last`
  (filtré par cwd et provider), UUID direct, recherche dans `state_db` par
  titre exact, puis `find_thread_meta_by_name_str` (rollouts sur disque). Le
  fallback final est une autre recherche `thread/list` avec `search_term`.

- **Décodage stdin multi-encodage** : `decode_prompt_bytes` gère UTF-8 BOM,
  UTF-16LE/BE avec BOM, et rejette UTF-32 avec un message explicite. Les
  encodages non-UTF sans BOM restent responsabilité de l'appelant.

- **`McpToolCallItemResult` utilise `JsonValue` intentionnellement** : pour
  éviter le couplage avec `rmcp::model::Content` et permettre la génération de
  schéma JSON et de types TypeScript via `schemars`/`ts-rs`. Commenté
  explicitement dans le source.

- **`CollabAgentTool::ResumeAgent` → `CollabTool::Wait`** : le mappage dans
  `EventProcessorWithJsonOutput::map_item_with_id` traduit `ResumeAgent` en
  `Wait` côté API publique. Absence de variante `ResumeAgent` dans `CollabTool`
  à documenter si l'écart devient visible côté consommateurs TypeScript.

- **Vérification dépôt Git obligatoire** : par défaut, `run_exec_session` vérifie
  que le cwd est dans un dépôt Git (`get_git_repo_root`). Bypassable avec
  `--skip-git-repo-check` ou `--yolo`. Objectif de sécurité : éviter d'exécuter
  l'agent dans un répertoire quelconque sans contexte.

- **Dispatch arg0** : le binaire `coder-exec` peut se comporter comme
  `coder-linux-sandbox` si invoqué sous ce nom (via symlink ou exec). Le
  dispatch est géré par `coder-arg0::arg0_dispatch_or_else` avant même le
  parsing clap.
