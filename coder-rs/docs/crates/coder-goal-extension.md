# coder-goal-extension

> Extension de la couche 15 qui implémente le système de **goals persistants** pour
> les threads : création, suivi, comptabilité de tokens/temps, pilotage budgétaire
> et interface `GoalService` pour les mutations externes (app-server, UI).

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`test = false`, `doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-goal-extension` fournit le support complet des **goals de thread** dans
l'agent Coder. Un goal est un objectif persistant attaché à un `ThreadId`,
optionnellement assorti d'un budget de tokens. La crate :

- **Enregistre** les contributors `coder-extension-api` nécessaires
  (cycle de vie de thread/tour, tokens, outils, config) via `install_with_backend`.
- **Expose trois outils agent** : `get_goal`, `create_goal`, `update_goal`
  (définis dans `spec.rs`, exécutés par `GoalToolExecutor`).
- **Comptabilise** en continu les tokens consommés et le temps réel écoulé par
  goal, via `GoalAccountingState` (protégé par un `Semaphore` à 1 permit pour
  éviter les doubles-comptages lors d'appels d'outils parallèles).
- **Émet** des `EventMsg::ThreadGoalUpdated` à chaque mise à jour significative
  via `GoalEventEmitter`.
- **Pilote** l'agent en fin de budget ou à la reprise d'un goal actif via des
  items de steering injectés dans le tour courant (`GoalRuntimeHandle`).
- **Expose `GoalService`** : API synchrone/async pour les mutations externes
  (set/get/clear d'un goal depuis l'app-server ou un handler HTTP).

**Ce que la crate ne fait PAS** :
- Elle ne stocke rien directement : toute persistance passe par `coder-state`
  (`StateRuntime::thread_goals()`).
