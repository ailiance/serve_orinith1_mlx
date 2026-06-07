# coder-analytics

> Crate de télémétrie du workspace : collecte, réduit et envoie les événements
> analytiques (tours, outils, Guardian, compaction, skills, plugins, fingerprints
> de lignes acceptées) vers l'endpoint `/coder/analytics-events/events`.

| | |
|---|---|
| **Couche** | 21 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-analytics` est la **couche de collecte et d'envoi** des événements de
télémétrie de Coder. Elle expose :

- **`AnalyticsEventsClient`** : API publique d'enregistrement de faits
  (`track_*`). Chaque appel pousse un `AnalyticsFact` dans une file `tokio::mpsc`
  de 256 entrées ; la file est consommée par une tâche Tokio en arrière-plan.
- **`AnalyticsReducer`** : machine à états interne qui corrèle les faits
  disparates (requêtes JSON-RPC, réponses, notifications, faits custom) en
  événements analytiques structurés (`TrackEventRequest`).
- **`accepted_lines`** : parsing de diffs unifiés pour extraire les empreintes
  SHA-1 des lignes ajoutées/supprimées (attribution de code).
- **Les types de faits et d'événements** : énumérations et structs décrivant
  chaque catégorie d'événement (turn, Guardian, compaction, outil, skill,
  plugin, hook, fingerprint…).

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas la logique métier des sessions ou des outils.
- Elle ne contient pas de routes HTTP ni de CLI.
- Elle ne gère pas l'authentification (déléguée à `coder-login`).
- Elle n'effectue aucune agrégation côté serveur.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-app-server-protocol` — types de requêtes/réponses/notifications
    JSON-RPC observés par le réducteur (`ClientRequest`, `ServerNotification`,
    `ThreadItem`, `InitializeParams`…).
  - `coder-git-utils` — récupération de l'URL et de la racine du dépôt Git
    pour les identifiants de skills et les hashs de repo.
  - `coder-login` — `AuthManager`, `CoderAuth` (vérification `uses_coder_backend`),
    `default_client` (constructeur HTTP, `originator`).
  - `coder-model-provider` — `auth_provider_from_auth` pour les en-têtes HTTP.
  - `coder-plugin` — `PluginTelemetryMetadata`, `PluginCapabilitySummary`,
    `PluginId`, `AppConnectorId`.
  - `coder-protocol` — `CoderErr`, `AskForApproval`, `PermissionProfile`,
    `TokenUsage`, `HookEventName`, `HookRunStatus`, `HookSource`,
    `SubAgentSource`, `ThreadSource`, `SessionSource`, `ModeKind`, `Personality`,
    `ReasoningSummary`, `ReasoningEffort`, `ServiceTier`, `ApprovalsReviewer`,
    `NetworkApprovalProtocol`, `SkillScope`.
  - `coder-utils-absolute-path` (dev uniquement) — support de test `test_path_buf`.
- **Dépendances externes notables** :
  - `os_info` — version de l'OS pour `CoderRuntimeMetadata`.
  - `serde`, `serde_json` — sérialisation JSON de tous les événements.
  - `sha1` — empreintes SHA-1 des lignes et identifiants de skills.
  - `tokio` (`macros`, `rt-multi-thread`) — canal `mpsc`, tâche d'envoi en
    arrière-plan.
  - `tracing` — avertissements en cas de contexte analytique manquant ou de
    file saturée.
  - `pretty_assertions` (dev) — assertions lisibles dans les tests.
- **Crates dépendantes** :
  `coder-app-server`, `coder-core`, `coder-core-api`, `coder-core-plugins`,
  `coder-core-skills`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les modules, réexporte les symboles publics, définit `now_unix_seconds`, `now_unix_millis` et trois helpers internes (`serialize_enum_as_string`, `usize_to_u64`, `option_i64_to_u64`). |
| `client` | privé (`pub use AnalyticsEventsClient`) | File mpsc + déduplication + méthodes `track_*` publiques + envoi HTTP vers `analytics-events/events`. |
| `events` | privé (nombreux `pub use`) | Structs et enums de sérialisation JSON pour chaque type d'événement ; helpers de construction (`coder_app_metadata`, `coder_hook_run_metadata`, etc.) ; types publics Guardian/AppServerRpc. |
| `facts` | privé (nombreux `pub use`) | Types de faits bruts ingérés par le réducteur (`AnalyticsFact`, `CustomAnalyticsFact`, `TurnResolvedConfigFact`, `CoderCompactionEvent`…) ; mapping `CoderErr` → `CoderErrKind`. |
| `reducer` | privé (`pub(crate) AnalyticsReducer`) | Machine à états asynchrone qui corrèle les faits en événements ; helpers de construction des payloads de tour, d'outil, de review, de skill. |
| `accepted_lines` | privé (`pub use accepted_line_fingerprints_from_unified_diff`, `pub use fingerprint_hash`) | Parsing de diff unifié, normalisation de lignes, hash SHA-1 de chemin/ligne/repo. |
| `analytics_client_tests` | privé `#[cfg(test)]` | Suite de tests d'intégration du réducteur (sérialisation JSON, flux turn complet, Guardian, reviews, fingerprints, dedup…). |
| `client_tests` | privé `#[cfg(test)]` | Tests unitaires du client (batching, isolement des requêtes `AcceptedLineFingerprints`). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits)

