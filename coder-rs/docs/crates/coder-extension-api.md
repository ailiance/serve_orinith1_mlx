# coder-extension-api

> Contrat public du système d'extensions de coder-rs : traits de contribution
> typés, registre immuable, stockage par portée, et helpers de capacités
> (événements, injection de réponses, spawn de sous-agents).

| | |
|---|---|
| **Couche** | 9 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false`) |

---

## 1. Rôle et responsabilité

`coder-extension-api` est la **surface d'extension** que le host (`coder-core`,
`coder-app-server`, etc.) expose aux extensions tierces (skills, memories,
web-search, image-generation…). Elle définit :

- Les **traits de contribution** que les extensions implémentent pour participer
  au cycle de vie d'un thread, d'un tour, d'un outil, de la génération de
  prompt, etc.
- Le **registre** (`ExtensionRegistry` / `ExtensionRegistryBuilder`) dans lequel
  le host enregistre tous les contributeurs au démarrage, puis consulte pendant
  l'exécution.
- Le **stockage par portée** (`ExtensionData`) : une map typée `TypeId →
  Arc<dyn Any>` permettant à chaque extension de stocker ses données privées dans
  la portée session, thread ou tour, sans visibilité croisée.
- Des **types de capacités** injectables par le host : `ExtensionEventSink`,
  `ResponseItemInjector`, `AgentSpawner`.

**Ce que la crate ne fait PAS** : elle ne contient aucune logique métier, ne
fait aucune I/O, ne connaît ni les extensions concrètes ni l'implémentation du
host. Elle est une frontière de type pure.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-context-fragments` — fournit `ContextualUserFragment` réexporté.
  - `coder-protocol` — `ResponseItem`, `Event`, `ReviewDecision`, `ThreadId`,
    `TokenUsageInfo`, `SessionSource`, `CollaborationMode`, etc.
  - `coder-tools` — traits d'outil (`ToolExecutor`, `ToolCall`, `ToolSpec`,
    `TurnItemEmitter`, etc.) et helpers réexportés massivement.
- **Dépendances externes notables** :
  - `async-trait` — macros `#[async_trait]` pour les traits async.
- **Crates dépendantes** : `coder-app-server`, `coder-core`, `coder-core-api`,
  `coder-goal-extension`, `coder-guardian`, `coder-image-generation-extension`,
  `coder-mcp-server`, `coder-memories-extension`, `coder-skills-extension`,
  `coder-web-search-extension`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade plate : déclare les 4 modules privés, réexporte toute l'API publique + symboles réexportés depuis `coder-tools` et `coder-context-fragments`. |
