# coder-rollout-trace

> Schéma de bundle de trace, writer d'instrumentation hot-path et réducteur
> déterministe pour les rollouts Coder : enregistre les événements bruts et les
> payloads dans un bundle local, puis rejoue ce bundle en un graphe sémantique
> réduit (`RolloutTrace`).

| | |
|---|---|
| **Couche** | 5 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-rollout-trace` est la crate propriétaire du **schéma de trace de rollout**
et des deux faces de son cycle de vie :

- **Face hot-path (writer)** : les composants de `coder-core` (session, inférence,
  outils, code-mode, agents) obtiennent des *handles* no-op capables
  (`ThreadTraceContext`, `InferenceTraceContext`, `ToolDispatchTraceContext`, etc.)
  qui, quand la trace est activée, écrivent des événements bruts ordonnés et des
  fichiers de payload JSON dans un répertoire de bundle local.

- **Face offline (réducteur)** : `replay_bundle` relit le bundle ligne par ligne,
  applique une série de reducers spécialisés (thread, inférence, conversation,
  outils, code-mode, terminaux, compaction, arêtes multi-agents) et produit un
  `RolloutTrace` — graphe sémantique stable qui sépare ce que le modèle a vu
  (conversation) des objets runtime qui l'expliquent (inférences, outils, cellules
  de code, terminaux, compaction, arêtes d'interaction).

**Philosophie clé** : *observer d'abord, interpréter après*. Le hot-path n'essaie
pas de construire le graphe final pendant la session ; le réducteur offline décide
seul de la sémantique.

**Ce que la crate ne fait PAS** :

- Elle n'effectue aucune I/O réseau ; le writer ne connaît que le système de
  fichiers local.
- Elle n'implémente pas la logique de session, d'inférence, de sandbox ni d'outils.
- Elle n'uploade rien et n'est pas de la télémétrie.
- Elle n'est active que si la variable d'environnement
  `AILIANCE_CODER_ROLLOUT_TRACE_ROOT` est positionnée.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-code-mode` — types `RuntimeResponse` consommés dans `code_cell.rs`
    pour mapper la réponse runtime en statut `CodeCellRuntimeStatus`.
  - `coder-protocol` — types de protocole (`EventMsg`, `Op`, `ResponseItem`,
    `TokenUsage`, `AgentStatus`, `SessionSource`, events Collab, etc.) utilisés
    par le writer pour capturer les observations de protocole et par le réducteur
    pour désérialiser les payloads runtime.

- **Dépendances externes notables** :
  - `anyhow` — propagation d'erreurs dans le réducteur et le writer.
  - `http` — `HeaderMap` / `HeaderValue` pour injecter `x-coder-inference-call-id`.
  - `serde` + `serde_json` — sérialisation de tous les événements, payloads et
    du graphe réduit.
  - `tracing` — logs `warn!` / `debug!` best-effort dans les contextes activés.
  - `uuid` (feature `v4`) — génération d'IDs pour inférences et appels MCP.

- **Crates dépendantes** (qui utilisent `coder-rollout-trace`) :
  - `coder-cli` — commande `debug trace-reduce`.
  - `coder-core` — intègre les contextes de trace dans la session, l'inférence et
    le dispatch d'outils.
  - `coder-memories-write` — peut utiliser le contexte de compaction.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade `pub use` : exporte l'API publique à plat. |
| `bundle` | privé | Constantes de layout du bundle (`manifest.json`, `trace.jsonl`, `payloads/`, `state.json`, versions de schéma). `TraceBundleManifest` (privé). |
| `raw_event` | privé | `RawTraceEvent`, `RawTraceEventPayload` (25 variantes), `RawTraceEventContext`, `RawToolCallRequester`, type alias `RawEventSeq`. |
| `payload` | privé | `RawPayloadRef`, `RawPayloadId`, `RawPayloadKind` (12 variantes). |
| `model` | privé | Modèle réduit : réexporte `conversation`, `runtime`, `session`. Contient `RolloutTrace` et tous les type aliases d'ID. |
| `model::session` | privé | `AgentThread`, `AgentOrigin`, `ExecutionWindow`, `ExecutionStatus`, `RolloutStatus`, `CoderTurn`. |
| `model::conversation` | privé | `ConversationItem`, `ConversationRole`, `ConversationChannel`, `ConversationItemKind`, `ConversationBody`, `ConversationPart`, `ProducerRef`, `InferenceCall`, `TokenUsage`. |
| `model::runtime` | privé | `CodeCell`, `CodeCellRuntimeStatus`, `Compaction`, `CompactionRequest`, `ToolCall`, `ToolCallRequester`, `ToolCallKind`, `ToolCallSummary`, `TerminalSession`, `TerminalOperation`, `TerminalOperationKind`, `TerminalRequest`, `TerminalResult`, `TerminalModelObservation`, `TerminalObservationSource`, `InteractionEdge`, `InteractionEdgeKind`, `TraceAnchor`. |
| `writer` | privé | `TraceWriter` : writer append-only thread-safe (mutex). |
| `thread` | privé | `ThreadTraceContext` et état interne. Constante `AILIANCE_CODER_ROLLOUT_TRACE_ROOT_ENV`. Payloads `ThreadStartedTraceMetadata`, `AgentResultTracePayload`. |
| `inference` | privé | `InferenceTraceContext`, `InferenceTraceAttempt`. Logique de sérialisation des réponses. |
| `compaction` | privé | `CompactionTraceContext`, `CompactionTraceAttempt`, `CompactionCheckpointTracePayload`. |
| `code_cell` | privé | `CodeCellTraceContext`. |
| `tool_dispatch` | privé | `ToolDispatchTraceContext`, `ToolDispatchInvocation`, `ToolDispatchRequester`, `ToolDispatchPayload`, `ToolDispatchResult`. |
| `mcp` | privé | `McpCallTraceContext`. Constante `MCP_CALL_ID_META_KEY`. |
| `protocol_event` | privé | Mappage `EventMsg` → payloads de trace bruts : `coder_turn_trace_event`, `tool_runtime_trace_event`, `wrapped_protocol_event_type`, `ToolRuntimeTraceEvent`, `ToolRuntimePayload`. |
| `reducer` | privé | `TraceReducer` (privé) + `replay_bundle` (pub). Sous-modules : `thread`, `inference`, `conversation`, `conversation::normalize`, `compaction`, `code_cell`, `tool`, `tool::agents`, `tool::terminal`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits)