**Publics exportés depuis `lib.rs`**

| Symbole | Module | Rôle |
|---------|--------|------|
| `struct AcceptedLineFingerprint` | `facts` | `path_hash: String`, `line_hash: String` — empreinte SHA-1 d'une ligne acceptée. |
| `struct AcceptedLineFingerprintSummary` | `accepted_lines` | `accepted_added_lines`, `accepted_deleted_lines`, `line_fingerprints` — résultat du parsing d'un diff. Non réexporté par `lib.rs` mais public dans le module. |
| `struct TrackEventsContext` | `facts` | `model_slug`, `thread_id`, `turn_id` — contexte de suivi pour un tour. |
| `struct TurnResolvedConfigFact` | `facts` | Configuration résolue d'un tour : modèle, provider, permission profile, effort de raisonnement, politique d'approbation, mode de collaboration, service tier, etc. |
| `struct TurnTokenUsageFact` | `facts` | `turn_id`, `thread_id`, `token_usage: TokenUsage`. |
| `struct TurnCodexErrorFact` | `facts` | `turn_id`, `thread_id`, `error: TurnCodexError` (privé). Construit via `from_coder_err`. |
| `struct CoderTurnSteerEvent` | `facts` | Fait de steer d'un tour : `expected_turn_id?`, `accepted_turn_id?`, `num_input_images`, `result`, `rejection_reason?`, `created_at`. |
| `struct CoderCompactionEvent` | `facts` | Événement de compaction : thread/turn, trigger, reason, implementation, phase, strategy, status, tokens avant/après, timestamps. |
| `struct HookRunFact` | `facts` | `event_name: HookEventName`, `hook_source: HookSource`, `status: HookRunStatus`. |
| `struct SkillInvocation` | `facts` | `skill_name`, `skill_scope: SkillScope`, `skill_path: PathBuf`, `plugin_id?`, `invocation_type`. |
| `struct AppInvocation` | `facts` | `connector_id?`, `app_name?`, `invocation_type?`. |
| `struct SubAgentThreadStartedInput` | `facts` | Données d'initialisation d'un thread sous-agent (session, parent, client, modèle, source). |
| `enum TurnSubmissionType` | `facts` | `Default`, `Queued`. |
| `enum ThreadInitializationMode` | `facts` | `New`, `Forked`, `Resumed`. |
| `enum TurnStatus` | `facts` | `Completed`, `Failed`, `Interrupted`. |
| `enum TurnSteerResult` | `facts` | `Accepted`, `Rejected`. |
| `enum TurnSteerRejectionReason` | `facts` | `NoActiveTurn`, `ExpectedTurnMismatch`, `NonSteerableReview`, `NonSteerableCompact`, `EmptyInput`, `InputTooLarge`. |
| `enum AnalyticsJsonRpcError` | `facts` | `TurnSteer(TurnSteerRequestError)`, `Input(InputError)`. |
| `enum TurnSteerRequestError` | `facts` | `NoActiveTurn`, `ExpectedTurnMismatch`, `NonSteerableReview`, `NonSteerableCompact`. |
| `enum InputError` | `facts` | `Empty`, `TooLarge`. |
| `enum InvocationType` | `facts` | `Explicit`, `Implicit`. |
| `enum CompactionTrigger` | `facts` | `Manual`, `Auto`. |
| `enum CompactionReason` | `facts` | `UserRequested`, `ContextLimit`, `ModelDownshift`. |
| `enum CompactionImplementation` | `facts` | `Responses`, `ResponsesCompactionV2`, `ResponsesCompact`. |
| `enum CompactionPhase` | `facts` | `StandaloneTurn`, `PreTurn`, `MidTurn`. |
| `enum CompactionStrategy` | `facts` | `Memento`, `PrefixCompaction`. |
| `enum CompactionStatus` | `facts` | `Completed`, `Failed`, `Interrupted`. |
| `struct AnalyticsEventsClient` | `client` | Point d'entrée public : `queue: Option<AnalyticsEventsQueue>`. |
| `enum AppServerRpcTransport` | `events` | `Stdio`, `Websocket`, `InProcess`. |
| `enum GuardianReviewDecision` | `events` | `Approved`, `Denied`, `Aborted`. |
| `enum GuardianReviewTerminalStatus` | `events` | `Approved`, `Denied`, `Aborted`, `TimedOut`, `FailedClosed`. |
| `enum GuardianReviewFailureReason` | `events` | `Timeout`, `Cancelled`, `PromptBuildError`, `SessionError`, `ParseError`. |
| `enum GuardianReviewSessionKind` | `events` | `TrunkNew`, `TrunkReused`, `EphemeralForked`. |
| `enum GuardianApprovalRequestSource` | `events` | `MainTurn`, `DelegatedSubagent`. |
| `enum GuardianReviewedAction` | `events` | `Shell`, `UnifiedExec`, `Execve`, `ApplyPatch`, `NetworkAccess`, `McpToolCall`, `RequestPermissions`. |
| `struct GuardianReviewEventParams` | `events` | Payload complet d'un événement Guardian (IDs, décision, statut, tokens, latence…). |
| `struct GuardianReviewTrackContext` | `events` | Contexte de suivi d'une revue Guardian (IDs, timeout, instant de départ). |
| `struct GuardianReviewAnalyticsResult` | `events` | Résultat d'une revue Guardian (décision, modèle, usage tokens, latence). |