| `capabilities` | privé | Sous-modules `agent`, `events`, `response_items` : traits et types de capacités injectables par le host. |
| `capabilities::agent` | privé | `AgentSpawner<R>` + alias `AgentSpawnFuture`. Impl blanket sur closures. |
| `capabilities::events` | privé | `ExtensionEventSink` + `NoopExtensionEventSink`. |
| `capabilities::response_items` | privé | `ResponseItemInjector` + `NoopResponseItemInjector` + alias `ResponseItemInjectionFuture`. |
| `contributors` | privé | Façade des 5 sous-modules de contribution + déclaration de tous les traits. |
| `contributors::prompt` | privé | `PromptSlot` (enum), `PromptFragment` (struct). |
| `contributors::thread_lifecycle` | privé | Structs d'entrée `ThreadStartInput`, `ThreadResumeInput`, `ThreadIdleInput`, `ThreadStopInput`. |
| `contributors::tool_lifecycle` | privé | `ToolCallSource`, `ToolCallOutcome`, `ToolStartInput`, `ToolFinishInput`, alias `ToolLifecycleFuture`. |
| `contributors::turn_input` | privé | `TurnInputEnvironment`, `TurnInputContext`. |
| `contributors::turn_lifecycle` | privé | `TurnStartInput`, `TurnStopInput`, `TurnAbortInput`, `TurnErrorInput`. |
| `registry` | privé | `ExtensionRegistryBuilder<C>`, `ExtensionRegistry<C>`, `empty_extension_registry`. |
| `state` | privé | `ExtensionData` : map typée par portée. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum PromptSlot` | **pub** | `contributors::prompt` | Slot cible d'un fragment de prompt : `DeveloperPolicy`, `DeveloperCapabilities`, `ContextualUser`, `SeparateDeveloper`. |
| `struct PromptFragment` | **pub** | `contributors::prompt` | Texte à insérer dans un slot de prompt. Champs privés : `slot: PromptSlot`, `text: String`. |
| `impl PromptFragment` | **pub** | `contributors::prompt` | Constructeurs `new`, `developer_policy`, `developer_capability`, `separate_developer` ; accesseurs `slot()`, `text()`. |
| `struct ThreadStartInput<'a, C>` | **pub** | `contributors::thread_lifecycle` | Entrée du callback `on_thread_start`. Champs `config`, `session_source`, `persistent_thread_state_available`, `session_store`, `thread_store`. |
| `struct ThreadResumeInput<'a>` | **pub** | `contributors::thread_lifecycle` | Entrée du callback `on_thread_resume`. Champs `session_store`, `thread_store`. |
| `struct ThreadIdleInput<'a>` | **pub** | `contributors::thread_lifecycle` | Entrée du callback `on_thread_idle`. Champs `session_store`, `thread_store`. |
| `struct ThreadStopInput<'a>` | **pub** | `contributors::thread_lifecycle` | Entrée du callback `on_thread_stop`. Champs `session_store`, `thread_store`. |
| `enum ToolCallSource` | **pub** | `contributors::tool_lifecycle` | Source d'un appel d'outil : `Direct` ou `CodeMode { cell_id, runtime_tool_call_id }`. |
| `enum ToolCallOutcome` | **pub** | `contributors::tool_lifecycle` | Résultat d'un appel d'outil : `Completed { success }`, `Blocked`, `Failed { handler_executed }`, `Aborted`. |
| `struct ToolStartInput<'a>` | **pub** | `contributors::tool_lifecycle` | Entrée de `on_tool_start`. Champs : stores session/thread/turn, `turn_id`, `call_id`, `tool_name`, `source`. |
| `struct ToolFinishInput<'a>` | **pub** | `contributors::tool_lifecycle` | Entrée de `on_tool_finish`. Même champs que `ToolStartInput` + `outcome: ToolCallOutcome`. |
| `struct TurnInputEnvironment` | **pub** | `contributors::turn_input` | Résumé d'environnement : `environment_id`, `cwd: PathBuf`, `is_primary`. |
| `struct TurnInputContext` | **pub** | `contributors::turn_input` | Contexte d'un tour : `turn_id`, `user_input`, `environments`. |
| `struct TurnStartInput<'a>` | **pub** | `contributors::turn_lifecycle` | Entrée de `on_turn_start`. Champs : `turn_id`, `collaboration_mode`, `token_usage_at_turn_start`, stores. |
| `struct TurnStopInput<'a>` | **pub** | `contributors::turn_lifecycle` | Entrée de `on_turn_stop`. Champs : stores session/thread/turn. |
| `struct TurnAbortInput<'a>` | **pub** | `contributors::turn_lifecycle` | Entrée de `on_turn_abort`. Champs : `reason: TurnAbortReason`, stores. |
| `struct TurnErrorInput<'a>` | **pub** | `contributors::turn_lifecycle` | Entrée de `on_turn_error`. Champs : `turn_id`, `error: CoderErrorInfo`, stores. |
| `trait ContextContributor` | **pub** | `contributors` | Ajoute des `PromptFragment` lors de l'assemblage du prompt. Méthode `contribute`. |
| `trait ThreadLifecycleContributor<C: Sync>` | **pub** | `contributors` | Callbacks `on_thread_start`, `on_thread_resume`, `on_thread_idle`, `on_thread_stop`. |
| `trait TurnLifecycleContributor` | **pub** | `contributors` | Callbacks `on_turn_start`, `on_turn_stop`, `on_turn_abort`, `on_turn_error`. |
| `trait TurnInputContributor` | **pub** | `contributors` | Ajoute des fragments contextuels à l'entrée d'un tour (marqué `WARNING: DO NOT USE YET`). |
| `trait ConfigContributor<C>` | **pub** | `contributors` | Callback `on_config_changed` pour observer les changements de configuration. |
| `trait TokenUsageContributor` | **pub** | `contributors` | Callback `on_token_usage` pour observer les checkpoints de tokens. |
| `trait ToolContributor` | **pub** | `contributors` | Expose des outils natifs via `tools(session_store, thread_store) -> Vec<Arc<dyn ToolExecutor>>`. |
| `trait ToolLifecycleContributor` | **pub** | `contributors` | Callbacks `on_tool_start`, `on_tool_finish` (non-async, retournent `ToolLifecycleFuture`). |
| `trait ApprovalReviewContributor` | **pub** | `contributors` | Peut traiter un prompt de revue d'approbation et retourner une `ReviewDecision`. |
| `trait TurnItemContributor` | **pub** | `contributors` | Post-traitement ordonné d'un `TurnItem` parsé avant émission. |
| `struct ExtensionRegistryBuilder<C: Sync>` | **pub** | `registry` | Registre mutable pendant l'installation des extensions. Champs privés : `event_sink` + 10 vecteurs de contributeurs. |
| `impl Default for ExtensionRegistryBuilder<C>` | **pub** | `registry` | Initialise avec `NoopExtensionEventSink` et vecteurs vides. |
| `impl<C: Sync> ExtensionRegistryBuilder<C>` | **pub** | `registry` | Méthodes `new`, `with_event_sink`, `event_sink`, 10 méthodes `*_contributor`, `build`. |
| `struct ExtensionRegistry<C: Sync>` | **pub** | `registry` | Registre immuable. Champs privés identiques au builder. |
| `impl<C: Sync> ExtensionRegistry<C>` | **pub** | `registry` | Accesseurs pour tous les contributeurs + `approval_review` (async, premier contributeur qui accepte). |
| `struct ExtensionData` | **pub** | `state` | Map typée `TypeId → Arc<dyn Any + Send + Sync>` protégée par `Mutex`. Champs privés : `level_id: String`, `entries`. |
| `impl ExtensionData` | **pub** | `state` | Méthodes `new`, `level_id`, `get<T>`, `get_or_init<T>`, `insert<T>`, `remove<T>`. |
| `trait AgentSpawner<R>` | **pub** | `capabilities::agent` | Interface pour spawner des sous-agents. Types associés `Spawned`, `Error`. Méthode `spawn_subagent`. |
| `impl<R,S,E,F> AgentSpawner<R> for F` | **pub** | `capabilities::agent` | Impl blanket sur closures `Fn(ThreadId, R) -> AgentSpawnFuture`. |
| `trait ExtensionEventSink` | **pub** | `capabilities::events` | Sink feu-et-oubli pour émettre un `Event` vers le host. |
| `struct NoopExtensionEventSink` | **pub** | `capabilities::events` | Implémentation no-op de `ExtensionEventSink`. |
| `impl ExtensionEventSink for NoopExtensionEventSink` | **pub** | `capabilities::events` | `emit` ignore l'événement. |
| `trait ResponseItemInjector` | **pub** | `capabilities::response_items` | Injecte des `ResponseInputItem` dans le tour actif. |
| `struct NoopResponseItemInjector` | **pub** | `capabilities::response_items` | Impl no-op : retourne toujours `Err(items)`. |
| `impl ResponseItemInjector for NoopResponseItemInjector` | **pub** | `capabilities::response_items` | `inject_response_items` retourne toujours les items en erreur. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `empty_extension_registry<C: Sync>() -> Arc<ExtensionRegistry<C>>` | **pub** | `registry` | Crée un registre partagé vide, pour les hosts sans contribution. |
| `ExtensionRegistry::approval_review(&self, session_store, thread_store, prompt) -> Option<ReviewDecision>` | **pub** (async) | `registry` | Parcourt les `ApprovalReviewContributor` et retourne la première décision. |
| `ExtensionData::entries(&self) -> MutexGuard<HashMap<TypeId, ErasedData>>` | privé | `state` | Verrouille le mutex (récupère après empoisonnement). |
| `downcast_data<T>(value: ErasedData) -> Arc<T>` | privé | `state` | Downcast sûr par invariant (unreachable si incohérent). |
| `PromptFragment::new(slot, text) -> Self` | **pub** | `contributors::prompt` | Constructeur générique. |
| `PromptFragment::developer_policy(text) -> Self` | **pub** | `contributors::prompt` | Raccourci `PromptSlot::DeveloperPolicy`. |
| `PromptFragment::developer_capability(text) -> Self` | **pub** | `contributors::prompt` | Raccourci `PromptSlot::DeveloperCapabilities`. |
| `PromptFragment::separate_developer(text) -> Self` | **pub** | `contributors::prompt` | Raccourci `PromptSlot::SeparateDeveloper`. |
| `PromptFragment::slot(&self) -> PromptSlot` | **pub** | `contributors::prompt` | Accesseur au slot. |
| `PromptFragment::text(&self) -> &str` | **pub** | `contributors::prompt` | Accesseur au texte. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| (aucune) | — | — | La crate ne déclare pas de `const` ou `static` propres. |