**Modèle réduit — types alias d'ID**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `type AgentThreadId = String` | pub | `model` | ID de thread/session Coder. |
| `type AgentPath = String` | pub | `model` | Chemin de routage multi-agent (`/root`, `/root/search_docs`). |
| `type CoderTurnId = String` | pub | `model` | ID d'activation runtime (pas un tour de conversation). |
| `type ConversationItemId = String` | pub | `model` | ID assigné par le réducteur à un item de transcription. |
| `type InferenceCallId = String` | pub | `model` | ID local d'une requête upstream. |
| `type McpCallId = String` | pub | `model` | ID global d'une exécution MCP. |
| `type ToolCallId = String` | pub | `model` | ID d'un objet tool-call runtime. |
| `type ModelVisibleCallId = String` | pub | `model` | `call_id` Responses API visible dans les payloads. |
| `type CodeModeRuntimeToolId = String` | pub | `model` | ID d'invocation JS interne au runtime code-mode. |
| `type CodeCellId = String` | pub | `model` | ID d'une cellule `exec` JS (dérivé du `model_visible_call_id`). |
| `type TerminalId = String` | pub | `model` | ID de processus/session terminal retourné par le runtime. |
| `type TerminalOperationId = String` | pub | `model` | ID d'une opération commande/write/poll. |
| `type CompactionId = String` | pub | `model` | ID d'un checkpoint de compaction installé. |
| `type CompactionRequestId = String` | pub | `model` | ID d'une requête upstream de compaction. |
| `type EdgeId = String` | pub | `model` | ID d'une arête d'information-flow. |
| `type CorrelationId = String` | pub | `model` | ID de corrélation requête/log. |