**Privés ou `pub(crate)` dans `events`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct TrackEventsRequest` | `pub(crate)` | Enveloppe JSON `{ events: Vec<TrackEventRequest> }`. |
| `enum TrackEventRequest` | `pub(crate)` | Union non-taguée (`#[serde(untagged)]`) de toutes les variantes d'événement (26 variantes). |
| `struct CoderAppServerClientMetadata` | `pub(crate)` | `product_client_id`, `client_name?`, `client_version?`, `rpc_transport`, `experimental_api_enabled?`. |
| `struct CoderRuntimeMetadata` | `pub(crate)` | `coder_rs_version`, `runtime_os`, `runtime_os_version`, `runtime_arch`. |
| `struct CoderToolItemEventBase` | `pub(crate)` | Base commune pour les événements d'items d'outil (IDs, durées, review counts, outcome). |
| `struct ThreadInitializedEvent` / `ThreadInitializedEventParams` | `pub(crate)` | Événement `coder_thread_initialized`. |
| `struct GuardianReviewEventRequest` / `GuardianReviewEventPayload` | `pub(crate)` | Requête et payload de l'événement Guardian. |
| `struct CoderCommandExecutionEventRequest` / `Params` | `pub(crate)` | Événement `coder_command_execution_event`. |
| `struct CoderFileChangeEventRequest` / `Params` | `pub(crate)` | Événement `coder_file_change_event`. |
| `struct CoderMcpToolCallEventRequest` / `Params` | `pub(crate)` | Événement `coder_mcp_tool_call_event`. |
| `struct CoderDynamicToolCallEventRequest` / `Params` | `pub(crate)` | Événement `coder_dynamic_tool_call_event`. |
| `struct CoderCollabAgentToolCallEventRequest` / `Params` | `pub(crate)` | Événement `coder_collab_agent_tool_call_event`. |
| `struct CoderWebSearchEventRequest` / `Params` | `pub(crate)` | Événement `coder_web_search_event`. |
| `struct CoderImageGenerationEventRequest` / `Params` | `pub(crate)` | Événement `coder_image_generation_event`. |
| `struct CoderTurnEventRequest` / `CoderTurnEventParams` | `pub(crate)` | Événement `coder_turn_event` (très dense : ~35 champs). |
| `struct CoderTurnSteerEventRequest` / `Params` | `pub(crate)` | Événement `coder_turn_steer_event`. |
| `struct CoderCompactionEventRequest` / `Params` | `pub(crate)` | Événement `coder_compaction_event`. |
| `struct CoderHookRunEventRequest` / `CoderHookRunMetadata` | `pub(crate)` | Événement `coder_hook_run`. |
| `struct CoderAppMentionedEventRequest` / `CoderAppUsedEventRequest` | `pub(crate)` | Événements `coder_app_mentioned` / `coder_app_used`. |
| `struct CoderPluginEventRequest` / `CoderPluginUsedEventRequest` | `pub(crate)` | Événements lifecycle plugin. |
| `struct CoderAcceptedLineFingerprintsEventRequest` / `Params` | `pub(crate)` | Événement `coder_accepted_line_fingerprints` (envoyé isolément). |
| `struct SkillInvocationEventRequest` / `Params` | `pub(crate)` | Événement `skill_invocation`. |
| `enum FinalApprovalOutcome` | `pub(crate)` | `Unknown`, `NotNeeded`, `ConfigAllowed`, `PolicyForbidden`, `GuardianApproved`, `GuardianDenied`, `GuardianAborted`, `UserApproved`, `UserApprovedForSession`, `UserDenied`, `UserAborted`. |
| `enum ToolItemTerminalStatus` | `pub(crate)` | `Completed`, `Failed`, `Rejected`, `Interrupted`. |
| `enum ToolItemFailureKind` | `pub(crate)` | `ToolError`, `ApprovalDenied`, `ApprovalAborted`, `SandboxDenied`, `PolicyForbidden`. |
| `enum ReviewSubjectKind` | `pub(crate)` | `CommandExecution`, `FileChange`, `McpToolCall`, `Permissions`, `NetworkAccess`. |
| `enum Reviewer` | `pub(crate)` | `Guardian`, `User`. |
| `enum ReviewTrigger` | `pub(crate)` | `Initial`, `SandboxDenial`, `NetworkPolicyDenial`, `ExecveIntercept`. |
| `enum ReviewStatus` | `pub(crate)` | `Approved`, `Denied`, `Aborted`, `TimedOut`. |
| `enum ReviewResolution` | `pub(crate)` | `None`, `SessionApproval`, `ExecPolicyAmendment`, `NetworkPolicyAmendment`. |
| `struct CoderReviewEventRequest` / `Params` | `pub(crate)` | Événement `coder_review_event` (marqué `#[allow(dead_code)]` — prévu pour le futur). |
| `enum WebSearchActionKind` | `pub(crate)` | `Search`, `OpenPage`, `FindInPage`, `Other`. |