### 4.4 API publique exportée (`pub use`)

Tous les réexports sont plats à la racine (`lib.rs`). Ils proviennent de :

| Source | Symboles réexportés |
|--------|-------------------|
| `capabilities` | `AgentSpawnFuture`, `AgentSpawner`, `ExtensionEventSink`, `NoopExtensionEventSink`, `NoopResponseItemInjector`, `ResponseItemInjectionFuture`, `ResponseItemInjector` |
| `contributors` | `ApprovalReviewContributor`, `ConfigContributor`, `ContextContributor`, `PromptFragment`, `PromptSlot`, `ThreadIdleInput`, `ThreadLifecycleContributor`, `ThreadResumeInput`, `ThreadStartInput`, `ThreadStopInput`, `TokenUsageContributor`, `ToolCallOutcome`, `ToolCallSource`, `ToolContributor`, `ToolFinishInput`, `ToolLifecycleContributor`, `ToolLifecycleFuture`, `ToolStartInput`, `TurnAbortInput`, `TurnErrorInput`, `TurnInputContext`, `TurnInputContributor`, `TurnInputEnvironment`, `TurnItemContributor`, `TurnLifecycleContributor`, `TurnStartInput`, `TurnStopInput` |
| `registry` | `ExtensionRegistry`, `ExtensionRegistryBuilder`, `empty_extension_registry` |
| `state` | `ExtensionData` |
| `coder-context-fragments` | `ContextualUserFragment` |
| `coder-protocol` | `ResponseItem` |
| `coder-tools` | `ConversationHistory`, `ExtensionTurnItem`, `FunctionCallError`, `JsonToolOutput`, `NoopTurnItemEmitter`, `ResponsesApiTool`, `ToolCall`, `ToolExecutor`, `ToolName`, `ToolOutput`, `ToolPayload`, `ToolSpec`, `TurnItemEmissionFuture`, `TurnItemEmitter`, `parse_tool_input_schema`, `parse_tool_input_schema_without_compaction` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_extension_api"]
        LIB["lib.rs — façade pub use"]
        subgraph cap["mod capabilities"]
            AGENT["agent\nAgentSpawner\nAgentSpawnFuture"]
            EVENTS["events\nExtensionEventSink\nNoopExtensionEventSink"]
            RESP["response_items\nResponseItemInjector\nNoopResponseItemInjector"]
        end
        subgraph contrib["mod contributors"]
            PROMPT["prompt\nPromptSlot / PromptFragment"]
            THREAD["thread_lifecycle\nThreadStart/Resume/Idle/StopInput"]
            TOOL_LC["tool_lifecycle\nToolCallSource/Outcome\nToolStart/FinishInput"]
            TURN_IN["turn_input\nTurnInputContext\nTurnInputEnvironment"]
            TURN_LC["turn_lifecycle\nTurnStart/Stop/Abort/ErrorInput"]
            TRAITS["Traits\nContextContributor\nThreadLifecycleContributor\nTurnLifecycleContributor\nToolContributor\nToolLifecycleContributor\nApprovalReviewContributor\nTurnItemContributor\n..."]
        end
        REG["registry\nExtensionRegistryBuilder\nExtensionRegistry\nempty_extension_registry"]
        STATE["state\nExtensionData"]
    end

    LIB --> cap
    LIB --> contrib
    LIB --> REG
    LIB --> STATE

    REG -->|"stocke Arc des traits"| TRAITS
    TRAITS -->|"reçoit"| STATE
    cap -.->|"injecté par le host"| TRAITS

    DEPTOOLS["coder-tools"]
    DEPPROT["coder-protocol"]
    DEPCF["coder-context-fragments"]
    LIB -.->|"pub use"| DEPTOOLS
    LIB -.->|"pub use"| DEPPROT
    LIB -.->|"pub use"| DEPCF