**Modèle réduit — graphe `RolloutTrace`**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct RolloutTrace` | pub | `model` | Graphe réduit canonique d'un rollout : `schema_version`, `trace_id`, `rollout_id`, timestamps, `status`, `root_thread_id`, plus 14 `BTreeMap` indexés par les types alias ci-dessus. |
| `enum RolloutStatus` | pub | `model::session` | `Running`, `Completed`, `Failed`, `Aborted`. |
| `struct AgentThread` | pub | `model::session` | Thread/session : `thread_id`, `agent_path`, `nickname?`, `origin`, `execution`, `default_model?`, `conversation_item_ids`. |
| `enum AgentOrigin` | pub | `model::session` | `Root` ou `Spawned { parent_thread_id, spawn_edge_id, task_name, agent_role }`. |
| `struct ExecutionWindow` | pub | `model::session` | Fenêtre temporelle : timestamps (ms), numéros de séquence `RawEventSeq`, `status`. |
| `enum ExecutionStatus` | pub | `model::session` | `Running`, `Completed`, `Failed`, `Cancelled`, `Aborted`. |
| `struct CoderTurn` | pub | `model::session` | Activation runtime : `coder_turn_id`, `thread_id`, `execution`, `input_item_ids`. |
| `struct ConversationItem` | pub | `model::conversation` | Item logique de transcription : `item_id`, `thread_id`, `coder_turn_id?`, `first_seen_at_unix_ms`, `role`, `channel?`, `kind`, `body`, `call_id?`, `produced_by`. |
| `enum ConversationRole` | pub | `model::conversation` | `System`, `Developer`, `User`, `Assistant`, `Tool`. |
| `enum ConversationChannel` | pub | `model::conversation` | `Analysis`, `Commentary`, `Final`, `Summary`. |
| `enum ConversationItemKind` | pub | `model::conversation` | `Message`, `Reasoning`, `FunctionCall`, `FunctionCallOutput`, `CustomToolCall`, `CustomToolCallOutput`, `CompactionMarker`. |
| `struct ConversationBody` | pub | `model::conversation` | `parts: Vec<ConversationPart>`. |
| `enum ConversationPart` | pub | `model::conversation` | `Text { text }`, `Summary { text }`, `Encoded { label, value }`, `Json { summary, raw_payload_id }`, `Code { language, source }`, `PayloadRef { label, raw_payload_id }`. |
| `enum ProducerRef` | pub | `model::conversation` | `UserInput`, `Inference { inference_call_id }`, `Tool { tool_call_id }`, `CodeCell { code_cell_id }`, `InteractionEdge { edge_id }`, `Compaction { compaction_id }`, `Harness`. |
| `struct InferenceCall` | pub | `model::conversation` | Requête upstream : `inference_call_id`, `thread_id`, `coder_turn_id`, `execution`, `model`, `provider_name`, `response_id?`, `upstream_request_id?`, IDs d'items requête/réponse, `usage?`, refs de payload bruts. |
| `struct TokenUsage` | pub | `model::conversation` | `input_tokens`, `cached_input_tokens`, `output_tokens`, `reasoning_output_tokens`. |
| `struct CodeCell` | pub | `model::runtime` | Cellule `exec` JS : `code_cell_id`, `model_visible_call_id`, `thread_id`, `coder_turn_id`, `source_item_id`, `output_item_ids`, `runtime_cell_id?`, `execution`, `runtime_status`, timestamps de réponse initiale et de yield, `source_js`, `nested_tool_call_ids`, `wait_tool_call_ids`. |
| `enum CodeCellRuntimeStatus` | pub | `model::runtime` | `Starting`, `Running`, `Yielded`, `Completed`, `Failed`, `Terminated`. |
| `struct Compaction` | pub | `model::runtime` | Checkpoint de compaction : `compaction_id`, `thread_id`, `coder_turn_id`, `installed_at_unix_ms`, `marker_item_id`, `request_ids`, `input_item_ids`, `replacement_item_ids`. |
| `struct CompactionRequest` | pub | `model::runtime` | Requête upstream de compaction : `compaction_request_id`, `compaction_id`, `thread_id`, `coder_turn_id`, `execution`, `model`, `provider_name`, refs de payload bruts. |
| `struct ToolCall` | pub | `model::runtime` | Appel d'outil runtime : `tool_call_id`, `mcp_call_id?`, `model_visible_call_id?`, `code_mode_runtime_tool_id?`, `thread_id`, `started_by_coder_turn_id?`, `execution`, `requester`, `kind`, items de call/output visibles, `terminal_operation_id?`, `summary`, refs de payload bruts. |
| `enum ToolCallRequester` | pub | `model::runtime` | `Model` ou `CodeCell { code_cell_id }`. |
| `enum ToolCallKind` | pub | `model::runtime` | `ExecCommand`, `WriteStdin`, `ApplyPatch`, `Mcp { server, tool }`, `Web`, `ImageGeneration`, `SpawnAgent`, `AssignAgentTask`, `SendMessage`, `WaitAgent`, `CloseAgent`, `Other { name }`. |
| `enum ToolCallSummary` | pub | `model::runtime` | `Terminal { operation_id }`, `Agent { target_agent_path, task_name?, message_preview }`, `WaitAgent { target_agent_path?, timeout_ms? }`, `Generic { label, input_preview?, output_preview? }`. |
| `struct TerminalSession` | pub | `model::runtime` | Session de processus terminal : `terminal_id`, `thread_id`, `created_by_operation_id`, `operation_ids`, `execution`. |
| `struct TerminalOperation` | pub | `model::runtime` | Opération commande/write/poll : `operation_id`, `terminal_id?`, `tool_call_id`, `kind`, `execution`, `request`, `result?`, `model_observations`, `raw_payload_ids`. |
| `enum TerminalOperationKind` | pub | `model::runtime` | `ExecCommand`, `WriteStdin`. |
| `enum TerminalRequest` | pub | `model::runtime` | `ExecCommand { command, display_command, cwd, yield_time_ms?, max_output_tokens? }`, `WriteStdin { stdin, yield_time_ms?, max_output_tokens? }`. |
| `struct TerminalResult` | pub | `model::runtime` | `exit_code?`, `stdout`, `stderr`, `formatted_output?`, `original_token_count?`, `chunk_id?`. |
| `struct TerminalModelObservation` | pub | `model::runtime` | `call_item_ids`, `output_item_ids`, `source: TerminalObservationSource`. |
| `enum TerminalObservationSource` | pub | `model::runtime` | `DirectToolCall`, `CodeCellOutput`. |
| `struct InteractionEdge` | pub | `model::runtime` | Arête d'information-flow : `edge_id`, `kind`, `source: TraceAnchor`, `target: TraceAnchor`, timestamps, `carried_item_ids`, `carried_raw_payload_ids`. |
| `enum InteractionEdgeKind` | pub | `model::runtime` | `SpawnAgent`, `AssignAgentTask`, `SendMessage`, `AgentResult`, `CloseAgent`. |
| `enum TraceAnchor` | pub | `model::runtime` | `ConversationItem { item_id }`, `ToolCall { tool_call_id }`, `Thread { thread_id }`. |

**Événements bruts**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct RawTraceEvent` | pub | `raw_event` | Enveloppe : `schema_version`, `seq`, `wall_time_unix_ms`, `rollout_id`, `thread_id?`, `coder_turn_id?`, `payload`. |
| `struct RawTraceEventContext` | pub | `raw_event` | `thread_id?`, `coder_turn_id?` (fourni par le hot-path). |
| `enum RawTraceEventPayload` | pub | `raw_event` | 25 variantes : `RolloutStarted`, `RolloutEnded`, `ThreadStarted`, `ThreadEnded`, `CoderTurnStarted`, `CoderTurnEnded`, `InferenceStarted`, `InferenceCompleted`, `InferenceFailed`, `InferenceCancelled`, `ToolCallStarted`, `McpToolCallCorrelationAssigned`, `ToolCallRuntimeStarted`, `ToolCallRuntimeEnded`, `ToolCallEnded`, `CodeCellStarted`, `CodeCellInitialResponse`, `CodeCellEnded`, `CompactionRequestStarted`, `CompactionRequestCompleted`, `CompactionRequestFailed`, `CompactionInstalled`, `AgentResultObserved`, `ProtocolEventObserved`, `Other { kind, summary, payloads, metadata }`. |
| `enum RawToolCallRequester` | pub | `raw_event` | `Model` ou `CodeCell { runtime_cell_id }`. |
| `type RawEventSeq = u64` | pub | `raw_event` | Numéro de séquence monotone assigné par le writer. |

**Payloads**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct RawPayloadRef` | pub | `payload` | `raw_payload_id`, `kind: RawPayloadKind`, `path` (relatif au bundle). |
| `type RawPayloadId = String` | pub | `payload` | ID stable d'un payload dans le bundle. |
| `enum RawPayloadKind` | pub | `payload` | `InferenceRequest`, `InferenceResponse`, `CompactionRequest`, `CompactionCheckpoint`, `CompactionResponse`, `ToolInvocation`, `ToolResult`, `ToolRuntimeEvent`, `TerminalRuntimeEvent`, `ProtocolEvent`, `SessionMetadata`, `AgentResult`. |

**Bundle**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct TraceBundleManifest` | privé (pub crate) | `bundle` | Manifeste JSON du bundle : `schema_version`, `trace_id`, `rollout_id`, `root_thread_id`, `started_at_unix_ms`, `raw_event_log`, `payloads_dir`. |