**Privés dans `facts`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum AnalyticsFact` | `pub(crate)` | Union de tous les faits ingérables : `Initialize`, `ClientRequest`, `ClientResponse`, `ErrorResponse`, `ServerRequest`, `ServerResponse`, `EffectivePermissionsApprovalResponse`, `ServerRequestAborted`, `Notification`, `Custom(CustomAnalyticsFact)`. |
| `enum CustomAnalyticsFact` | `pub(crate)` | Faits qui ne transitent pas par le protocole app-server : `SubAgentThreadStarted`, `Compaction`, `GuardianReview`, `TurnResolvedConfig`, `TurnTokenUsage`, `TurnCodexError`, `SkillInvoked`, `AppMentioned`, `AppUsed`, `HookRun`, `PluginUsed`, `PluginStateChanged`. |
| `enum CoderErrKind` | `pub(crate)` | Miroir sérialisable de `CoderErr` (~30 variantes, platform-conditionnelles pour Linux). |
| `struct TurnCodexError` | `pub(crate)` | `kind: CoderErrKind`, `subreason?` (tronqué à 512 octets), `http_status_code?`. |
| `struct SkillInvokedInput` / `AppMentionedInput` / `AppUsedInput` / `HookRunInput` / `PluginUsedInput` / `PluginStateChangedInput` | `pub(crate)` | Enveloppes de faits custom (tracking + payload). |
| `enum PluginState` | `pub(crate)` | `Installed`, `Uninstalled`, `Enabled`, `Disabled`. |

**Privés dans `client`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct AnalyticsEventsQueue` | `pub(crate)` | File mpsc + sets de déduplication (`app_used_emitted_keys`, `plugin_used_emitted_keys`). |

**Privés dans `reducer`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct AnalyticsReducer` | `pub(crate)` | État du réducteur : `requests`, `turns`, `connections`, `threads`, `tool_items_started_at_ms`, `pending_reviews`, `item_review_summaries`. |
| `struct ConnectionState` | privé | `app_server_client`, `runtime`. |
| `struct ThreadAnalyticsState` | privé | `connection_id?`, `metadata?`. |
| `struct ThreadMetadataState` | privé | `session_id`, `thread_source?`, `initialization_mode`, `subagent_source?`, `parent_thread_id?`. |
| `struct TurnState` | privé | État accumulé d'un tour pendant la corrélation (config, tokens, completed, diff, steer count, tool counts). |
| `struct TurnToolCounts` | privé | Compteurs par type d'outil (total, shell, file, mcp, dynamic, subagent, web, image). |
| `struct CompletedTurnState` | privé | `status?`, `turn_error?`, `completed_at`, `duration_ms?`. |
| `struct PendingReviewState` | privé | État d'une review en attente de résolution (IDs, subject, trigger, timestamps). |
| `struct ItemReviewSummary` | privé | Résumé des reviews d'un item (comptes Guardian/User, outcome final, flags réseau/permissions). |
| `enum RequestState` | privé | `TurnStart(PendingTurnStartState)`, `TurnSteer(PendingTurnSteerState)`. |
| `struct PendingTurnStartState` / `PendingTurnSteerState` | privé | Données en attente pour corréler requête ↔ réponse TurnStart/TurnSteer. |
| `struct ToolItemKey` | privé | Clé composite `(thread_id, turn_id, item_id)` pour les maps d'items. |
| `struct ToolItemEventInput<'a>` | privé | Agrégat de données pour construire un événement d'item outil. |
| `struct ToolItemOutcome` / `ToolItemContext<'a>` | privé | Outcome et contexte pour `tool_item_base`. |
| `struct CommandActionCounts` / `FileChangeCounts` / `DynamicContentCounts` | privé | Compteurs de sous-actions d'outils. |
| `struct AnalyticsDropSite<'a>` | privé | Contexte pour les logs `warn_missing_analytics_context`. |
| `enum MissingAnalyticsContext` | privé | `ThreadConnection`, `Connection { connection_id }`, `ThreadMetadata`. |

**Privés dans `accepted_lines`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct AcceptedLineFingerprintEventInput` | `pub(crate)` | Données pour construire l'événement `coder_accepted_line_fingerprints`. |

### 4.2 Fonctions et méthodes

**`lib.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `now_unix_seconds() -> u64` | pub | Timestamp Unix en secondes. |
| `now_unix_millis() -> u64` | pub | Timestamp Unix en millisecondes (sature à `u64::MAX`). |
| `serialize_enum_as_string<T: Serialize>(value: &T) -> Option<String>` | `pub(crate)` | Sérialise une variante d'enum en chaîne JSON. |
| `usize_to_u64(value: usize) -> u64` | `pub(crate)` | Conversion sûre (sature à `u64::MAX`). |
| `option_i64_to_u64(value: Option<i64>) -> Option<u64>` | `pub(crate)` | Conversion optionnelle sans panique. |