- Elle n'implémente pas de routes HTTP ni de handlers SSR.
- Elle n'est pas encore câblée dans le binaire principal (cf. `lib.rs` :
  « intentionally not wired into the host yet »).

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-core` — `ThreadManager` (continuation idle de thread).
  - `coder-extension-api` — traits `ThreadLifecycleContributor`,
    `TurnLifecycleContributor`, `TokenUsageContributor`,
    `ToolLifecycleContributor`, `ToolContributor`, `ConfigContributor`,
    `ExtensionData`, `ExtensionEventSink`, `ExtensionRegistryBuilder`.
  - `coder-otel` — `MetricsClient` et constantes de métriques goal.
  - `coder-protocol` — `ThreadId`, `ThreadGoal`, `ThreadGoalStatus`,
    `TokenUsage`, `TokenUsageInfo`, `EventMsg`, `CoderErrorInfo`, `ModeKind`,
    `SessionSource`, `SubAgentSource`.
  - `coder-state` — `StateRuntime`, `GoalUpdate`, `GoalAccountingMode`,
    `GoalAccountingOutcome`, `ThreadGoalStatus`.
  - `coder-tools` — `ToolSpec`, `ResponsesApiTool`, `JsonSchema`.
  - `coder-utils-template` — `Template` (rendu des templates de steering).
- **Dépendances externes notables** :
  - `async-trait` — implémentations async des traits d'extension.
  - `serde` + `serde_json` — sérialisation des arguments d'outils et réponses.
  - `tokio` — `Semaphore` (serialisation de la comptabilité), runtime async.
  - `tracing` — logs de warning sur les chemins d'erreur non-fatals.
- **Crates dépendantes** : **aucune** dans le workspace à ce jour (crate non
  câblée — voir §8).

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les 8 modules privés, réexporte l'API publique. |
| `accounting` | privé | `GoalAccountingState` : suivi par tour et par thread des tokens consommés et du temps réel ; serialisation des comptabilisations concurrentes. |
| `api` | privé | `GoalService` : API externe (get/set/clear d'un goal de thread). `GoalSetRequest`, `GoalSetOutcome`, `GoalServiceError`, `GoalObjectiveUpdate`, `GoalTokenBudgetUpdate`. |
| `events` | privé | `GoalEventEmitter` : émet `EventMsg::ThreadGoalUpdated` via `ExtensionEventSink`. |
| `extension` | privé | `GoalExtension<C>` : implémente tous les traits de contributor. `GoalExtensionConfig`. Fonction `install_with_backend`. |
| `metrics` | privé | `GoalMetrics` : encapsule `MetricsClient`, émet compteurs/histogrammes pour les transitions d'état (created, resumed, blocked, budget_limited, usage_limited, complete). |
| `runtime` | privé | `GoalRuntimeHandle` + `GoalRuntimeInner` : état runtime par thread, gestion enabled/outils visibles, continuation idle, injection de steering, comptabilité active/idle. `PreviousGoalSnapshot`. |
| `spec` | privé | Définitions `ToolSpec` des trois outils (`create_get_goal_tool`, `create_create_goal_tool`, `create_update_goal_tool`). Constantes de noms. |
| `steering` | privé | Rendu des trois templates Mermaid Markdown via `coder-utils-template` → `ResponseItem` de type `InternalModelContextFragment`. |
| `tool` | privé | `GoalToolExecutor` : implémente `ToolExecutor<ToolCall>` pour `get`/`create`/`update`. Fonctions utilitaires : `protocol_goal_from_state`, `state_status_from_protocol`, `validate_goal_budget`, `fill_empty_thread_preview_if_possible`. |
| `tests/accounting.rs` | dev | Tests unitaires de `GoalAccountingState` (baselines, plan mode). |
| `tests/goal_extension_backend.rs` | dev | Tests d'intégration end-to-end de l'extension : création, déduplication, comptabilité parallèle, budget, usage-limit, service externe, reprise de thread. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct GoalExtensionConfig` | **pub** | `extension` | `enabled: bool` — état d'activation par thread, stocké dans `ExtensionData`. |
| `struct GoalExtension<C>` | **pub** | `extension` | Implémente 6 traits de contributor. Paramétré par le type de config `C` avec un prédicat `Fn(&C) -> bool`. |
| `struct GoalService` | **pub** | `api` | Registre `Mutex<HashMap<String, Weak<GoalRuntimeHandle>>>` + API async get/set/clear. |
| `enum GoalServiceError` | **pub** | `api` | `InvalidRequest(String)`, `Internal(String)`. Implémente `std::error::Error`. |
| `enum GoalObjectiveUpdate<'a>` | **pub** | `api` | `Keep`, `Set(&'a str)` — MAJ optionnelle de l'objectif. |
| `enum GoalTokenBudgetUpdate` | **pub** | `api` | `Keep`, `Set(Option<i64>)` — MAJ optionnelle du budget. |
| `struct GoalSetRequest<'a>` | **pub** | `api` | `thread_id`, `objective`, `status?`, `token_budget`. |
| `struct GoalSetOutcome` | **pub** | `api` | `goal: ThreadGoal`, `state_goal`, `previous_goal?`. Méthode `apply_runtime_effects`. |
| `struct GoalRuntimeHandle` | **pub** | `runtime` | Handle `Clone` + `Debug` (wrapper `Arc<GoalRuntimeInner>`). API publique : `prepare_external_goal_mutation`, `apply_external_goal_set`, `apply_external_goal_clear`, `usage_limit_active_goal_for_turn`, `restore_after_resume`. |
| `struct PreviousGoalSnapshot` | **pub** | `runtime` | `goal_id`, `status`, `objective` — instantané avant mutation. |
| `struct GoalRuntimeInner` | privé | `runtime` | Champs internes : `thread_id`, `state_dbs`, `event_emitter`, `metrics`, `thread_manager`, `accounting_state`, `enabled: AtomicBool`, `tools_available_for_thread`. |
| `pub(crate) struct GoalRuntimeConfig` | `pub(crate)` | `runtime` | `enabled`, `tools_available_for_thread` — config de construction. |
| `pub(crate) struct AccountedGoalProgress` | `pub(crate)` | `runtime` | `goal: ThreadGoal`, `goal_id: String`. |
| `pub(crate) struct GoalAccountingState` | `pub(crate)` | `accounting` | `inner: Mutex<GoalAccountingInner>`, `progress_accounting_lock: Semaphore(1)`. |
| `struct GoalAccountingInner` | privé | `accounting` | `current_turn_id?`, `turns: HashMap<String, GoalTurnAccounting>`, `wall_clock: GoalWallClockAccounting`, `budget_limit_reported_goal_id?`. |
| `struct GoalTurnAccounting` | privé | `accounting` | `current_token_usage`, `last_accounted_token_usage`, `active_goal_id?`, `account_tokens: bool`. |
| `struct GoalWallClockAccounting` | privé | `accounting` | `last_accounted_at: Instant`, `active_goal_id?`. |
| `pub(crate) struct GoalProgressSnapshot` | `pub(crate)` | `accounting` | `current_token_usage`, `expected_goal_id`, `time_delta_seconds`, `token_delta`. |
| `pub(crate) struct IdleGoalProgressSnapshot` | `pub(crate)` | `accounting` | `expected_goal_id`, `time_delta_seconds`. |
| `pub(crate) enum BudgetLimitedGoalDisposition` | `pub(crate)` | `accounting` | `KeepActive`, `ClearActive` — comportement post-comptabilisation. |
| `pub(crate) struct RecordedTokenDelta` | `pub(crate)` | `accounting` | `turn_delta: i64`, `thread_unflushed_delta: i64`. |
| `pub(crate) struct GoalEventEmitter` | `pub(crate)` | `events` | Wraps `Arc<dyn ExtensionEventSink>`. |
| `pub(crate) struct GoalMetrics` | `pub(crate)` | `metrics` | `metrics_client: Option<MetricsClient>`. |
| `pub(crate) struct GoalToolExecutor` | `pub(crate)` | `tool` | `kind: GoalToolKind`, `thread_id`, `state_db`, `accounting_state`, `event_emitter`, `metrics`. |
| `enum GoalToolKind` | privé | `tool` | `Get`, `Create`, `Update`. |
| `pub struct CreateGoalRequest` | **pub** | `tool` | `objective: String`, `token_budget: Option<i64>`. |
| `struct UpdateGoalArgs` | privé | `tool` | `status: ThreadGoalStatus`. |
| `struct GoalToolResponse` | privé | `tool` | `goal?`, `remaining_tokens?`, `completion_budget_report?`. |
| `enum CompletionBudgetReport` | privé | `tool` | `Include`, `Omit`. |