**Writer**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct TraceWriter` | pub | `writer` | Writer append-only thread-safe (mutex interne). Crée le bundle, sérialise les payloads JSON, appende les événements. |
| `struct TraceWriterInner` | privé | `writer` | `manifest`, `payloads_dir`, `event_log: BufWriter<File>`, `next_seq`, `next_payload_ordinal`. |

**Contextes de trace hot-path**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ThreadTraceContext` | pub | `thread` | Handle no-op capable pour un thread. Façade principale du hot-path. |
| `struct ThreadStartedTraceMetadata` | pub | `thread` | Payload de démarrage de session (opérationnel, non réduit). |
| `struct AgentResultTracePayload<'a>` | pub | `thread` | Payload d'une notification de complétion enfant vers le parent. |
| `enum ThreadTraceContextState` | privé | `thread` | `Disabled` ou `Enabled(EnabledThreadTraceContext)`. |
| `struct EnabledThreadTraceContext` | privé | `thread` | `writer: Arc<TraceWriter>`, `root_thread_id`, `thread_id`. |
| `struct InferenceTraceContext` | pub | `inference` | Handle no-op capable pour les tentatives d'inférence d'un tour. |
| `struct InferenceTraceAttempt` | pub | `inference` | Une tentative upstream concrète ; protège les événements terminaux par `AtomicBool`. |
| `struct EnabledInferenceTraceContext` | privé | `inference` | `writer`, `thread_id`, `coder_turn_id`, `model`, `provider_name`. |
| `struct EnabledInferenceTraceAttempt` | privé | `inference` | `context`, `inference_call_id`, `terminal_recorded: AtomicBool`. |
| `struct TracedResponseStreamOutput<'a>` | privé | `inference` | Payload sérialisé : `response_id?`, `upstream_request_id?`, `token_usage?`, `output_items`. |
| `struct CompactionTraceContext` | pub | `compaction` | Handle no-op capable pour un checkpoint de compaction. |
| `struct CompactionTraceAttempt` | pub | `compaction` | Une tentative upstream de compaction. |
| `struct CompactionCheckpointTracePayload<'a>` | pub | `compaction` | `input_history`, `replacement_history` (par référence). |
| `struct TracedCompactionCompleted` | privé | `compaction` | `output_items: Vec<JsonValue>`. |
| `struct CodeCellTraceContext` | pub | `code_cell` | Handle no-op capable pour une cellule code-mode. |
| `struct CodeCellResponseTracePayload<'a>` | privé | `code_cell` | `response: &RuntimeResponse`. |
| `struct ToolDispatchTraceContext` | pub | `tool_dispatch` | Handle no-op capable pour un dispatch d'outil. |
| `struct ToolDispatchInvocation` | pub | `tool_dispatch` | `thread_id`, `coder_turn_id`, `tool_call_id`, `tool_name`, `tool_namespace?`, `requester`, `payload`. |
| `enum ToolDispatchRequester` | pub | `tool_dispatch` | `Model { model_visible_call_id }` ou `CodeCell { runtime_cell_id, runtime_tool_call_id }`. |
| `enum ToolDispatchPayload` | pub | `tool_dispatch` | `Function { arguments }`, `ToolSearch { arguments }`, `Custom { input }`, `LocalShell { command, workdir?, timeout_ms?, sandbox_permissions?, prefix_rule?, additional_permissions?, justification? }`. |
| `enum ToolDispatchResult` | pub | `tool_dispatch` | `DirectResponse { response_item }`, `CodeModeResponse { value }`. |
| `struct McpCallTraceContext` | pub | `mcp` | `mcp_call_id: Option<McpCallId>` — injecte la clé de corrélation MCP dans les métadonnées de requête. |

**Mappage de protocole (`protocol_event`, privé)**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct CoderTurnTraceEvent` | privé (pub crate) | `protocol_event` | `context_turn_id`, `payload`. |
| `enum ToolRuntimeTraceEvent<'a>` | privé (pub crate) | `protocol_event` | `Started { tool_call_id, payload }`, `Ended { tool_call_id, status, payload }`. |
| `enum ToolRuntimePayload<'a>` | privé (pub crate) | `protocol_event` | 14 variantes empruntées (`ExecCommandBegin/End`, `PatchApplyBegin/End`, `McpToolCallBegin/End`, `CollabAgent*`, `CollabWaiting*`, `CollabClose*`). |

**Réducteur (types internes)**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct TraceReducer` | privé | `reducer` | État mutable du replay : `rollout`, `bundle_dir`, compteurs ordinaux, snapshots de conversation par thread, queues de code-cells et d'arêtes pending. |
| `struct StartedInferenceCall` | privé | `reducer::inference` | Champs de démarrage d'inférence (évite les arguments positionnels). |
| `struct StartedCompactionRequest` | privé | `reducer::compaction` | Champs de démarrage de requête de compaction. |
| `struct ToolCallStarted` | privé | `reducer::tool` | Champs de démarrage d'un tool call. |
| `struct StartedCodeCell` | privé | `reducer::code_cell` | `code_cell_id`, `runtime_cell_id`, `model_visible_call_id`, `source_js`. |
| `struct PendingCodeCellStart` | privé | `reducer::code_cell` | Start en attente de l'item source. |
| `struct PendingCodeCellLifecycleEvent` | privé | `reducer::code_cell` | Événement de cycle de vie en attente du start. |
| `enum PendingCodeCellLifecycleEventKind` | privé | `reducer::code_cell` | `InitialResponse { runtime_cell_id, status }`, `Ended { status }`. |
| `struct PendingAgentInteractionEdge` | privé (`pub in crate::reducer`) | `reducer::tool::agents` | Arête multi-agent en attente de l'item cible. |
| `struct ObservedAgentResultEdge` | privé (`pub in crate::reducer`) | `reducer::tool::agents` | Notification de complétion enfant→parent. |
| `struct ReducedCompactionCheckpoint` | privé | `reducer::conversation` | `input_item_ids`, `marker_item_id`, `replacement_item_ids`. |
| `enum ReconcileMode` | privé | `reducer::conversation` | `FullSnapshot`, `AppendOnly`. |
| `struct NormalizedConversationItem` | privé | `reducer::conversation::normalize` | `role`, `channel?`, `kind`, `body`, `call_id?` — avant assignation d'identité. |
| `struct TerminalOperationStart<'a>` | privé | `reducer::tool::terminal` | Champs d'insertion d'une opération terminale. |