**`client` — `AnalyticsEventsClient`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `new(auth_manager, base_url, analytics_enabled?) -> Self` | pub | Crée le client ; désactive la file si `analytics_enabled == Some(false)`. |
| `disabled() -> Self` | pub | Client sans file (mode désactivé). |
| `track_initialize(connection_id, params, product_client_id, rpc_transport)` | pub | Enregistre l'initialisation d'une connexion. |
| `track_request(connection_id, request_id, request: &ClientRequest)` | pub | Filtre et enregistre `TurnStart` / `TurnSteer`. |
| `track_response(connection_id, request_id, response: ClientResponsePayload)` | pub | Filtre et enregistre les réponses de thread/turn. |
| `track_error_response(connection_id, request_id, error, error_type?)` | pub | Enregistre une réponse d'erreur JSON-RPC. |
| `track_server_request(connection_id, request: ServerRequest)` | pub | Enregistre une requête serveur (approval). |
| `track_server_response(completed_at_ms, response: ServerResponse)` | pub | Enregistre une réponse serveur. |
| `track_effective_permissions_approval_response(completed_at_ms, request_id, response)` | pub | Enregistre une réponse d'approbation de permissions effectives. |
| `track_server_request_aborted(completed_at_ms, request_id)` | pub | Enregistre l'abandon d'une requête serveur. |
| `track_notification(notification: ServerNotification)` | pub | Filtre et enregistre 7 types de notifications. |
| `track_subagent_thread_started(input: SubAgentThreadStartedInput)` | pub | Enregistre le démarrage d'un thread sous-agent. |
| `track_guardian_review(tracking, result, completed_at_ms)` | pub | Enregistre le résultat d'une revue Guardian. |
| `track_app_mentioned(tracking, mentions: Vec<AppInvocation>)` | pub | Enregistre des mentions d'application. |
| `track_app_used(tracking, app: AppInvocation)` | pub | Enregistre un usage d'application (avec déduplication par turn+connector). |
| `track_hook_run(tracking, hook: HookRunFact)` | pub | Enregistre l'exécution d'un hook. |
| `track_plugin_used(tracking, plugin: PluginTelemetryMetadata)` | pub | Enregistre l'usage d'un plugin (avec déduplication par turn+plugin). |
| `track_skill_invocations(tracking, invocations: Vec<SkillInvocation>)` | pub | Enregistre des invocations de skills (ignoré si liste vide). |
| `track_compaction(event: CoderCompactionEvent)` | pub | Enregistre un événement de compaction. |
| `track_turn_resolved_config(fact: TurnResolvedConfigFact)` | pub | Enregistre la configuration résolue d'un tour. |
| `track_turn_token_usage(fact: TurnTokenUsageFact)` | pub | Enregistre l'usage de tokens d'un tour. |
| `track_turn_coder_error(fact: TurnCodexErrorFact)` | pub | Enregistre une erreur Coder associée à un tour. |
| `track_plugin_installed/uninstalled/enabled/disabled(plugin)` | pub | Enregistre les changements d'état d'un plugin (4 méthodes). |
| `record_fact(input: AnalyticsFact)` | `pub(crate)` | Pousse dans la file via `try_send` (drop silencieux si pleine). |

**`facts` — fonctions libres**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `build_track_events_context(model_slug, thread_id, turn_id) -> TrackEventsContext` | pub | Constructeur de `TrackEventsContext`. |
| `TurnCodexErrorFact::from_coder_err(thread_id, turn_id, error: &CoderErr) -> Self` | pub | Construit un fact d'erreur avec subreason tronquée. |
| `From<&CoderErr> for CoderErrKind` | pub | Mapping exhaustif `CoderErr` → `CoderErrKind`. |
| `From<TurnSteerRequestError> for TurnSteerRejectionReason` | pub | Conversion erreur steer → raison de rejet. |
| `From<InputError> for TurnSteerRejectionReason` | pub | Conversion erreur d'entrée → raison de rejet. |

**`events` — fonctions et méthodes**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `GuardianReviewTrackContext::new(…) -> Self` | pub | Initialise le contexte avec timestamp de départ. |
| `GuardianReviewAnalyticsResult::without_session() -> Self` | pub | Résultat par défaut `FailedClosed` sans session Guardian. |
| `GuardianReviewAnalyticsResult::from_session(…) -> Self` | pub | Résultat partiel depuis les métadonnées de session Guardian. |
| `current_runtime_metadata() -> CoderRuntimeMetadata` | `pub(crate)` | Lit l'OS via `os_info`. |
| `coder_app_metadata(tracking, app) -> CoderAppMetadata` | `pub(crate)` | Construit les métadonnées d'une invocation d'app. |
| `coder_plugin_metadata(plugin) -> CoderPluginMetadata` | `pub(crate)` | Construit les métadonnées d'un plugin. |
| `coder_plugin_used_metadata(tracking, plugin) -> CoderPluginUsedMetadata` | `pub(crate)` | Combine métadonnées plugin + contexte de tour. |
| `coder_hook_run_metadata(tracking, hook) -> CoderHookRunMetadata` | `pub(crate)` | Construit les métadonnées d'un run de hook. |
| `coder_compaction_event_params(input, session_id, …) -> CoderCompactionEventParams` | `pub(crate)` | Construit le payload de compaction. |
| `subagent_thread_started_event_request(input) -> ThreadInitializedEvent` | `pub(crate)` | Construit l'événement d'initialisation d'un thread sous-agent. |
| `subagent_source_name(source: &SubAgentSource) -> String` | `pub(crate)` | Nom de la source de sous-agent (via `kind().to_string()`). |
| `plugin_state_event_type(state: PluginState) -> &'static str` | `pub(crate)` | Mappe `PluginState` vers le nom d'événement (`coder_plugin_installed`…). |
| `TrackEventRequest::should_send_in_isolated_request(&self) -> bool` | `pub(crate)` | Vrai uniquement pour `AcceptedLineFingerprints`. |