### 4.2 Fonctions et méthodes

**`GoalService`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `GoalService::new() -> Self` | **pub** | `api` | Constructeur (alias de `Default`). |
| `GoalService::get_thread_goal(&self, state_db, thread_id) -> Result<Option<ThreadGoal>, GoalServiceError>` | **pub** | `api` | Lit le goal depuis `StateRuntime`. |
| `GoalService::set_thread_goal(&self, state_db, request) -> Result<GoalSetOutcome, GoalServiceError>` | **pub** | `api` | Crée ou met à jour un goal ; prépare les effets runtime avant la mutation. |
| `GoalService::clear_thread_goal(&self, state_db, thread_id) -> Result<bool, GoalServiceError>` | **pub** | `api` | Supprime le goal et applique `apply_external_goal_clear` sur le runtime. |
| `GoalSetOutcome::apply_runtime_effects(&self, goal_service)` | **pub** | `api` | Applique les effets d'état côté `GoalRuntimeHandle` après un set réussi. |
| `GoalService::register_runtime / unregister_runtime` | `pub(crate)` | `api` | Gestion du registre de Weak pointeurs vers les runtimes actifs. |
| `GoalService::runtime_for_thread` | privé | `api` | Résout le `Weak` → `Arc` pour un thread, purge si mort. |