### 4.2 Fonctions et méthodes

**`TraceWriter`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `TraceWriter::create(bundle_dir, trace_id, rollout_id, root_thread_id) -> Result<Self>` | pub | Crée le répertoire, écrit `manifest.json`, ouvre `trace.jsonl`. |
| `TraceWriter::write_json_payload(kind, value) -> Result<RawPayloadRef>` | pub | Écrit un payload JSON numéroté dans `payloads/`, retourne la référence stable. |
| `TraceWriter::append(payload) -> Result<RawTraceEvent>` | pub | Appende un événement sans contexte. |
| `TraceWriter::append_with_context(context, payload) -> Result<RawTraceEvent>` | pub | Appende un événement avec `thread_id` et `coder_turn_id`. |
| `TraceWriter::lock_inner() -> MutexGuard<'_>` | privé | Acquiert le mutex en préservant l'état post-panic (via `PoisonError::into_inner`). |

**`ThreadTraceContext`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `ThreadTraceContext::disabled() -> Self` | pub | Construit un handle no-op. |
| `ThreadTraceContext::start_root_or_disabled(metadata) -> Self` | pub | Lit `AILIANCE_CODER_ROLLOUT_TRACE_ROOT_ENV`, crée le bundle ou retourne disabled. |
| `ThreadTraceContext::start_root_in_root_for_test(root, metadata) -> Result<Self>` | pub | Variante de test sans variable d'environnement. |
| `ThreadTraceContext::start(writer, root_thread_id, metadata) -> Self` | privé (pub crate) | Démarre un thread dans un bundle existant. |
| `ThreadTraceContext::is_enabled() -> bool` | pub | Vrai si le handle enregistre des événements. |
| `ThreadTraceContext::start_child_thread_trace_or_disabled(metadata) -> Self` | pub | Crée un handle enfant partageant le writer du parent. |
| `ThreadTraceContext::record_ended(status)` | pub | Émet `ThreadEnded` + `RolloutEnded` pour le thread racine. |
| `ThreadTraceContext::record_protocol_event(event)` | pub | Wrape les événements de protocole sélectionnés en breadcrumbs bruts. |
| `ThreadTraceContext::record_coder_turn_event(default_turn_id, event)` | pub | Traduit les événements de lifecycle de tour en typed trace events. |
| `ThreadTraceContext::record_tool_call_event(coder_turn_id, event)` | pub | Traduit les événements de runtime outil en typed observations. |
| `ThreadTraceContext::record_agent_result_interaction(child_turn, parent_thread, payload)` | pub | Émet `AgentResultObserved` pour une notification enfant→parent. |
| `ThreadTraceContext::record_coder_turn_started(coder_turn_id)` | pub | Émet `CoderTurnStarted` explicitement (intégration tests). |
| `ThreadTraceContext::start_code_cell_trace(turn_id, runtime_cell_id, call_id, source_js) -> CodeCellTraceContext` | pub | Démarre une cellule code-mode et retourne le handle. |
| `ThreadTraceContext::code_cell_trace_context(turn_id, runtime_cell_id) -> CodeCellTraceContext` | pub | Construit un handle pour une cellule déjà démarrée. |
| `ThreadTraceContext::start_tool_dispatch_trace(invocation_fn) -> ToolDispatchTraceContext` | pub | Démarre le lifecycle d'un dispatch d'outil (invocation lazy). |
| `ThreadTraceContext::inference_trace_context(turn_id, model, provider) -> InferenceTraceContext` | pub | Retourne un contexte d'inférence pour un tour. |
| `ThreadTraceContext::compaction_trace_context(turn_id, compaction_id, model, provider) -> CompactionTraceContext` | pub | Retourne un contexte de compaction pour un checkpoint. |
| `ThreadTraceContext::start_mcp_call_trace(tool_call_id) -> McpCallTraceContext` | pub | Génère un UUID MCP, émet `McpToolCallCorrelationAssigned`, retourne le handle. |

**`InferenceTraceContext` / `InferenceTraceAttempt`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `InferenceTraceContext::disabled() -> Self` | pub | No-op. |
| `InferenceTraceContext::enabled(writer, thread_id, turn_id, model, provider) -> Self` | pub | Actif. |
| `InferenceTraceContext::start_attempt() -> InferenceTraceAttempt` | pub | Alloue un `InferenceCallId` UUID v4. |
| `InferenceTraceAttempt::disabled() -> Self` | pub | No-op. |
| `InferenceTraceAttempt::add_request_headers(headers)` | pub | Injecte `x-coder-inference-call-id` si actif. |
| `InferenceTraceAttempt::record_started(request)` | pub | Écrit le payload de requête et émet `InferenceStarted`. |
| `InferenceTraceAttempt::record_completed(response_id, req_id?, usage?, items)` | pub | Écrit le payload de réponse et émet `InferenceCompleted`. |
| `InferenceTraceAttempt::record_failed(error, req_id?, items)` | pub | Émet `InferenceFailed`. |
| `InferenceTraceAttempt::record_cancelled(reason, req_id?, items)` | pub | Émet `InferenceCancelled`. |
| `trace_response_item_json(item) -> JsonValue` | privé (pub crate) | Restaure `content` de raisonnement omis par le sérialiseur normal. |

**`CompactionTraceContext` / `CompactionTraceAttempt`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `CompactionTraceContext::disabled() -> Self` | pub | No-op. |
| `CompactionTraceContext::enabled(writer, thread_id, turn_id, compaction_id, model, provider) -> Self` | pub | Actif. |
| `CompactionTraceContext::start_attempt(request) -> CompactionTraceAttempt` | pub | Écrit le payload de requête et émet `CompactionRequestStarted`. |
| `CompactionTraceContext::record_installed(checkpoint)` | pub | Écrit le checkpoint et émet `CompactionInstalled`. |
| `CompactionTraceAttempt::record_completed(output_items)` | pub | Émet `CompactionRequestCompleted`. |
| `CompactionTraceAttempt::record_result(result)` | pub | Dispatcher `Ok`→`record_completed`, `Err`→`record_failed`. |
| `CompactionTraceAttempt::record_failed(error)` | pub | Émet `CompactionRequestFailed`. |