**`accepted_lines` — fonctions libres**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `accepted_line_fingerprints_from_unified_diff(unified_diff: &str) -> AcceptedLineFingerprintSummary` | pub | Parse le diff, compte les lignes ajoutées/supprimées, génère les empreintes. |
| `fingerprint_hash(domain: &str, value: &str) -> String` | pub | Hash SHA-1 avec préfixe `"file-line-v1\0{domain}\0{value}"`. |
| `accepted_line_repo_hash_for_cwd(cwd: &Path) -> Option<String>` | `pub (async)` | Récupère les remotes Git, canonicalise et hash l'URL `origin`. |
| `accepted_line_fingerprint_event_requests(input) -> Vec<TrackEventRequest>` | `pub(crate)` | Construit la liste d'événements fingerprint (fingerprints locaux non envoyés). |

**`reducer` — `AnalyticsReducer` (méthodes clés)**

| Signature | Rôle |
|-----------|------|
| `ingest(input: AnalyticsFact, out: &mut Vec<TrackEventRequest>) async` | Dispatch principal vers toutes les méthodes `ingest_*`. |
| `ingest_initialize(…)` | Met en cache `ConnectionState`. |
| `ingest_request(connection_id, request_id, request)` | Met en attente les états `TurnStart` / `TurnSteer`. |
| `ingest_response(connection_id, response, out) async` | Traite Thread{Start,Resume,Fork} et TurnStart/TurnSteer. |
| `ingest_notification(notification, out) async` | Traite 7 types de notifications (TurnStarted, TurnCompleted, TurnDiffUpdated, ItemStarted, ItemCompleted, GuardianReview*). |
| `ingest_server_request(connection_id, request)` | Crée les `PendingReviewState` pour Command/FileChange/Permissions. |
| `ingest_server_response(…) / ingest_server_request_aborted(…)` | Résout les reviews en attente. |
| `maybe_emit_turn_event(turn_id, out) async` | Émet l'événement de tour une fois les 4 conditions remplies (thread_id, num_input_images, resolved_config, completed). |
| `emit_thread_initialized(…)` | Construit et pousse `ThreadInitializedEvent`. |
| `emit_review_event(…)` | Met à jour `item_review_summaries` et pousse `ReviewEvent`. |
| `thread_context_or_warn(drop_site) -> Option<(…)>` | Résout connexion + métadonnées thread avec warning si absent. |
| `skill_id_for_local_skill(repo_url?, repo_root?, skill_path, skill_name) -> String` | pub(crate) — Hash SHA-1 de l'identifiant de skill. |
| `normalize_path_for_skill_id(repo_url?, repo_root?, skill_path) -> String` | pub(crate) — Chemin relatif (repo) ou absolu (user/admin). |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `ANALYTICS_EVENTS_QUEUE_SIZE` | privé | `client` | `256` — taille de la file mpsc. |
| `ANALYTICS_EVENTS_TIMEOUT` | privé | `client` | `Duration::from_secs(10)` — timeout HTTP. |
| `ANALYTICS_EVENT_DEDUPE_MAX_KEYS` | privé | `client` | `4096` — limite du set de déduplication avant flush. |
| `INVALID_REQUEST_SUBREASON_MAX_BYTES` | privé | `facts` | `512` — troncature des subreasons `InvalidRequest`. |
| `INVALID_REQUEST_SUBREASON_TRUNCATION_SUFFIX` | privé | `facts` | `"..."` |

### 4.4 API publique exportée (`pub use`)

Depuis `lib.rs` :