**`GoalRuntimeHandle`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `prepare_external_goal_mutation(&self) -> Result<(), String>` | **pub** | `runtime` | Vide le delta de comptabilité en cours avant une mutation externe. |
| `apply_external_goal_set(&self, goal, previous_goal?) -> Result<(), String>` | **pub** | `runtime` | Applique les effets d'un set externe (métriques, accounting, continuation idle, steering). |
| `apply_external_goal_clear(&self) -> Result<(), String>` | **pub** | `runtime` | Efface l'état actif de comptabilité. |
| `usage_limit_active_goal_for_turn(&self, turn_id) -> Result<(), String>` | **pub** | `runtime` | Marque le goal `UsageLimited` lors d'une erreur de quota. |
| `restore_after_resume(&self) -> Result<(), String>` | **pub** | `runtime` | Réhydrate la comptabilité idle après reprise d'un thread. |
| `continue_if_idle(&self) -> Result<(), String>` | `pub(crate)` | `runtime` | Injecte un steering de continuation si le thread est idle et le goal actif. |
| `inject_active_turn_steering(&self, item: ResponseItem)` | `pub(crate)` | `runtime` | Injecte un `ResponseItem` dans le tour actif via `ThreadManager`. |
| `account_active_goal_progress / account_idle_goal_progress` | `pub(crate)` / privé | `runtime` | Lit snapshot → écrit usage dans `StateRuntime` → émet événement. |

**`GoalAccountingState`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `start_turn(turn_id, mode, usage_at_start)` | `pub(crate)` | Initialise un `GoalTurnAccounting` avec baseline. `account_tokens = false` en mode Plan. |
| `record_token_usage(turn_id, total_usage) -> Option<RecordedTokenDelta>` | `pub(crate)` | Met à jour le compteur courant ; renvoie le delta si positif et accountable. |
| `mark_turn_goal_active / mark_current_turn_goal_active / mark_idle_goal_active` | `pub(crate)` | Active le suivi pour un goal sur un tour donné ou en idle. |
| `progress_snapshot(turn_id) -> Option<GoalProgressSnapshot>` | `pub(crate)` | Instantané du delta tokens + temps depuis la dernière comptabilisation. |
| `idle_progress_snapshot() -> Option<IdleGoalProgressSnapshot>` | `pub(crate)` | Instantané du temps réel écoulé en mode idle. |
| `mark_progress_accounted_for_status / mark_idle_progress_accounted_for_status` | `pub(crate)` | Avance les baselines et nettoie le goal actif selon le statut résultant. |
| `progress_accounting_permit() -> SemaphorePermit` | `pub(crate)` | Acquiert le verrou de serialisation des comptabilisations. |
| `mark_budget_limit_reported_if_new(goal_id) -> bool` | `pub(crate)` | Idempotence du steering budget_limit : retourne `true` uniquement à la première notification. |
| `finish_turn(turn_id)` | `pub(crate)` | Supprime les données de turn et efface `current_turn_id`. |

**`GoalToolExecutor`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `GoalToolExecutor::get / create / update(...)` | `pub(crate)` | Constructeurs des trois variantes. |
| `handle_get / handle_create / handle_update` | privé | Handlers async des trois outils. |
| `emit_goal_updated_from_tool_call` | privé | Émet l'événement `ThreadGoalUpdated` avec l'`invocation.call_id`. |
| `account_active_goal_progress` | privé | Variante locale (`FunctionCallError`) de la comptabilité. |

