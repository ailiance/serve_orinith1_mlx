# coder-core

> Cœur de l'agent Coder : moteur de conversation (boucle SQ/EQ, tours, tâches),
> dispatch des outils, sessions et threads, sandboxing d'exécution, gestion du
> contexte/compaction, rollout/persistance, MCP, guardian, multi-agents et
> goals. C'est la crate la plus volumineuse du workspace (~440 fichiers,
> ~237 k LOC tous fichiers confondus, ~157 k LOC dans `src/`).

| | |
|---|---|
| **Couche** | 14 |
| **Type** | lib (+ bin `coder-write-config-schema`) |
| **Édition / version** | workspace |
| **Crate name (Rust)** | `coder_core` |

> **Note de cadrage.** Vu la taille (237 k LOC), ce document est une **carte
> d'architecture de référence**, pas un inventaire exhaustif par symbole.
> Il décrit les grands sous-systèmes, leurs **types publics structurants** et
> leurs **points d'entrée** (l'API qu'un autre crate consomme), et résume le
> reste en narratif. L'exhaustivité par-symbole est explicitement hors de
> portée à cette échelle.

---

## 1. Rôle et responsabilité

`coder-core` est le **runtime de l'agent**. Il prend en charge tout le cycle de
vie d'une conversation entre un client (CLI, TUI, app-server) et un modèle :

- **Boucle de soumission/événement (SQ/EQ)** : consomme les `Op` (du protocole
  `coder-protocol`) et émet des `EventMsg`. Le point d'entrée applicatif est
  [`ThreadManager`], qui crée des [`CoderThread`] ; chaque thread embarque une
  `Session` interne qui exécute la boucle (`submission_loop`).
- **Tours (turns) et tâches** : chaque tour est une `SessionTask` (chat
  régulier, review, compaction, commande shell utilisateur) exécutée sur une
  tâche Tokio. La boucle d'un tour orchestre les appels au modèle, le streaming
  de réponses, le dispatch d'outils et la persistance.
- **Outils (tools)** : registre, routeur et orchestrateur d'outils (shell,
  apply_patch, plan, view_image, mcp, multi_agents, goals, code_mode, etc.),
  avec gestion du parallélisme, des approbations et de la sandbox.
- **Exécution sandboxée** : `process_exec_tool_call`, intégration Landlock
  (Linux), Windows sandbox, `unified_exec` (processus persistants), exec-policy.
- **Sessions & threads** : `SessionConfiguration`, `SessionState`,
  `SessionServices`, persistance via `coder-thread-store` et `coder-rollout`.
- **Contexte & compaction** : `ContextManager` (historique modèle, comptage de
  tokens, troncature), fragments de contexte (`context/*`), compaction locale et
  distante (`compact`, `compact_remote`, `compact_remote_v2`).
- **MCP** : `McpManager`, connexions, exposition d'outils, ressources.
- **Multi-agents** : `AgentControl`, registre d'agents, spawn/resume/interrupt,
  communication inter-agents, deux versions de surface d'outils (V1/V2).
- **Guardian** : reviewer automatique d'approbations (exec, patch, réseau, MCP).
- **Goals** : suivi d'objectifs de thread (budget de tokens, statut).
- **Client modèle** : [`ModelClient`] (HTTP streaming + WebSocket Responses),
  retries, temps-réel (realtime).

**Ce que la crate ne fait PAS** :