| Réexport | Source |
|----------|--------|
| `accepted_line_fingerprints_from_unified_diff` | `accepted_lines` |
| `fingerprint_hash` | `accepted_lines` |
| `AnalyticsEventsClient` | `client` |
| `AppServerRpcTransport` | `events` |
| `GuardianApprovalRequestSource` | `events` |
| `GuardianReviewAnalyticsResult` | `events` |
| `GuardianReviewDecision` | `events` |
| `GuardianReviewEventParams` | `events` |
| `GuardianReviewFailureReason` | `events` |
| `GuardianReviewSessionKind` | `events` |
| `GuardianReviewTerminalStatus` | `events` |
| `GuardianReviewTrackContext` | `events` |
| `GuardianReviewedAction` | `events` |
| `AcceptedLineFingerprint` | `facts` |
| `AnalyticsJsonRpcError` | `facts` |
| `AppInvocation` | `facts` |
| `CoderCompactionEvent` | `facts` |
| `CoderTurnSteerEvent` | `facts` |
| `CompactionImplementation` | `facts` |
| `CompactionPhase` | `facts` |
| `CompactionReason` | `facts` |
| `CompactionStatus` | `facts` |
| `CompactionStrategy` | `facts` |
| `CompactionTrigger` | `facts` |
| `HookRunFact` | `facts` |
| `InputError` | `facts` |
| `InvocationType` | `facts` |
| `SkillInvocation` | `facts` |
| `SubAgentThreadStartedInput` | `facts` |
| `ThreadInitializationMode` | `facts` |
| `TrackEventsContext` | `facts` |
| `TurnCodexErrorFact` | `facts` |
| `TurnResolvedConfigFact` | `facts` |
| `TurnStatus` | `facts` |
| `TurnSteerRejectionReason` | `facts` |
| `TurnSteerRequestError` | `facts` |
| `TurnSteerResult` | `facts` |
| `TurnTokenUsageFact` | `facts` |
| `build_track_events_context` | `facts` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_analytics"]
        LIB["lib.rs\nnow_unix_seconds · now_unix_millis\nréexports publics"]

        subgraph pub_api["API publique"]
            CLIENT["client.rs\nAnalyticsEventsClient\nAnalyticsEventsQueue\nsend_track_events"]
        end

        subgraph pipeline["Pipeline interne"]
            FACTS["facts.rs\nAnalyticsFact · CustomAnalyticsFact\nTurnResolvedConfigFact · CoderCompactionEvent\nCoderErrKind · PluginState · ..."]
            EVENTS["events.rs\nTrackEventRequest (26 variantes)\nCoderToolItemEventBase\nGuardianReview* · ThreadInitializedEvent\nCoderTurn/Compaction/Review/...EventRequest"]
            REDUCER["reducer.rs\nAnalyticsReducer\n(machine à états async)"]
        end

        subgraph util["Utilitaires"]
            LINES["accepted_lines.rs\naccepted_line_fingerprints_from_unified_diff\nfingerprint_hash · accepted_line_repo_hash_for_cwd"]
        end
    end

    LIB --> CLIENT
    LIB --> FACTS
    LIB --> LINES

    CLIENT -->|"pousse AnalyticsFact"| FACTS
    CLIENT -->|"consomme via"| REDUCER
    REDUCER -->|"lit"| FACTS
    REDUCER -->|"produit"| EVENTS
    REDUCER -->|"appelle"| LINES
    CLIENT -->|"envoie"| EVENTS

    crate -.->|"AuthManager · CoderAuth"| LOGIN["coder-login"]
    crate -.->|"ClientRequest · ServerNotification\nThreadItem · InitializeParams"| ASP["coder-app-server-protocol"]
    crate -.->|"CoderErr · AskForApproval\nTokenUsage · HookEventName"| PROTO["coder-protocol"]
    crate -.->|"PluginTelemetryMetadata"| PLUGIN["coder-plugin"]
    crate -.->|"collect_git_info · get_git_repo_root"| GIT["coder-git-utils"]
    crate -.->|"auth_provider_from_auth"| MODPROV["coder-model-provider"]
    crate -.->|"sha1 · serde_json · os_info · tokio · tracing"| EXTERN["dépendances externes"]
```

## 6. Diagramme de flux (cycle de vie d'un événement de tour)

```mermaid
flowchart TD
    A["Appelant (coder-app-server)"] -->|"track_initialize(connection_id, params, ...)"| B["AnalyticsEventsClient"]
    A -->|"track_request(TurnStart)"| B
    A -->|"track_response(TurnStart)"| B
    A -->|"track_turn_resolved_config(fact)"| B
    A -->|"track_turn_token_usage(fact)"| B
    A -->|"track_notification(TurnStarted)"| B
    A -->|"track_notification(TurnCompleted)"| B

    B -->|"try_send(AnalyticsFact)"| Q["AnalyticsEventsQueue (mpsc 256)"]
    Q -->|"recv() en tâche Tokio"| R["AnalyticsReducer.ingest()"]

    R -->|"ingest_initialize"| CS["ConnectionState cache"]
    R -->|"ingest_request"| RS["RequestState pending"]
    R -->|"ingest_response TurnStart"| TS["TurnState (connection_id, thread_id, num_images)"]
    R -->|"ingest_turn_resolved_config"| TS
    R -->|"ingest_turn_token_usage"| TS
    R -->|"ingest_notification TurnStarted"| TS
    R -->|"ingest_notification TurnCompleted"| TS

    TS -->|"4 conditions remplies ?"| CHECK{"thread_id AND\nnum_input_images AND\nresolved_config AND\ncompleted"}
    CHECK -->|"non"| WAIT["attendre d'autres faits"]
    CHECK -->|"oui"| EMIT["maybe_emit_turn_event → CoderTurnEventRequest"]

    EMIT -->|"diff présent ?"| DIFF{"TurnDiffUpdated\nreçu ?"}
    DIFF -->|"oui"| FP["accepted_line_fingerprint_event_requests"]
    DIFF -->|"non"| SKIP["aucun événement fingerprint"]

    EMIT --> OUT["Vec TrackEventRequest"]
    FP --> OUT

    OUT -->|"send_track_events"| HTTP["POST /coder/analytics-events/events"]