**Fonctions libres**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `install_with_backend(registry, state_dbs, metrics_client, thread_manager, goal_service, goals_enabled)` | **pub** | `extension` | Point d'entrée unique : construit `GoalExtension` et enregistre les 6 contributors. |
| `goal_token_delta_for_usage(usage: &TokenUsage) -> i64` | `pub(crate)` | `accounting` | `input_non_cached + output` (formule de coût effective). |
| `validate_goal_budget(value: Option<i64>) -> Result<(), String>` | `pub(crate)` | `tool` | Vérifie que le budget est `> 0` si fourni. |
| `protocol_goal_from_state(coder_state::ThreadGoal) -> ThreadGoal` | `pub(crate)` | `tool` | Conversion état → protocole (timestamps `i64`). |
| `state_status_from_protocol(ThreadGoalStatus) -> coder_state::ThreadGoalStatus` | `pub(crate)` | `tool` | Conversion protocole → état. |
| `fill_empty_thread_preview_if_possible(state_db, thread_id, goal)` | `pub(crate)` | `tool` | Pré-remplit le preview de thread depuis l'objectif si vide. |
| `budget_limit_steering_item / objective_updated_steering_item / continuation_steering_item(goal)` | `pub(crate)` | `steering` | Construit un `ResponseItem` depuis le template correspondant. |
| `goal_runtime_handle(thread_store) -> Option<Arc<GoalRuntimeHandle>>` | privé | `extension` | Extrait le `GoalRuntimeHandle` du `ExtensionData` de thread. |
| `tool_attempt_counts_for_goal_progress(outcome) -> bool` | privé | `extension` | `true` pour `Completed` et `Failed { handler_executed: true }`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `GET_GOAL_TOOL_NAME` | **pub** `const &str` | `spec` | `"get_goal"` |
| `CREATE_GOAL_TOOL_NAME` | **pub** `const &str` | `spec` | `"create_goal"` |
| `UPDATE_GOAL_TOOL_NAME` | **pub** `const &str` | `spec` | `"update_goal"` |
| `CONTINUATION_PROMPT_TEMPLATE` | privé `static LazyLock<Template>` | `steering` | Template `goals/continuation.md` compilé à la première utilisation. |
| `BUDGET_LIMIT_PROMPT_TEMPLATE` | privé `static LazyLock<Template>` | `steering` | Template `goals/budget_limit.md`. |
| `OBJECTIVE_UPDATED_PROMPT_TEMPLATE` | privé `static LazyLock<Template>` | `steering` | Template `goals/objective_updated.md`. |
| `AD_HOC_NOTES_DIR` | privé `const &[&str]` | `accounting` (local `ad_hoc_note` dans `memories`) | — |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `GoalObjectiveUpdate` | `api::GoalObjectiveUpdate` |
| `GoalService` | `api::GoalService` |
| `GoalServiceError` | `api::GoalServiceError` |
| `GoalSetOutcome` | `api::GoalSetOutcome` |
| `GoalSetRequest` | `api::GoalSetRequest` |
| `GoalTokenBudgetUpdate` | `api::GoalTokenBudgetUpdate` |
| `GoalExtension` | `extension::GoalExtension` |
| `GoalExtensionConfig` | `extension::GoalExtensionConfig` |
| `install_with_backend` | `extension::install_with_backend` |
| `GoalRuntimeHandle` | `runtime::GoalRuntimeHandle` |
| `PreviousGoalSnapshot` | `runtime::PreviousGoalSnapshot` |
| `CREATE_GOAL_TOOL_NAME` | `spec::CREATE_GOAL_TOOL_NAME` |
| `GET_GOAL_TOOL_NAME` | `spec::GET_GOAL_TOOL_NAME` |
| `UPDATE_GOAL_TOOL_NAME` | `spec::UPDATE_GOAL_TOOL_NAME` |
| `CreateGoalRequest` | `tool::CreateGoalRequest` |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_goal_extension"]
        LIB["lib.rs (pub use)"]

        subgraph entry["Point d'entrée"]
            INSTALL["install_with_backend()"]
        end

        subgraph ext["mod extension"]
            GOALEXT["GoalExtension&lt;C&gt;\nThreadLifecycleContributor\nTurnLifecycleContributor\nTokenUsageContributor\nToolLifecycleContributor\nToolContributor\nConfigContributor"]
            EXTCFG["GoalExtensionConfig"]
        end

        subgraph svc["mod api"]
            GOALSVC["GoalService\nget/set/clear_thread_goal"]
            SETREQ["GoalSetRequest\nGoalSetOutcome\nGoalServiceError"]
        end

        subgraph rt["mod runtime"]
            RTHANDLE["GoalRuntimeHandle\nprepare_external_goal_mutation\napply_external_goal_set\ncontinue_if_idle\ninjection steering"]
            PREVSNAP["PreviousGoalSnapshot"]
        end

        subgraph acc["mod accounting"]
            ACCSTATE["GoalAccountingState\nSemaphore(1)\nstart/finish_turn\nrecord_token_usage\nprogress_snapshot"]
            ACCINNER["GoalAccountingInner\nGoalTurnAccounting\nGoalWallClockAccounting"]
        end

        subgraph ev["mod events"]
            EMITTER["GoalEventEmitter\nthread_goal_updated"]
        end

        subgraph met["mod metrics"]
            METRICS["GoalMetrics\nrecord_created/resumed\nrecord_terminal_if_status_changed"]
        end

        subgraph sp["mod spec"]
            SPEC["create_get/create/update_goal_tool()\nGET/CREATE/UPDATE_GOAL_TOOL_NAME"]
        end

        subgraph steer["mod steering"]
            STEER["budget_limit_steering_item\nobjective_updated_steering_item\ncontinuation_steering_item\nLazyLock templates"]
        end

        subgraph tl["mod tool"]
            TOOLEXEC["GoalToolExecutor\nhandle_get/create/update\nprotocol_goal_from_state\nvalidate_goal_budget"]
        end
    end

    INSTALL --> GOALEXT
    GOALEXT --> EXTCFG
    GOALEXT --> RTHANDLE
    GOALEXT --> GOALSVC
    GOALEXT --> EMITTER
    GOALEXT --> METRICS
    GOALEXT --> ACCSTATE
    GOALEXT --> TOOLEXEC
    RTHANDLE --> ACCSTATE
    RTHANDLE --> EMITTER
    RTHANDLE --> METRICS
    RTHANDLE --> STEER
    RTHANDLE --> TOOLEXEC
    GOALSVC --> RTHANDLE
    TOOLEXEC --> SPEC
    TOOLEXEC --> ACCSTATE
    TOOLEXEC --> EMITTER
    TOOLEXEC --> METRICS
    ACCSTATE --> ACCINNER
    LIB --> INSTALL
    LIB --> GOALSVC
    LIB --> RTHANDLE

    crate -.->|"StateRuntime"| STATE["coder-state"]
    crate -.->|"ThreadManager"| CORE["coder-core"]
    crate -.->|"MetricsClient"| OTEL["coder-otel"]
    crate -.->|"ExtensionRegistryBuilder"| EXTAPI["coder-extension-api"]
    crate -.->|"Template"| TMPL["coder-utils-template"]
    crate -.->|"ThreadGoal / ThreadGoalStatus"| PROTO["coder-protocol"]