**`CodeCellTraceContext`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `CodeCellTraceContext::record_started(model_visible_call_id, source_js)` | pub | Émet `CodeCellStarted`. |
| `CodeCellTraceContext::record_initial_response(response)` | pub | Émet `CodeCellInitialResponse`. |
| `CodeCellTraceContext::record_ended(response)` | pub | Émet `CodeCellEnded`. |

**`ToolDispatchTraceContext`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `ToolDispatchTraceContext::is_enabled() -> bool` | pub | Teste si le contexte va enregistrer. |
| `ToolDispatchTraceContext::record_completed(status, result)` | pub | Émet `ToolCallEnded` avec payload de résultat. |
| `ToolDispatchTraceContext::record_failed(error)` | pub | Émet `ToolCallEnded` avec status `Failed`. |

**`McpCallTraceContext`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `McpCallTraceContext::disabled() -> Self` | pub | No-op. |
| `McpCallTraceContext::add_request_meta(meta) -> Option<JsonValue>` | pub | Injecte `coder_bridge_mcp_call_id` dans les métadonnées MCP. |

**Réducteur**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `replay_bundle(bundle_dir) -> Result<RolloutTrace>` | pub | Lit `manifest.json` + `trace.jsonl`, applique les reducers, retourne le graphe réduit. |

**`RawTraceEventPayload`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `RawTraceEventPayload::raw_payload_refs() -> Vec<&RawPayloadRef>` | privé (pub crate) | Retourne les refs de payload à vérifier avant d'appender l'événement. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `AILIANCE_CODER_ROLLOUT_TRACE_ROOT_ENV` | pub `const &str` | `thread` | `"AILIANCE_CODER_ROLLOUT_TRACE_ROOT"` — variable d'environnement d'activation. |
| `REDUCED_STATE_FILE_NAME` | pub `const &str` | `bundle` | `"state.json"` — nom conventionnel du cache reducer. |
| `MANIFEST_FILE_NAME` | privé `const &str` | `bundle` | `"manifest.json"` |
| `RAW_EVENT_LOG_FILE_NAME` | privé `const &str` | `bundle` | `"trace.jsonl"` |
| `PAYLOADS_DIR_NAME` | privé `const &str` | `bundle` | `"payloads"` |
| `TRACE_MANIFEST_SCHEMA_VERSION` | privé `const u32` | `bundle` | `1` |
| `REDUCED_TRACE_SCHEMA_VERSION` | privé `const u32` | `bundle` | `1` |
| `RAW_TRACE_EVENT_SCHEMA_VERSION` | privé `const u32` | `raw_event` | `1` |
| `INFERENCE_CALL_ID_HEADER` | privé `const &str` | `inference` | `"x-coder-inference-call-id"` |
| `MCP_CALL_ID_META_KEY` | privé `const &str` | `mcp` | `"coder_bridge_mcp_call_id"` |
| `NEXT_COMPACTION_REQUEST` | privé `static AtomicU64` | `compaction` | Compteur atomique des IDs de requêtes de compaction. |
| `MAX_PREVIEW_CHARS` | privé `const usize` | `tool_dispatch` | `160` — taille max du preview d'input dans les summaries. |

### 4.4 API publique exportée (`pub use`)

Depuis `lib.rs` :