```

## 6. Diagramme de flux (enregistrement et appel d'un contributeur de prompt)

```mermaid
flowchart LR
    H["Host / Extension"] -->|"1. new()"| BUILDER["ExtensionRegistryBuilder"]
    H -->|"2. prompt_contributor(Arc::new(MyExt))"| BUILDER
    H -->|"3. build()"| REGISTRY["ExtensionRegistry (immuable)"]

    RUNTIME["Runtime host (tour actif)"] -->|"4. context_contributors()"| REGISTRY
    REGISTRY -->|"5. slice des contributeurs"| ITER["for contributor in …"]
    ITER -->|"6. contribute(session_store, thread_store).await"| MYEXT["MyExt::contribute"]
    MYEXT -->|"7. get_or_init/get"| EDATA["ExtensionData (portée)"]
    MYEXT -->|"8. Vec<PromptFragment>"| ITER
    ITER -->|"9. fragments assemblés"| PROMPT["Prompt du modèle"]
```

## 7. Diagramme de séquence (cycle de vie d'un tour avec deux contributeurs)

```mermaid
sequenceDiagram
    participant Host as "Host (coder-core)"
    participant Reg as "ExtensionRegistry"
    participant C1 as "Contributeur 1"
    participant C2 as "Contributeur 2"
    participant DS as "ExtensionData (portée tour)"

    Host->>Reg: turn_lifecycle_contributors()
    Reg-->>Host: slice [C1, C2]

    Host->>C1: on_turn_start(TurnStartInput)
    C1->>DS: get_or_init (état privé)
    C1-->>Host: ()

    Host->>C2: on_turn_start(TurnStartInput)
    C2->>DS: insert(...)
    C2-->>Host: ()

    Note over Host: exécution du tour (appels d'outils, etc.)

    Host->>C1: on_turn_stop(TurnStopInput)
    C1->>DS: remove(...)
    C1-->>Host: ()

    Host->>C2: on_turn_stop(TurnStopInput)
    C2-->>Host: ()

    Host->>Host: drop(turn_store)
```

## 8. Points d'attention

- **`TurnInputContributor` marqué instable** : le commentaire `WARNING: DO NOT USE YET` indique que ce trait n'est pas encore stabilisé ; les extensions ne devraient pas l'implémenter en production.
- **Portées des stores** : trois portées distinctes — session, thread, tour — sont gérées comme des `ExtensionData` séparées passées en paramètre. Il n'y a pas de hiérarchie automatique ; c'est le host qui crée et détruit chaque `ExtensionData` au bon moment.
- **`ExtensionData` et empoisonnement de mutex** : `entries()` utilise `unwrap_or_else(PoisonError::into_inner)` pour récupérer silencieusement un mutex empoisonné — comportement intentionnel pour la robustesse en cas de panic dans un thread.
- **`PromptSlot::ContextualUser`** est défini mais n'a pas de constructeur raccourci dans `PromptFragment` (contrairement aux trois autres slots) ; tout montage via `PromptFragment::new(PromptSlot::ContextualUser, …)`.
- **`test = false` dans `Cargo.toml`** : aucune suite de tests unitaires dans la crate elle-même. La validation passe par les exemples (`examples/enabled_extensions`) et par les crates dépendantes.
- **Impl blanket `AgentSpawner` sur closures** : seules les closures `'static` sont acceptées (`AgentSpawnFuture<'static, …>`), ce qui peut surprendre si le host doit capturer des références à durée de vie bornée.
- **Dette notée** : le fichier `contributors/prompt.rs` commence par `// All this file should be replaced by the existing fragment implementation ofc`, signalant que l'implémentation de `PromptFragment` / `PromptSlot` est provisoire et sera remplacée par le mécanisme de fragments existant dans `coder-context-fragments`.