- Elle ne définit pas le protocole (c'est `coder-protocol`) ni la config brute
  (c'est `coder-config`) ni les spécifications d'outils bas-niveau
  (c'est `coder-tools`).
- Elle n'expose pas d'interface réseau publique (app-server, CLI) : ce sont des
  crates **dépendantes** qui pilotent `coder-core`.
- Pas d'I/O directe sur stdout/stderr : `lib.rs` active
  `#![deny(clippy::print_stdout, clippy::print_stderr)]`.

## 2. Position architecturale

### Dépendances internes principales (cf. `Cargo.toml`)

`coder-protocol` (contrat SQ/EQ, types partagés), `coder-config` (config),
`coder-tools` (specs d'outils), `coder-exec-server` (environnements
d'exécution), `coder-rmcp-client` / `coder-mcp` (MCP), `coder-rollout` +
`coder-rollout-trace` (persistance/trace), `coder-state` (state DB,
`ThreadGoal`), `coder-thread-store` (threads), `coder-core-plugins`,
`coder-core-skills`, `coder-model-provider` + `coder-model-provider-info` +
`coder-models-manager` (modèles), `coder-otel` (télémétrie),
`coder-login` (auth), `coder-feedback` (retour utilisateur), `coder-prompts`,
`coder-sandboxing`, `coder-execpolicy`,
`coder-hooks`, `coder-network-proxy`, `coder-code-mode`, `coder-connectors`,
`coder-context-fragments`, `coder-apply-patch`, `coder-shell-command`,
`coder-extension-api`, `coder-features`, `coder-analytics`,
`coder-windows-sandbox`, et de nombreux `coder-utils-*`.
Sur Unix uniquement : `coder-shell-escalation`.

### Dépendances externes notables

`tokio` (runtime async, process, signal), `async-channel` (files SQ/EQ),
`reqwest` + `eventsource-stream` + `tokio-tungstenite` (HTTP/SSE/WebSocket),
`futures`, `arc-swap` (config hot-swap), `rmcp` (modèle MCP),
`serde`/`serde_json`/`toml`/`toml_edit` (sérialisation), `uuid`, `chrono`,
`image` (view_image), `regex-lite`, `similar` (diffs), `bm25` (recherche),
`libc` (FFI Unix : getpwuid, pre_exec), `which`, `whoami`, `tracing`.

### Crates dépendantes (consommateurs)

`coder-app-server`, `coder-app-server-client`, `coder-app-server-test-client`,
`coder-app-server-transport`, `coder-cli`, `coder-cloud-config`,
`coder-cloud-tasks`, `coder-core-api`, `coder-exec`, `coder-goal-extension`,
`coder-guardian`, `coder-image-generation-extension`, `coder-linux-sandbox`,
`coder-lmstudio`, `coder-mcp-server`, `coder-memories-extension`,
`coder-memories-write`, `coder-ollama`, `coder-skills-extension`,
`coder-utils-oss`, `coder-utils-sandbox-summary`, `coder-web-search-extension`.

## 3. Structure interne (modules de premier niveau)

Extrait de `lib.rs` (déclarations `mod`/`pub mod` + réexports). Les modules sont
nombreux ; le tableau regroupe par sous-système et indique la visibilité.

| Module(s) | Visibilité | Responsabilité |
|-----------|-----------|----------------|
| `thread_manager` | **pub** (réexports) | Point d'entrée applicatif : [`ThreadManager`], [`CoderThread`] via `coder_thread`, démarrage/fork/resume de threads, spawn de subagents. |
| `coder_thread` | **pub** (réexports) | [`CoderThread`] — handle public d'un thread (submit, steer, events, config). |
| `session` (`mod.rs`, `session.rs`, `turn.rs`, `turn_context.rs`, `handlers.rs`, `input_queue.rs`, `mcp.rs`, `multi_agents.rs`, `review.rs`, `rollout_reconstruction.rs`, `inject.rs`, `config_lock.rs`) | `pub(crate)` (+ `TurnContext`, `SteerInputError` pub) | Cœur conversationnel : `Coder`, `Session`, `SessionConfiguration`, boucle `submission_loop`, exécution d'un tour (`run_turn`), handlers des `Op`. |
| `tasks` (`mod.rs`, `regular.rs`, `review.rs`, `compact.rs`, `user_shell.rs`, `lifecycle.rs`) | `pub(crate)` | Trait `SessionTask` + implémentations (chat, review, compaction, shell utilisateur) ; orchestration spawn/abort des tours. |
| `tools` (`router`, `registry`, `orchestrator`, `parallel`, `handlers/*`, `runtimes/*`, `code_mode/*`, `context`, `sandboxing`, `lifecycle`, `events`, `network_approval`, `hosted_spec`, `spec_plan`, `tool_dispatch_trace`) | `pub(crate)` (+ `ToolRouter`, helpers de formatage pub) | Système d'outils : routage, registre, dispatch parallèle, exécution sandboxée, handlers concrets. |
| `client`, `client_common`, `responses_retry` | **pub** (réexports) | [`ModelClient`], `ModelClientSession`, `Prompt`, `ResponseEvent`, `ResponseStream` ; streaming HTTP/WS + retries. |
| `realtime_conversation`, `realtime_context`, `realtime_prompt` | privés / `pub(crate)` | Mode temps-réel (audio/voix), contexte et prompts associés. |
| `config` (`mod.rs`, `edit`, `permissions`, `schema`, `agent_roles`, `managed_features`, `network_proxy_spec`, `otel`, `resolved_permission_profile`) | **pub** | `Config`, `ConfigBuilder`, `Permissions`, `ManagedFeatures`, `NetworkProxySpec` ; chargement et édition de la config runtime. |
| `context` (~30 fichiers) | **pub** | Fragments de contexte modèle-visibles (instructions utilisateur, environnement, plugins, skills, permissions, personnalité, hooks, realtime…). |
| `context_manager` (`history`, `normalize`, `updates`) | `pub(crate)` | `ContextManager` : historique modèle, comptage/troncature de tokens. |
| `compact`, `compact_remote`, `compact_remote_v2` | **pub** (`content_items_to_text`) | Compaction de l'historique (locale + distante v1/v2). |
| `rollout`, `thread_rollout_truncation`, `session_rollout_init_error` | **pub** (réexports) | Persistance des rollouts (réexporte `coder-rollout`), reconstruction, troncature. |
| `mcp`, `mcp_tool_call`, `mcp_openai_file`, `mcp_skill_dependencies`, `mcp_tool_approval_templates`, `mcp_tool_exposure` | **pub** (`McpManager`, `SandboxState`) | Intégration MCP : connexions, appels d'outils, exposition, approbations. |
| `agent` (`control`, `registry`, `role`, `status`, `agent_resolver`) | `pub(crate)` | Multi-agents : `AgentControl`, registre, rôles, résolution de cibles. |
| `coder_delegate` | `pub(crate)` | Exécution déléguée d'un `CoderThread` (interactif / one-shot) pour subagents. |
| `guardian` (`review`, `review_session`, `approval_request`, `prompt`, `metrics`) | `pub(crate)` | Reviewer automatique d'approbations. |
| `goals` | **pub** (`ExternalGoalSet`, `ExternalGoalPreviousStatus`) | Suivi d'objectifs de thread (budget, statut). |
| `exec`, `exec_env`, `exec_policy`, `sandboxing`, `landlock`, `windows_sandbox`, `windows_sandbox_read_grants`, `unified_exec/*`, `spawn` | **pub** (partiel) | Exécution de commandes : sandbox FS/réseau, Landlock, Windows, processus persistants. |
| `state` (`session`, `turn`, `service`, `additional_context`, `auto_compact_window`) | `pub(crate)` | État runtime : `SessionState`, `SessionServices`, `ActiveTurn`, `TurnState`, `TaskKind`. |
| `skills`, `plugins`, `apps`, `connectors` | mixte | Skills, plugins, apps (connecteurs MCP) : découverte, injection, rendu. |
| `hook_runtime` | privé | Exécution des hooks (pre/post tool use, input). |
| `shell`, `shell_detect`, `shell_snapshot` | **pub** (`shell`) | Détection du shell utilisateur, capture d'instantané d'environnement. |
| `attestation` | **pub** | `AttestationContext`, `AttestationProvider` (preuve d'identité de requête). |
| `network_proxy_loader`, `network_policy_decision` | **pub** (partiel) | Chargement/reload du proxy réseau managé, décisions de politique. |
| `installation_id`, `turn_metadata`, `turn_timing`, `turn_diff_tracker`, `memory_usage`, `otel_init`, `event_mapping`, `stream_events_utils`, `safety`, `command_canonicalization`, `personality_migration`, `environment_selection`, `session_startup_prewarm`, `session_prefix`, `web_search`, `review_format`, `apply_patch`, `function_tool`, `user_shell_command`, `util`, `utils`, `mention_syntax`, `sandbox_tags`, `state_db_bridge`, `original_image_detail`, `prompt_debug`, `agents_md` | mixte | Modules transverses (métadonnées de tour, timing, diff, sécurité, métriques, mapping d'events, AGENTS.md, etc.). |
| `test_support` | **pub** | Helpers de test exposés aux crates de test. |

## 4. Inventaire ciblé (API publique structurante)

> Cet inventaire se concentre sur l'**API publique structurante** — les types
> (structs/enums/traits) et points d'entrée qu'un autre crate consomme, et les
> abstractions internes (`pub(crate)`) qui structurent le runtime. L'exhaustivité
> par-symbole sur 237 k LOC est hors de portée ; tout symbole cité existe
> (vérifié par grep dans `src/`).

### 4.1 Points d'entrée applicatifs (façade publique)

**`thread_manager` / `coder_thread`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ThreadManager` | pub | Gestionnaire central des threads. Construit modèles/skills/plugins/MCP, crée et garde les `CoderThread`. |
| `ThreadManager::new(...)` | pub | Construit le manager depuis la config et les sous-managers. |
| `ThreadManager::start_thread(&self, config) -> CoderResult<NewThread>` | pub | Démarre un nouveau thread. |
| `ThreadManager::start_thread_with_options(...)` / `start_thread_with_tools(...)` | pub | Variantes avec [`StartThreadOptions`] / outils dynamiques. |
| `ThreadManager::resume_thread_from_rollout(...)` / `resume_thread_with_history(...)` | pub | Reprise d'un thread depuis un rollout persistant ou une histoire fournie. |
| `ThreadManager::fork_thread(...)` / `fork_thread_from_history(...)` | pub | Fork d'un thread existant (snapshot d'historique). |
| `ThreadManager::spawn_subagent(...)` | pub | Spawn d'un agent enfant (multi-agents). |
| `ThreadManager::get_thread(...)` / `list_thread_ids()` / `remove_thread(...)` | pub | Cycle de vie des threads. |
| `ThreadManager::shutdown_all_threads_bounded(timeout) -> ThreadShutdownReport` | pub | Arrêt borné de tous les threads. |
| `ThreadManager::list_models(...)` / `list_collaboration_modes()` | pub | Découverte de modèles et de modes de collaboration. |
| `struct NewThread` | pub | Résultat d'un démarrage : thread + id + `SessionConfiguredEvent`. |
| `enum ForkSnapshot` | pub | Variante de snapshot pour le fork (incl. tour interrompu). |
| `struct StartThreadOptions` | pub | Options de démarrage (source, parent, dynamic tools, environnements…). |
| `struct ThreadShutdownReport` | pub | Bilan d'arrêt (threads arrêtés, timeouts). |
| `fn build_models_manager(...)` / `fn thread_store_from_config(...)` | pub | Helpers de construction (modèles, store de threads). |
| `struct CoderThread` | pub | Handle public d'un thread vivant. |
| `CoderThread::submit(op) -> CoderResult<String>` | pub | Soumet une `Op` (entrée file SQ). |
| `CoderThread::next_event() -> CoderResult<Event>` | pub | Lit le prochain `Event` (file EQ). |
| `CoderThread::steer_input(...)` | pub | Injecte une nouvelle entrée utilisateur dans un tour actif. |
| `CoderThread::inject_response_items(items)` / `inject_if_running(...)` | pub | Injection d'items de réponse. |
| `CoderThread::shutdown_and_wait()` / `wait_until_terminated()` | pub | Arrêt et attente de fin de boucle. |
| `CoderThread::config_snapshot()` / `session_configured()` / `multi_agent_version()` | pub | Introspection de configuration. |
| `CoderThread::apply_external_goal_set(...)` / `apply_external_goal_clear()` | pub | Mutations de goal externes. |
| `struct CoderThreadSettingsOverrides`, `struct ThreadConfigSnapshot` | pub | Overrides et snapshot de config de thread. |
| `type ConversationManager`/`NewConversation`/`CoderConversation` | pub (deprecated) | Alias rétro-compat vers `ThreadManager`/`NewThread`/`CoderThread`. |

### 4.2 Sous-système conversation (boucle SQ/EQ, sessions, tours)

**`session` — `Coder`, `Session`, configuration**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Coder` | pub (interne au crate) | Interface bas-niveau queue-pair (tx_sub/rx_event). Encapsulée par `CoderThread`. |
| `Coder::spawn(args) -> CoderResult<CoderSpawnOk>` | `pub(crate)` | Crée une session et lance `submission_loop` sur une tâche Tokio. |
| `Coder::submit(op)` / `submit_with_trace(...)` / `submit_with_id(...)` | pub | Variantes de soumission (génération d'id, trace W3C). |
| `Coder::steer_input(...)` / `next_event()` / `shutdown_and_wait()` | pub | Pilotage de la boucle. |
| `struct CoderSpawnOk` { `coder`, `thread_id` } | pub | Résultat de spawn. |
| `struct Session` | `pub(crate)` | État vivant d'une conversation (1 tour actif max). Contient `state`, `services`, `active_turn`, `input_queue`, `goal_runtime`, `guardian_review_session`, `conversation` (realtime). |
| `struct SessionConfiguration` | `pub(crate)` | Config effective de session (provider, modèle, instructions, sandbox, cwd, environnements, source…). `apply(updates)` produit une copie modifiée. |
| `struct SessionSettingsUpdate` | `pub(crate)` | Delta de réglages de session (modèle, effort, mode, client app-server…). |
| `enum SteerInputError` | **pub** | Échecs de `steer_input` (pas de tour actif, mismatch d'id, tour non-steerable, entrée vide). |
| `fn submission_loop(session, config, rx_sub)` | privé (`handlers`) | Boucle principale : consomme les `Submission`, dispatch sur les handlers d'`Op`. |
| `handlers::user_input_or_turn(...)`, `exec_approval(...)`, `patch_approval(...)`, `compact(...)`, `review(...)`, `thread_rollback(...)`, `shutdown(...)`, `update_thread_settings(...)`, `refresh_mcp_servers(...)`, `resolve_elicitation(...)`, `inter_agent_communication(...)` … | pub (module) | Un handler par variante d'`Op`. |

**`session::turn` / `turn_context` — exécution d'un tour**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct TurnContext` | **pub** | Contexte immuable d'un tour : modèle, effort de raisonnement, sandbox FS/réseau, cwd, features, télémétrie, skills, environnement. Méthodes : `sandbox_policy()`, `file_system_sandbox_policy()`, `effective_reasoning_effort()`, `model_context_window()`, `resolve_path(...)`, `with_model(...)`. |
| `struct TurnSkillsContext`, `struct TurnEnvironment` | `pub(crate)` | Contexte skills / environnement résolu pour le tour. |
| `fn run_turn(...)` | `pub(crate)` | Pilote un tour : appelle le modèle, streame les réponses, dispatch les outils, persiste. |
| `fn build_prompt(...)` / `built_tools(...)` | `pub(crate)` | Construit le `Prompt` modèle et la liste d'outils visibles du tour. |
| `Session::make_turn_context(...)` / `new_turn_with_sub_id(...)` / `new_default_turn(...)` | `pub(crate)` | Fabriques de `TurnContext`. |

**`tasks` — abstraction de tâche de tour**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `trait SessionTask` | `pub(crate)` | Contrat d'un tour : `kind()`, `span_name()`, `run(...)`, `abort(...)`. |
| `trait AnySessionTask` | `pub(crate)` | Version dyn-compatible (BoxFuture) de `SessionTask`. |
| `struct SessionTaskContext` | `pub(crate)` | Vue des parties de `Session` exposées aux tâches. |
| `struct RegularTask`, `struct ReviewTask`, `struct CompactTask`, `struct UserShellCommandTask` | `pub(crate)` | Implémentations concrètes (chat, review, compaction, shell utilisateur). |
| `enum InterruptedTurnHistoryMarker` | `pub(crate)` | Marqueur model-visible d'un tour interrompu (désactivé / contextual-user / developer). |
| `Session::spawn_task(...)` / `start_task(...)` / `abort_all_tasks(reason)` / `on_task_finished(...)` | pub / `pub(crate)` | Cycle de vie d'un tour (spawn → run → finish/abort). |

### 4.3 Sous-système outils (tools)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ToolRouter` | **pub** | Façade de dispatch d'outils. `from_turn_context(...)`, `model_visible_specs()`, `build_tool_call(item)`, `dispatch_tool_call_with_code_mode_result(...)`, `tool_supports_parallel(call)`. |
| `struct ToolRegistry` | pub | Registre des runtimes d'outils. `dispatch_any(...)`, `tool_exposure(name)`, `supports_parallel_tool_calls(name)`. |
| `trait CoreToolRuntime` | `pub(crate)` | Runtime d'un outil (super-trait de `ToolExecutor<ToolInvocation>`). |
| `struct ToolOrchestrator`, `struct OrchestratorRunResult<Out>` | `pub(crate)` | Orchestration générique d'exécution d'outil (timeout, annulation). |
| `struct ToolCallRuntime` | `pub(crate)` | Exécution parallèle des appels d'outils d'un tour. |
| `struct ToolInvocation`, `enum ToolCallSource` | pub | Invocation concrète d'un outil + provenance (modèle, code-mode…). |
| `struct ToolCall` | pub | Appel d'outil normalisé (nom, arguments, id). |
| Sorties typées : `struct McpToolOutput`, `ToolSearchOutput`, `FunctionToolOutput`, `ApplyPatchToolOutput`, `ExecCommandToolOutput`, `AbortedToolOutput` | pub | Implémentations de `ToolOutput` par famille d'outil. |
| `struct CodeModeService` | `pub(crate)` | Service code-mode (cellules d'exécution, dispatch, wait). |
| `struct NetworkApprovalService` | `pub(crate)` | Décision/observation des approbations réseau (proxy managé). |
| `fn format_exec_output_for_model(...)` / `format_exec_output_str(...)` | pub | Formatage de sortie d'exec pour le modèle (avec troncature). |

**Handlers d'outils concrets** (un `*_spec.rs` + handler par outil) :
`shell`, `apply_patch`, `plan`, `view_image`, `tool_search`, `mcp`,
`mcp_resource` (list/read/templates), `request_user_input`,
`request_permissions`, `request_plugin_install`,
`list_available_plugins_to_install`, `goal` (create/get/update),
`agent_jobs` (spawn sur CSV, report), `multi_agents` (V1 : spawn/wait/send_input/
resume/close) et `multi_agents_v2` (spawn/wait/send_message/followup_task/
list_agents/close), `test_sync`. Runtimes : `runtimes/shell.rs` (avec
escalation Unix et backend zsh-fork), `runtimes/apply_patch.rs`,
`runtimes/unified_exec.rs`.

### 4.4 Sous-système exécution & sandbox

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `fn process_exec_tool_call(...)` | **pub** | Point d'entrée d'exécution d'une commande outil (capture, timeout, sandbox). |
| `struct ExecParams`, `enum ExecCapturePolicy`, `enum ExecExpiration`, `enum ExecExpirationOutcome`, `struct StdoutStream` | pub | Paramètres et politique de capture/expiration d'exec. |
| `fn build_exec_request(...)` | pub | Construit la requête d'exécution. |
| `struct ExecRequest` (`sandboxing`) | pub | Requête d'exécution sandboxée. `execute_env(...)`, `execute_exec_request_with_after_spawn(...)`. |
| `fn spawn_command_under_linux_sandbox(...)` | **pub** | Spawn d'une commande sous sandbox Linux (Landlock). |
| `struct ExecPolicyManager` | `pub(crate)` | Charge et applique l'exec-policy ; `create_exec_approval_requirement_for_command(...)`, `append_amendment_and_update(...)`, `append_network_rule_and_update(...)`. |
| `fn load_exec_policy(...)`, `check_execpolicy_for_warnings(...)`, `format_exec_policy_error_with_source(...)`, `enum ExecPolicyError` | pub | API exec-policy de haut niveau. |
| `struct UnifiedExecProcessManager`, `UnifiedExecContext`, `ExecCommandRequest`, `WriteStdinRequest`, `ProcessStore` | `pub(crate)` | Processus persistants (exec_command / write_stdin) avec buffer head/tail et watcher async. |
| `fn grant_read_root_non_elevated(...)` | **pub** | Octroi de lecture racine Windows non-élevé. |
| `WindowsSandboxLevelExt` | `pub(crate)` | Extension de niveau de sandbox Windows. |

### 4.5 Sous-système état, config, contexte, persistance

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SessionState` | `pub(crate)` | État mutable de session : historique (`ContextManager`), token info, fenêtre d'auto-compaction, rate limits, settings, sélection de connecteurs. |
| `struct SessionServices` | `pub(crate)` | Conteneur central de services partagés (MCP, unified_exec, hooks (ArcSwap), exec_policy, auth, modèles, télémétrie, approvals, guardian, plugins/skills managers, extensions, network proxy, state_db, live_thread, thread_store, model_client, code_mode, environment_manager…). |
| `struct ActiveTurn`, `struct RunningTask`, `struct TurnState`, `enum TaskKind`, `enum MailboxDeliveryPhase`, `struct PendingRequestPermissions` | `pub(crate)` | État d'un tour actif (tâche en cours, approbations/élicitations en attente, mailbox inter-agents). |
| `struct Config`, `struct ConfigBuilder`, `struct Permissions` | **pub** | Config runtime résolue + builder + bloc permissions (sandbox FS/réseau, profils, workspace roots). |
| `struct ManagedFeatures`, `struct NetworkProxySpec`, `struct StartedNetworkProxy`, `struct PermissionProfileSnapshot`, `enum ThreadStoreConfig`, `struct GhostSnapshotConfig`, `struct MultiAgentV2Config` | **pub** | Types de config dérivés. |
| `struct ContextManager`, `struct TotalTokenUsageBreakdown` | `pub(crate)` | Historique modèle-visible : `record_items(...)`, `for_prompt(...)`, `estimate_token_count(...)`, `drop_last_n_user_turns(...)`, `remove_first/last_item(...)`. |
| `fn content_items_to_text(...)` | **pub** | Aplatit du contenu de message en texte (utilisé par la compaction). |
| `fn parse_turn_item(...)` | **pub** | Convertit un item de rollout/event en `TurnItem`. |
| Réexports `rollout` : `RolloutRecorder`, `RolloutRecorderParams`, `SessionMeta`, `Cursor`, `ThreadItem`, `ThreadsPage`, `ThreadSortKey`, `SortDirection`, + helpers `find_thread_*`, `read_session_meta_line`, `parse_cursor`… | **pub** | Persistance des rollouts (réexportée de `coder-rollout`). |
| `struct StateDbHandle`, `fn init_state_db(...)` | **pub** | Pont vers la base d'état (`coder-state`). |
| `struct AgentsMdManager`, consts `DEFAULT_AGENTS_MD_FILENAME`/`LOCAL_AGENTS_MD_FILENAME` | **pub** | Chargement des instructions utilisateur `AGENTS.md`. |

### 4.6 Sous-systèmes MCP, multi-agents, guardian, goals, client

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct McpManager` | **pub** | Gère les serveurs MCP configurés/effectifs et la provenance des outils. |
| `SandboxState` (réexport de `coder-mcp`) | **pub** | État de sandbox partagé avec MCP. |
| `struct AgentControl` | `pub(crate)` | Contrôle multi-agents : `spawn_agent(...)`, `resume_agent_from_rollout(...)`, `send_input(...)`, `send_inter_agent_communication(...)`, `interrupt_agent(...)`, `shutdown_live_agent(...)`. |
| `struct AgentRegistry`, `struct AgentMetadata`, `struct LiveAgent`, `struct ListedAgent`, `enum SpawnAgentForkMode`, `struct SpawnAgentOptions`, `struct SpawnReservation` | `pub(crate)` | Registre et réservation de slots d'agents (depth limit, nicknames, `AgentPath`). |
| `struct GuardianReviewSessionManager`, `enum GuardianReviewSessionOutcome`, `enum GuardianApprovalRequest`, `struct GuardianRejection`, `struct GuardianRejectionCircuitBreaker` | `pub(crate)` | Reviewer automatique : ouvre une session de review éphémère, évalue exec/patch/réseau/MCP, applique un circuit-breaker de rejets. `review_approval_request(...)`, `parse_guardian_assessment(...)`. |
| `struct ExternalGoalSet`, `enum ExternalGoalPreviousStatus`, `struct ExternalGoalPreviousGoal`, `enum GoalRuntimeEvent`, `struct GoalRuntimeState` | **pub** (partiel) / `pub(crate)` | Suivi d'objectifs : `goal_runtime_apply(event)`, `set_thread_goal(...)`, `create_thread_goal(...)`, budget de tokens. |
| `struct ModelClient`, `struct ModelClientSession` | **pub** | Client modèle session-scopé : `stream(...)` (HTTP/SSE/WS), `new_session()`, `summarize_memories(...)`, `prewarm_websocket(...)`. Headers `X_AILIANCE_CODER_*`. |
| `struct Prompt`, `enum ResponseEvent`, `struct ResponseStream` | **pub** | Prompt envoyé au modèle + flux d'événements de réponse. |
| `struct AttestationContext`, `trait AttestationProvider`, `type GenerateAttestationFuture` | **pub** | Attestation d'identité de requête (preuve cryptographique optionnelle). |

## 5. Diagramme — carte des sous-systèmes

```mermaid
graph TD
    subgraph facade["Façade publique"]
        TM["ThreadManager"]
        CT["CoderThread"]
    end

    subgraph conv["Conversation (session/)"]
        CODER["Coder (queue-pair SQ/EQ)"]
        SESS["Session"]
        LOOP["submission_loop + handlers"]
        TURN["run_turn / TurnContext"]
    end

    subgraph tasksub["Tâches (tasks/)"]
        ST["trait SessionTask"]
        RT["RegularTask · ReviewTask"]
        CTk["CompactTask · UserShellCommandTask"]
    end

    subgraph toolsub["Outils (tools/)"]
        ROUTER["ToolRouter"]
        REG["ToolRegistry"]
        ORCH["ToolOrchestrator · ToolCallRuntime"]
        HANDLERS["handlers/* (shell, apply_patch, plan, mcp, multi_agents, goal...)"]
    end

    subgraph execsub["Exécution & sandbox"]
        EXEC["process_exec_tool_call"]
        SBX["sandboxing · landlock · windows_sandbox"]
        UEXEC["unified_exec"]
        POL["ExecPolicyManager"]
    end

    subgraph statesub["État & contexte"]
        SS["SessionState"]
        SVC["SessionServices"]
        CM["ContextManager"]
        COMPACT["compact / compact_remote*"]
        CFG["Config / Permissions"]
    end

    subgraph integ["Intégrations"]
        MCP["McpManager"]
        AGENTS["AgentControl · AgentRegistry"]
        GUARD["Guardian"]
        GOALS["GoalRuntimeState"]
        MODEL["ModelClient"]
        ROLL["RolloutRecorder"]
    end

    TM --> CT --> CODER --> SESS
    SESS --> LOOP --> TURN
    TURN --> ST --> RT & CTk
    TURN --> ROUTER --> REG --> HANDLERS
    HANDLERS --> EXEC --> SBX & UEXEC
    EXEC --> POL
    SESS --> SS & SVC
    SS --> CM --> COMPACT
    SVC --> MCP & AGENTS & GUARD & GOALS & MODEL & ROLL
    SESS --> CFG
    TURN --> MODEL
```

## 6. Diagramme — flux d'un tour de conversation

```mermaid
flowchart TD
    A["Client"] -->|"CoderThread::submit(Op::UserInput)"| SQ["File SQ"]
    SQ --> LOOP["submission_loop"]
    LOOP --> H["handlers::user_input_or_turn"]
    H --> SPAWN["Session::spawn_task(RegularTask)"]
    SPAWN --> ABORT["abort_all_tasks(Replaced)"]
    SPAWN --> START["start_task → tokio::spawn"]
    START --> TS["emit TurnStarted (lifecycle)"]
    TS --> RUN["RegularTask::run → run_turn"]

    RUN --> PROMPT["build_prompt + built_tools"]
    PROMPT --> CALL["ModelClient::stream"]
    CALL --> STREAM["ResponseStream (SSE/WS)"]
    STREAM --> DELTA["EventMsg::AgentMessageDelta / Reasoning"]
    DELTA --> EQ["File EQ → Client"]

    STREAM --> TOOLS{"appel d'outil ?"}
    TOOLS -->|"oui"| ROUTE["ToolRouter::dispatch_tool_call"]
    ROUTE --> APPROVE{"approbation ?"}
    APPROVE -->|"oui"| GUARD["Guardian ou EventMsg::ExecApprovalRequest"]
    GUARD --> EQ
    APPROVE -->|"approuvé"| EXEC["process_exec_tool_call (sandbox)"]
    EXEC --> RESULT["ResponseInputItem (sortie outil)"]
    RESULT --> RUN

    TOOLS -->|"non"| FINAL["réponse finale"]
    FINAL --> FLUSH["flush_rollout (persistance)"]
    FLUSH --> FIN["on_task_finished"]
    FIN --> METRICS["métriques token/tool/turn + goal runtime"]
    METRICS --> DONE["EventMsg::TurnComplete (TokenCount)"]
    DONE --> EQ
```

## 7. Diagramme — séquence d'un appel d'outil (ex. shell)

```mermaid
sequenceDiagram
    participant Turn as "run_turn"
    participant Router as "ToolRouter"
    participant Registry as "ToolRegistry"
    participant Runtime as "CoreToolRuntime (shell)"
    participant Guardian as "Guardian / Approval"
    participant Exec as "process_exec_tool_call"
    participant Sandbox as "sandboxing / landlock"

    Turn->>Router: build_tool_call(item)
    Router->>Router: tool_supports_parallel(call)
    Turn->>Router: dispatch_tool_call_with_terminal_outcome(call)
    Router->>Registry: dispatch_any(invocation)
    Registry->>Runtime: run(ToolInvocation)
    Runtime->>Guardian: create_exec_approval_requirement_for_command(...)
    alt "approbation requise"
        Guardian-->>Turn: EventMsg::ExecApprovalRequest
        Turn-->>Guardian: Op::ExecApproval(decision)
    end
    alt "approuvé"
        Runtime->>Exec: process_exec_tool_call(ExecParams)
        Exec->>Sandbox: execute_exec_request (FS/réseau enforced)
        Sandbox-->>Exec: ExecToolCallOutput
        Exec-->>Runtime: ExecToolCallOutput
        Runtime-->>Registry: AnyToolResult (ExecCommandToolOutput)
    else "refusé"
        Runtime-->>Registry: AnyToolResult (AbortedToolOutput)
    end
    Registry-->>Router: ResponseInputItem
    Router-->>Turn: sortie d'outil (réinjectée dans la boucle)
```

## 8. Points d'attention

- **Taille et densité.** Les fichiers centraux sont énormes :
  `session/mod.rs` (~3 400 lignes), `client.rs` (~88 k octets),
  `mcp_tool_call.rs` (~73 k), `thread_manager.rs` (~62 k),
  `goals.rs` (~58 k), `exec.rs` (~57 k), `realtime_conversation.rs` (~52 k).
  La navigation par grep est indispensable ; ce document sert de carte.

- **Concurrence & invariant « un tour actif ».** Une `Session` n'a au plus
  **qu'un seul tour actif** (`active_turn: Mutex<Option<ActiveTurn>>`).
  `spawn_task` appelle `abort_all_tasks(Replaced)` avant de démarrer : toute
  nouvelle entrée utilisateur interrompt le tour courant. L'abort laisse 100 ms
  (`GRACEFULL_INTERRUPTION_TIMEOUT_MS`) pour une terminaison gracieuse avant
  `handle.abort()`. Beaucoup d'état est derrière `tokio::sync::Mutex`/`RwLock`
  et `ArcSwap` (hooks/config hot-swap) — attention aux ordres de verrouillage.

- **Couplage `Session` ↔ `SessionServices`.** `SessionServices` est un gros
  conteneur de ~30 champs partagés. C'est le point de centralisation des
  dépendances runtime ; le commentaire `// TODO(pakrym): Remove config from here`
  sur `SessionConfiguration::original_config_do_not_use` signale une dette
  connue (la config complète ne devrait pas être stockée là).

- **Deux versions de la surface multi-agents.** `multi_agents` (V1) et
  `multi_agents_v2` coexistent (`resolve_multi_agent_version`). Les threads
  créés avant l'existence des métadonnées runtime restent en V1. Migration en
  cours, à surveiller.

- **Deux chemins de compaction.** `compact` (local) et `compact_remote` /
  `compact_remote_v2` (distant, derrière la feature `RemoteCompactionV2`
  annoncée dans le header `x-coder-beta-features`). La fenêtre
  d'auto-compaction (`AutoCompactWindowSnapshot`,
  `AutoCompactTokenLimitScope::BodyAfterPrefix`) ajoute une logique de préfill
  de tokens non triviale lors de la reprise/fork.

- **Guardian = sessions éphémères.** Le reviewer automatique
  (`GuardianReviewSessionManager`) ouvre des **sessions Coder secondaires** pour
  évaluer les approbations. Les sources reviewer
  (`is_guardian_reviewer_source`) forcent un `ExecPolicyManager::default()`
  pour éviter qu'une règle exec-policy fournie n'influence ou auto-approuve
  silencieusement le reviewer (commentaire in-code explicite).

- **`unsafe` cantonné au FFI Unix.** Les seuls vrais blocs `unsafe` sont dans
  `shell.rs` (`libc::getuid`, `libc::getpwuid_r`, `CStr::from_ptr` pour résoudre
  le shell de login), `spawn.rs` (`Command::pre_exec` pour détacher du TTY et
  rattacher le process-group afin que les enfants meurent avec le parent), et
  `shell_snapshot.rs`. Le reste du crate est sûr ; `lib.rs` interdit les
  écritures directes sur stdout/stderr.

- **Persistance asynchrone et durabilité.** `flush_rollout` est appelé avant
  d'émettre `TurnComplete` et avant `TurnAborted` (certains clients relisent le
  rollout à la réception de ces events). Les forks restent file-backed
  immédiatement (`ensure_rollout_materialized`). Un échec de flush n'interrompt
  pas le tour mais émet un `WarningEvent`.

- **Hot-reload de config.** `refresh_runtime_config` ne rafraîchit que la couche
  user du `ConfigLayerStack`, préserve les couches session/request, et
  reconstruit les hooks ; une garde `Arc::ptr_eq` évite de publier des hooks
  dérivés d'un snapshot périmé si un refresh concurrent est arrivé entre-temps.

- **Bin `coder-write-config-schema`.** La crate fournit aussi un binaire
  (`src/bin/config_schema.rs`) qui sérialise le schéma JSON de la config — utile
  pour la génération de schéma côté outillage.

- **Tests massifs co-localisés.** De nombreux fichiers `*_tests.rs` accompagnent
  les modules (souvent via `#[path = "..._tests.rs"]`). Ils représentent une part
  importante des LOC mais ne font pas partie de l'API.