| Réexport | Source |
|----------|--------|
| `REDUCED_STATE_FILE_NAME` | `bundle` |
| `CodeCellTraceContext` | `code_cell` |
| `CompactionCheckpointTracePayload` | `compaction` |
| `CompactionTraceAttempt` | `compaction` |
| `CompactionTraceContext` | `compaction` |
| `InferenceTraceAttempt` | `inference` |
| `InferenceTraceContext` | `inference` |
| `McpCallTraceContext` | `mcp` |
| `model::*` | tous les types et alias du modèle réduit |
| `RawPayloadId` | `payload` |
| `RawPayloadKind` | `payload` |
| `RawPayloadRef` | `payload` |
| `RawEventSeq` | `raw_event` |
| `RawToolCallRequester` | `raw_event` |
| `RawTraceEvent` | `raw_event` |
| `RawTraceEventContext` | `raw_event` |
| `RawTraceEventPayload` | `raw_event` |
| `replay_bundle` | `reducer` |
| `AgentResultTracePayload` | `thread` |
| `AILIANCE_CODER_ROLLOUT_TRACE_ROOT_ENV` | `thread` |
| `ThreadStartedTraceMetadata` | `thread` |
| `ThreadTraceContext` | `thread` |
| `ToolDispatchInvocation` | `tool_dispatch` |
| `ToolDispatchPayload` | `tool_dispatch` |
| `ToolDispatchRequester` | `tool_dispatch` |
| `ToolDispatchResult` | `tool_dispatch` |
| `ToolDispatchTraceContext` | `tool_dispatch` |
| `TraceWriter` | `writer` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_rollout_trace"]
        LIB["lib.rs\nfaçade pub use"]

        subgraph hotpath["Hot-path producers"]
            THREAD["thread.rs\nThreadTraceContext\nstart_root_or_disabled\nrecord_*"]
            INFERENCE["inference.rs\nInferenceTraceContext\nInferenceTraceAttempt"]
            COMPACT["compaction.rs\nCompactionTraceContext\nCompactionTraceAttempt"]
            CELL["code_cell.rs\nCodeCellTraceContext"]
            TOOL["tool_dispatch.rs\nToolDispatchTraceContext\nToolDispatchInvocation"]
            MCP["mcp.rs\nMcpCallTraceContext"]
        end

        subgraph storage["Stockage brut"]
            WRITER["writer.rs\nTraceWriter\n(Mutex interne)"]
            BUNDLE["bundle.rs\nTRACE_MANIFEST\nconstantes de layout"]
            REVENT["raw_event.rs\nRawTraceEvent\nRawTraceEventPayload (25 variantes)"]
            PAYLOAD["payload.rs\nRawPayloadRef\nRawPayloadKind"]
        end

        subgraph reduced["Modèle réduit"]
            MODEL["model/mod.rs\nRolloutTrace\ntype aliases"]
            SESSION["model/session.rs\nAgentThread · CoderTurn\nExecutionWindow · RolloutStatus"]
            CONV["model/conversation.rs\nConversationItem · InferenceCall\nTokenUsage"]
            RUNTIME["model/runtime.rs\nToolCall · CodeCell · Compaction\nTerminalSession · InteractionEdge"]
        end

        subgraph reducer_mod["Réducteur offline"]
            REDUCER["reducer/mod.rs\nreplay_bundle\nTraceReducer"]
            R_THREAD["reducer/thread.rs\nstart/end thread+turn"]
            R_INF["reducer/inference.rs\nstart/complete InferenceCall"]
            R_CONV["reducer/conversation.rs\nreconcile_conversation_items\nreduce_compaction_checkpoint"]
            R_NORM["reducer/conversation/normalize.rs\nnormalize_model_items"]
            R_COMPACT["reducer/compaction.rs\nstart/complete CompactionRequest\nreduce_compaction_installed"]
            R_CELL["reducer/code_cell.rs\nstart_or_queue_code_cell\nflush_pending_code_cell_starts"]
            R_TOOL["reducer/tool.rs\nstart/end ToolCall\nattach_model_visible_tool_item"]
            R_AGENTS["reducer/tool/agents.rs\nspawn/task/message/result/close edges"]
            R_TERM["reducer/tool/terminal.rs\nTerminalOperation·TerminalSession"]
        end

        PROTOEV["protocol_event.rs\ncoder_turn_trace_event\ntool_runtime_trace_event"]
    end

    LIB --> hotpath & WRITER & REVENT & PAYLOAD & MODEL & REDUCER

    THREAD --> WRITER
    THREAD --> INFERENCE
    THREAD --> COMPACT
    THREAD --> CELL
    THREAD --> TOOL
    THREAD --> MCP
    THREAD --> PROTOEV

    WRITER --> BUNDLE
    WRITER --> REVENT
    WRITER --> PAYLOAD

    REDUCER --> R_THREAD & R_INF & R_CONV & R_COMPACT & R_CELL & R_TOOL
    R_CONV --> R_NORM
    R_TOOL --> R_AGENTS & R_TERM
    REDUCER --> MODEL

    crate -.->|"RuntimeResponse"| CODEMODE["coder-code-mode"]
    crate -.->|"EventMsg · ResponseItem\nTokenUsage · CollabEvents"| PROTOCOL["coder-protocol"]
```

## 6. Diagramme de flux (cycle de vie d'un rollout tracé)

```mermaid
flowchart TD
    ENV{"AILIANCE_CODER_ROLLOUT_TRACE_ROOT\npositionnée ?"}
    ENV -->|non| NOOP["ThreadTraceContext::disabled()\ntous les appels sont no-op"]
    ENV -->|oui| ROOT["ThreadTraceContext::start_root_or_disabled()\ncrée TraceWriter dans bundle_dir"]
    ROOT --> MANIFEST["écrit manifest.json\ntrace_id · rollout_id · root_thread_id"]
    ROOT --> EVSTART["append RolloutStarted\nappend ThreadStarted + payload metadata"]

    ROOT --> TURN["record_coder_turn_event()\nCoderTurnStarted"]
    TURN --> INF["inference_trace_context()\nstart_attempt()\nrecord_started(request_payload)"]
    INF -->|"réponse provider"| INFEND["record_completed / record_failed / record_cancelled\nwrite_json_payload InferenceResponse"]

    TURN --> DISP["start_tool_dispatch_trace()\nappend ToolCallStarted + invocation_payload"]
    DISP -->|"runtime begin"| RTSTART["record_tool_call_event()\nappend ToolCallRuntimeStarted"]
    DISP -->|"runtime end"| RTEND["append ToolCallRuntimeEnded"]
    DISP -->|"résultat dispatch"| DISPEND["record_completed / record_failed\nappend ToolCallEnded"]

    TURN --> CELL["start_code_cell_trace()\nCodeCellStarted"]
    CELL -->|"réponse initiale"| CELLINIT["record_initial_response()\nCodeCellInitialResponse"]
    CELL -->|"fin"| CELLEND["record_ended()\nCodeCellEnded"]

    TURN --> COMPACT["compaction_trace_context()\nstart_attempt → CompactionRequestStarted\nrecord_installed → CompactionInstalled"]

    TURN --> TURNEND["record_coder_turn_event(TurnComplete/TurnAborted)\nCoderTurnEnded"]
    TURNEND --> ROLLEND["record_ended(status)\nThreadEnded + RolloutEnded (si racine)"]

    ROLLEND --> REPLAY["replay_bundle(bundle_dir)\nlit manifest.json + trace.jsonl ligne par ligne"]
    REPLAY --> REDUCE["TraceReducer::apply_event() pour chaque RawTraceEvent"]
    REDUCE --> STATE["RolloutTrace\n(state.json optionnel)"]