```

---

## 6. Diagramme de flux (cycle de comptabilité d'un tour avec goal actif)

```mermaid
flowchart TD
    A["TurnStart\nturn_id, token_usage_at_turn_start"] --> B["GoalAccountingState\nstart_turn(turn_id, mode, usage)"]
    B --> C{"mode == Plan ?"}
    C -->|oui| D["account_tokens = false\nclear_current_turn_goal"]
    C -->|non| E["Lit goal actif depuis StateRuntime"]
    E --> F{"goal.status == Active/BudgetLimited ?"}
    F -->|oui| G["mark_turn_goal_active(goal_id)"]
    F -->|non| H["Rien"]

    G --> I["TokenUsage event\nrecord_token_usage(turn_id, total)"]
    I --> J{"delta > 0 ?"}
    J -->|non| K["Ignore"]
    J -->|oui| L["RecordedTokenDelta enregistré"]

    M["ToolFinish\noutcome = Completed/Failed(executed)"] --> N["account_active_goal_progress\n_accounting_permit.acquire()"]
    N --> O["progress_snapshot(turn_id)"]
    O --> P{"snapshot present ?"}
    P -->|non| Q["Ok(None)"]
    P -->|oui| R["StateRuntime\naccount_thread_goal_usage\ntime_delta, token_delta"]
    R --> S{"GoalAccountingOutcome ?"}
    S -->|"Updated(goal)"| T["mark_progress_accounted\nemit ThreadGoalUpdated\ncheck BudgetLimited"]
    T --> U{"status == BudgetLimited\net first report ?"}
    U -->|oui| V["budget_limit_steering_item\ninject_active_turn_steering"]
    U -->|non| W["Retourne AccountedGoalProgress"]
    S -->|"Unchanged"| X["Ok(None)"]

    Y["TurnStop/Abort"] --> Z["account_active_goal_progress\nBudgetLimitedGoalDisposition::ClearActive"]
    Z --> AA["finish_turn(turn_id)"]