```

## 7. Diagramme de séquence (revue d'approbation utilisateur)

```mermaid
sequenceDiagram
    participant AppServer as "coder-app-server"
    participant Client as "AnalyticsEventsClient"
    participant Queue as "AnalyticsEventsQueue"
    participant Reducer as "AnalyticsReducer"
    participant Backend as "Endpoint analytics"

    AppServer->>Client: track_server_request(CommandExecutionRequestApproval)
    Client->>Queue: try_send(AnalyticsFact::ServerRequest)
    Queue->>Reducer: ingest(ServerRequest)
    Reducer->>Reducer: pending_reviews.insert(request_id, PendingReviewState)

    AppServer->>Client: track_server_response(CommandExecutionRequestApproval { decision })
    Client->>Queue: try_send(AnalyticsFact::ServerResponse)
    Queue->>Reducer: ingest(ServerResponse)
    Reducer->>Reducer: pending_reviews.remove(request_id)
    Reducer->>Reducer: command_execution_review_result(decision)\n→ (ReviewStatus, ReviewResolution)
    Reducer->>Reducer: record_item_review_summary(item_key, ...)\n→ mise à jour ItemReviewSummary
    Reducer->>Reducer: emit_review_event(pending_review, Reviewer::User, ...)
    note right of Reducer: thread_context_or_warn → ConnectionState + ThreadMetadataState
    Reducer-->>Queue: Vec [CoderReviewEventRequest]
    Queue->>Backend: POST /coder/analytics-events/events\n{ events: [coder_review_event] }

    note over AppServer,Backend: Plus tard, lors de ItemCompleted
    AppServer->>Client: track_notification(ItemCompleted)
    Client->>Queue: try_send(AnalyticsFact::Notification)
    Queue->>Reducer: ingest(Notification::ItemCompleted)
    Reducer->>Reducer: tool_item_event(ToolItemEventInput { review_summary: Some(...) })
    note right of Reducer: review_summary enrichit CoderToolItemEventBase\n(review_count, guardian_review_count, final_approval_outcome)
    Reducer-->>Queue: Vec [CoderCommandExecutionEventRequest]
    Queue->>Backend: POST /coder/analytics-events/events\n{ events: [coder_command_execution_event] }
```

## 8. Points d'attention

- **`AnalyticsReducer` est une machine à états à corrélation différée** : les
  événements de tour ne sont émis que lorsque quatre faits distincts ont tous
  été reçus (`thread_id`, `num_input_images`, `resolved_config`, `completed`).
  Si l'un d'eux n'arrive jamais (ex. connexion perdue avant `TurnCompleted`),
  le `TurnState` reste en mémoire indéfiniment — aucun GC de sessions abandonnées
  n'est implémenté.

- **Déduplication `app_used` / `plugin_used`** : les sets de clés sont bornés
  à `ANALYTICS_EVENT_DEDUPE_MAX_KEYS = 4096` puis réinitialisés, ce qui peut
  provoquer des faux positifs (ré-émission) lors d'un flush. Le set est partagé
  via `Arc<Mutex<HashSet>>` car `AnalyticsEventsClient` est `Clone`.

- **`AcceptedLineFingerprints` isolé** : cet événement contient potentiellement
  des données volumineuses et est envoyé dans une requête HTTP dédiée
  (`should_send_in_isolated_request`). Depuis une décision de confidentialité,
  les empreintes de lignes et de chemins sont **calculées localement mais ne
  sont plus envoyées** — seuls les compteurs agrégés (`accepted_added_lines`,
  `accepted_deleted_lines`) et le hash de repo transitent.

- **`CoderReviewEventRequest` est `#[allow(dead_code)]`** : la variante
  `ReviewEvent` existe dans `TrackEventRequest` mais n'est pas encore consommée
  par les clients en aval. La logique de construction est complète côté
  réducteur (Guardian + user reviews).

- **`CoderErrKind` a des variantes platform-conditionnelles** : `LandlockRuleset`
  et `LandlockPathFd` ne sont présentes que sur `target_os = "linux"`, en miroir
  exact de `CoderErr`.

- **Troncature de `InvalidRequest` à 512 octets** : les messages d'erreur
  `InvalidRequest` peuvent contenir des corps de réponse bruts des fournisseurs
  de modèles ; la troncature se fait sur une frontière de caractère UTF-8
  (`floor_char_boundary`) pour ne pas corrompre l'encodage.

- **Normalisation du mode hook `Running` → `Failed`** : si `analytics_hook_status`
  reçoit un statut `Running` (inattendu en fin de run), il le normalise en
  `Failed` de façon défensive.

- **`sandbox_policy_mode` simplifie la politique FS** : la fonction mappe
  `PermissionProfile` vers quatre modes stricts (`full_access`, `external_sandbox`,
  `read_only`, `workspace_write`) pour la télémétrie, perdant la granularité
  fine de `FileSystemSandboxPolicy`.

- **Timeout HTTP de 10 s** : `ANALYTICS_EVENTS_TIMEOUT` est appliqué par
  requête via `reqwest`. Les erreurs (status ou réseau) sont loguées en
  `warn` mais jamais retournées ni retenté.