```

## 7. Diagramme de séquence (réconciliation de conversation dans le réducteur)

```mermaid
sequenceDiagram
    participant Dispatcher as "TraceReducer::apply_event"
    participant InfR as "reducer::inference"
    participant ConvR as "reducer::conversation"
    participant Norm as "conversation::normalize"
    participant ToolR as "reducer::tool"
    participant CellR as "reducer::code_cell"

    Dispatcher->>InfR: start_inference_call(StartedInferenceCall)
    InfR->>ConvR: reduce_inference_request(thread_id, request_payload)
    ConvR->>Norm: normalize_model_items(request_items)
    Norm-->>ConvR: Vec(NormalizedConversationItem)
    loop "pour chaque item normalisé"
        ConvR->>ConvR: reconcile_conversation_items\n(FullSnapshot ou AppendOnly)
        ConvR->>ToolR: attach_model_visible_tool_item(item_id, call_id, kind)
        ConvR->>CellR: attach_model_visible_code_cell_item(item_id, call_id, kind)
        ConvR->>ConvR: resolve_pending_agent_edges_for_item(item_id)
    end
    ConvR->>CellR: flush_pending_code_cell_starts()
    ConvR-->>InfR: Vec(request_item_ids)
    InfR-->>Dispatcher: InferenceCall insérée dans rollout.inference_calls

    Dispatcher->>InfR: complete_inference_call(InferenceCompleted)
    InfR->>ConvR: reduce_inference_response(inference_call_id, response_payload)
    Norm-->>ConvR: Vec(NormalizedConversationItem)
    loop "pour chaque output item"
        ConvR->>ConvR: reconcile_conversation_items (AppendOnly)
        ConvR->>ToolR: attach_model_visible_tool_item
        ConvR->>CellR: attach_model_visible_code_cell_item
    end
    ConvR->>CellR: flush_pending_code_cell_starts()
    ConvR-->>InfR: Vec(response_item_ids)
    InfR-->>Dispatcher: InferenceCall mise à jour (status, usage, response_item_ids)
```

## 8. Points d'attention

### Format de bundle et de trace

- **Layout fixe** : `manifest.json` + `trace.jsonl` + `payloads/*.json` +
  `state.json` (optionnel, écrit par le réducteur). Les noms sont des constantes
  versionées dans `bundle.rs` ; tout changement casse la compatibilité ascendante
  des bundles existants.
- **Ordre strict** : le writer assigne `seq` en séquence monotone globale.
  Les payloads sont toujours écrits *avant* l'événement qui les référence
  (`write_json_payload` puis `append`) afin que tout replay interrompu ne pointe
  jamais vers un fichier absent.
- **Identifiants de trace et de rollout distincts** : `trace_id` identifie
  l'artefact de diagnostic ; `rollout_id` identifie la session Coder. L'un peut
  être rejoué plusieurs fois sans changer l'identité produit.
- **Variable d'environnement** : `AILIANCE_CODER_ROLLOUT_TRACE_ROOT` — noter
  qu'il subsiste dans le README une référence obsolète à `CODEX_ROLLOUT_TRACE_ROOT`
  qui ne correspond plus à la constante effective `AILIANCE_CODER_ROLLOUT_TRACE_ROOT_ENV`.

### Format de rollout et modèle de trace

- **`RolloutTrace.schema_version`** : actuellement `1`. Aucune migration automatique
  n'est implémentée ; un bundle produit avec une version antérieure du writer peut
  échouer au replay si des variantes de `RawTraceEventPayload` manquent.
- **`code_cell_id` dérivé** : `format!("code_cell:{model_visible_call_id}")`.
  Le runtime cell id est thread-local et éphémère ; le call id Responses API est
  l'identité durable. Le pont entre les deux namespaces vit dans
  `code_cell_ids_by_runtime`.
- **Queuing bi-directionnel pour code-mode** : un `CodeCellStarted` peut arriver
  avant que l'item source `CustomToolCall` existe dans le graphe (l'exécution
  démarre avant la fin du stream). Le réducteur queue le start et ses événements
  de lifecycle dans `pending_code_cell_starts` / `pending_code_cell_lifecycle_events`
  et les résout dans `flush_pending_code_cell_starts` après chaque réduction de
  conversation.
- **Arêtes multi-agents en attente** : les arêtes `spawn_agent`, `followup_task`,
  `send_message`, `agent_result` ciblent un `ConversationItem` côté destinataire
  qui peut ne pas exister au moment de l'observation. Elles restent dans
  `pending_agent_interaction_edges` jusqu'à `resolve_pending_agent_edges_for_item`.
  À la fin du replay, `resolve_pending_spawn_edge_fallbacks` matérialise les arêtes
  dont l'enfant a échoué avant de produire le moindre item de conversation.
- **Réconciliation de conversation** : le réducteur maintient un snapshot de la
  conversation modèle-visible par thread. Les requêtes full (`previous_response_id`
  absent) utilisent `FullSnapshot` (reuse si même contenu et même position, sinon
  recherche dans le snapshot, sinon création). Les deltas et les réponses utilisent
  `AppendOnly` (mismatch = erreur). Après compaction, la prochaine full request
  est réconciliée contre `pending_compaction_replacement_item_ids` pour éviter
  de réutiliser des IDs pre-compaction.
- **Raisonnement chiffré** : les items `Reasoning` peuvent apparaître avec
  `content` readable lors de la réponse mais seulement avec `encrypted_content`
  dans les requêtes suivantes. La réconciliation les considère identiques si
  l'`Encoded` part correspond ; `merge_reasoning_body` fusionne text + summary +
  encoded pour le même item.
- **Suppression du dispatch `exec` direct** : `suppresses_tool_dispatch_trace`
  filtre les appels `ToolDispatchPayload::Custom` sans namespace dont le nom est
  `coder_code_mode::PUBLIC_TOOL_NAME` pour éviter de dupliquer la cellule code-mode
  avec un ToolCall générique.
- **Mutex poison-tolerant** : `TraceWriter::lock_inner` utilise
  `PoisonError::into_inner` pour préserver les événements de diagnostic même si
  un thread panique pendant l'écriture.
- **Dette observée** : le README référence `codex debug trace-reduce` mais la
  commande réelle peut différer selon la version du binaire. Aucun chemin de
  migration de schéma n'est implémenté. La serialization `ToolRuntimePayload` via
  un `impl Serialize` manuel délègue à chaque événement de protocole ; l'ajout de
  nouvelles variantes `EventMsg` dans `protocol_event.rs` nécessite une mise à
  jour explicite des deux `match` exhaustifs pour rester correct à la compilation.