```

---

## 7. Diagramme de séquence (création d'un goal via l'outil `create_goal`)

```mermaid
sequenceDiagram
    participant Agent as "Agent (LLM)"
    participant Executor as "GoalToolExecutor"
    participant Accounting as "GoalAccountingState"
    participant State as "coder-state StateRuntime"
    participant Emitter as "GoalEventEmitter"
    participant Metrics as "GoalMetrics"

    Agent->>Executor: handle(ToolCall create_goal)
    Executor->>Executor: parse_arguments + validate_goal_budget
    Executor->>State: insert_thread_goal(thread_id, objective, Active, token_budget?)
    alt goal existait déjà
        State-->>Executor: Ok(None)
        Executor-->>Agent: FunctionCallError::RespondToModel
    else
        State-->>Executor: Ok(Some(state_goal))
        Executor->>State: set_thread_preview_if_empty(thread_id, objective)
        Executor->>Accounting: mark_current_turn_goal_active(goal_id) -> turn_id
        Executor->>Metrics: record_created()
        Executor->>Executor: protocol_goal_from_state(state_goal)
        Executor->>Emitter: thread_goal_updated(call_id, turn_id, goal)
        Emitter->>Emitter: sink.emit(Event ThreadGoalUpdated)
        Executor-->>Agent: Ok(JsonToolOutput { goal, remaining_tokens, completionBudgetReport: null })
    end
```

---

## 8. Points d'attention

- **Non câblée dans le binaire** : `lib.rs` indique explicitement
  « intentionally not wired into the host yet ». La crate compile et est
  entièrement testée, mais `install_with_backend` n'est pas encore appelé dans
  `src/main.rs` du binaire principal. C'est une **extension en phase de
  développement** — ne pas confondre avec les extensions actives.

- **Serialisation de la comptabilité** : le `Semaphore(1)` dans
  `GoalAccountingState` est essentiel pour les outils parallèles. Un double
  appel concurrent à `account_active_goal_progress` sans ce permit chargerait
  deux fois le même delta. Le permit doit être tenu pendant toute la séquence
  snapshot → écriture → `mark_progress_accounted`.

- **Formule de coût** : `goal_token_delta_for_usage = input_tokens -
  cached_input_tokens + output_tokens`. Les `reasoning_output_tokens` et
  `total_tokens` de `TokenUsage` ne sont **pas** inclus dans la formule de
  débit (conception intentionnelle).

- **Budget vs usage-limit** : deux mécanismes distincts d'arrêt :
  - *BudgetLimited* : le budget de tokens défini à la création est épuisé →
    steering injecté, goal reste `BudgetLimited`, peut poursuivre l'accounting.
  - *UsageLimited* : quota global de l'API dépassé → `usage_limit_active_thread_goal`
    dans `coder-state` → statut `UsageLimited`, accounting gelé.

- **Plan mode** : `GoalTurnAccounting` est créé avec `account_tokens = false`
  lors d'un tour en mode `ModeKind::Plan`. Les tokens Plan ne comptent pas dans
  le budget du goal et `clear_current_turn_goal` est appelé immédiatement.

- **Outils cachés** : les outils `get_goal`/`create_goal`/`update_goal` ne sont
  visibles (`tools_visible()`) que si (a) le goal est enabled ET (b)
  `persistent_thread_state_available && session_source != Review`. Les threads
  éphémères et les sous-agents de review n'ont pas accès aux outils.

- **`GoalService` utilise des `Weak`** : `Weak<GoalRuntimeHandle>` dans le
  registre évite les fuites mémoire si un thread est détruit sans passer par
  `on_thread_stop`. `runtime_for_thread` purge automatiquement les entrées
  mortes.

- **Templates `LazyLock`** : les trois templates sont compilés une fois en
  `static LazyLock` — un échec de parsing panique immédiatement (invariant de
  build, pas d'erreur runtime). Le rendu panique également si les variables
  sont manquantes (toutes les variables sont toujours fournies → pas de chemin
  d'erreur en pratique).

- **Baseline reset sur `create_goal`** : `mark_current_turn_goal_active` appelle
  `reset_baseline_to_current()` pour que les tokens antérieurs au `create_goal`
  dans le tour courant ne soient pas imputés au goal. Testé dans
  `create_goal_resets_baseline_before_turn_stop_accounting`.

- **Dette / TODO** : la crate n'est pas encore intégrée au binaire. Les tests
  d'intégration couvrent bien les cas nominaux mais utilisent un
  `Weak::new()` fictif comme `thread_manager` (continuation idle non testée
  de bout en bout).
