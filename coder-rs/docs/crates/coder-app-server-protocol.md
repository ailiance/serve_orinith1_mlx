# coder-app-server-protocol

> Contrat « câble » (wire protocol) JSON-RPC entre l'app-server Coder et ses
> clients (VS Code, Desktop, CLI). Définit les enums `ClientRequest`,
> `ClientResponse`, `ServerRequest`, `ServerResponse`, `ServerNotification`,
> `ClientNotification`, tous les types `params`/`response` versionnés (v1 legacy,
> v2 courant), le gating des APIs expérimentales, et la génération de bindings
> TypeScript + JSON Schema à partir des types Rust.

| | |
|---|---|
| **Couche** | 5 |
| **Type** | lib (+ 2 binaires : `export`, `write_schema_fixtures`) |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-app-server-protocol` est la **frontière de sérialisation** de l'app-server.
Là où `coder-protocol` décrit le protocole interne SQ/EQ agent ↔ session, cette
crate décrit le **protocole JSON-RPC externe** parlé par l'app-server avec ses
clients GUI. Elle :

- **Définit les quatre familles de messages JSON-RPC** via des macros déclaratives
  (`client_request_definitions!`, `server_request_definitions!`,
  `server_notification_definitions!`, `client_notification_definitions!`) qui
  génèrent les enums `ClientRequest` / `ClientResponse` / `ServerRequest` /
  `ServerResponse` / `ServerNotification` / `ClientNotification`, leurs payloads,
  et les fonctions d'export.
- **Versionne l'API** : `v1` (méthodes dépréciées, `getConversationSummary`,
  `gitDiffToRemote`, `getAuthStatus`, approbations legacy) et `v2` (toute l'API
  courante : threads, turns, items, fs, process, plugins/skills, mcp, comptes,
  realtime, remote-control, permissions, config…).
- **Mappe les événements core en notifications client** (`event_mapping`,
  `item_builders`) et **reconstruit l'historique** d'un thread à partir des
  rollouts (`thread_history::ThreadHistoryBuilder`).
- **Pilote le gating expérimental** : le trait [`ExperimentalApi`] + le derive
  `coder_experimental_api_macros::ExperimentalApi` permettent de marquer méthodes
  et champs comme expérimentaux et de les filtrer du schéma public.
- **Génère les artefacts de types** : `export.rs` produit les `.ts` (via `ts-rs`)
  et les JSON Schemas (via `schemars`) ; `schema_fixtures.rs` vendorise des
  fixtures de schémas vérifiées en CI.

**Ce que la crate ne fait PAS** :

- Elle n'implémente **aucune logique serveur** (transport, routage, exécution) :
  c'est le rôle de `coder-app-server`, `coder-app-server-transport`, etc.
- Elle ne fait **pas d'I/O réseau** ; le seul I/O est l'écriture de fichiers
  générés (`.ts` / `.json`) par les fonctions d'export et les binaires.
- Elle ne redéfinit pas les types métier déjà fournis par `coder-protocol` :
  elle les **ré-emballe** en types v2 camelCase adaptés au câble (via le macro
  `v2_enum_from_core!` et des conversions `to_core`/`into_core`/`From`).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-protocol` — types core mappés (events, `SandboxPolicy`,
    `ParsedCommand`, `FileChange`, `ThreadId`, `ReviewDecision`, hooks, mcp…).
  - `coder-experimental-api-macros` — derive `ExperimentalApi`.
  - `coder-shell-command` — `parse_command`, `shlex_join` (item_builders).
  - `coder-utils-absolute-path` — `AbsolutePathBuf` dans de nombreux params.
  - `coder-utils-cargo-bin` (dev) — localisation de binaires pour les tests.
- **Dépendances externes notables** :
  - `serde`, `serde_json`, `serde_with` — sérialisation, `double_option`.
  - `schemars` — génération de JSON Schema (`JsonSchema`).
  - `ts-rs` — génération de bindings TypeScript (`TS`, `TypeVisitor`).
  - `rmcp` — types MCP (`base64`, `macros`, `schemars`, `server`).
  - `clap` — parsing CLI des deux binaires.
  - `inventory` — collecte globale des `ExperimentalField`.
  - `strum_macros` — `Display` sur les enums de notification.
  - `thiserror`, `anyhow` — erreurs.
  - `uuid` (v7, serde), `tracing`.
- **Crates dépendantes** (fournies) :
  `coder-analytics`, `coder-app-server`, `coder-app-server-client`,
  `coder-app-server-daemon`, `coder-app-server-test-client`,
  `coder-app-server-transport`, `coder-cli`, `coder-config`, `coder-connectors`,
  `coder-core`, `coder-core-api`, `coder-core-plugins`, `coder-core-skills`,
  `coder-exec`, `coder-exec-server`, `coder-external-agent-sessions`,
  `coder-login`, `coder-model-provider-info`, `coder-models-manager`,
  `coder-otel`, `coder-tools`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade : déclare les modules privés (`experimental_api`, `export`, `jsonrpc_lite`, `protocol`, `schema_fixtures`) et réexporte l'API publique à plat. |
| `experimental_api` | privé (`pub use *`) | Trait [`ExperimentalApi`], [`ExperimentalField`], collecte `inventory`, helpers `experimental_fields` / `experimental_required_message`. |
| `jsonrpc_lite` | privé (`pub use *`) | Enveloppe JSON-RPC « allégée » (pas de champ `"jsonrpc": "2.0"`) : `RequestId`, `JSONRPCMessage`, `JSONRPCRequest/Notification/Response/Error`. |
| `export` | privé (sauf fns réexportées) | Génération TS + JSON Schema, filtrage expérimental, génération d'index, headers générés. |
| `schema_fixtures` | privé (sauf fns réexportées) | Lecture/écriture/vérification des fixtures de schémas vendorisées (`schema/typescript`, `schema/json`). |
| `protocol` | privé | Conteneur des sous-modules protocole. |
| `protocol::common` | **pub** | Cœur : les 4 macros de définition + leurs invocations → `ClientRequest`, `ClientResponse(Payload)`, `ServerRequest(Payload)`, `ServerResponse`, `ServerNotification`, `ClientNotification`, `AuthMode`, `ClientRequestSerializationScope`, types Fuzzy*, constantes `EXPERIMENTAL_*`. |
| `protocol::v1` | **pub** | Types des méthodes dépréviées (initialize, conversation summary, git diff, auth status, approbations legacy). |
| `protocol::v2` | **pub** | Toute l'API courante, éclatée en 24 sous-modules (voir §3.1). |
| `protocol::event_mapping` | **pub** | `item_event_to_server_notification` : projette un `EventMsg` core en `ServerNotification` v2. |
| `protocol::item_builders` | **pub** | Constructeurs de `ThreadItem` synthétiques (approbations, history rebuild, guardian). |
| `protocol::thread_history` | **pub** | `ThreadHistoryBuilder` : reconstruit des `Turn` depuis les `RolloutItem`. |
| `protocol::mappers` | privé | `From<v1::ExecOneOffCommandParams> for v2::CommandExecParams` (pont v1→v2). |
| `protocol::serde_helpers` | privé | `deserialize_empty_path_as_none`, (de)serialize `double_option`. |
| `bin/export.rs` | bin | CLI `export` → `generate_ts_with_options` + `generate_json_with_experimental`. |
| `bin/write_schema_fixtures.rs` | bin | CLI → `write_schema_fixtures_with_options`. |
| `*_tests`, `tests/` | privé / intégration | `common_tests`, `v2::tests`, `v2::remote_control_tests`, `tests/schema_fixtures.rs`. |

### 3.1 Sous-modules de `protocol::v2` (tous `mod` privés, `pub use *`)

| Sous-module | Domaine |
|-------------|---------|
| `shared` | Macro `v2_enum_from_core!`, enums partagés (`AskForApproval`, `SandboxMode`, `ApprovalsReviewer`, `NonSteerableTurnKind`, `CoderErrorInfo`). |
| `account` | Comptes, login, rate-limits, crédits, sessions multi-compte. |
| `thread` | Cycle de vie de thread (start/resume/fork/archive/list/read…) + notifications. |
| `thread_data` | Modèles de données : `Thread`, `Turn`, `TurnError`, `SessionSource`. |
| `turn` | Démarrage/pilotage de turn, `UserInput`, plan, diff. |
| `item` | `ThreadItem` (11+ variantes), guardian review, approbations d'item, deltas. |
| `command_exec` | `command/exec` sandboxé : params, write/terminate/resize, output delta. |
| `process` | `process/spawn` non sandboxé : spawn/kill/stdin/resize, output/exit. |
| `fs` | Système de fichiers distant : read/write/mkdir/copy/remove/watch. |
| `mcp` | Serveurs MCP : statut, ressources, appels d'outils, schémas d'élicitation. |
| `model` | Listing de modèles, capacités provider, rerouting, vérification. |
| `config` | Lecture/écriture de config en couches, requirements, import config externe. |
| `plugin` | Plugins, skills, hooks, marketplace, partage de plugins. |
| `permissions` | Profils de permission, politique sandbox v2, amendements exec/réseau. |
| `hook` | Métadonnées et exécution de hooks (miroir des enums core). |
| `review` | `review/start`, cibles et delivery de revue. |
| `realtime` | Conversation temps-réel (audio/texte, transport WebRTC/WS). |
| `remote_control` | Pilotage à distance : pairing, clients, statut. |
| `apps` | Listing d'apps connectées (branding, métadonnées, reviews). |
| `collaboration_mode` | Presets de mode de collaboration. |
| `environment` | Ajout d'environnements d'exécution distants. |
| `experimental_feature` | Listing/activation de fonctionnalités expérimentales. |
| `feedback` | Upload de feedback. |
| `notification` | Notifications génériques (error/warning/guardian/deprecation). |
| `attestation` | `attestation/generate` (x-oai-attestation). |
| `windows_sandbox` | Setup et readiness du sandbox Windows. |

## 4. Inventaire complet (pub + privé)

> Volumétrie : ~600 items `pub` (≈465 structs, ≈133 enums, 1 trait, ≈84 fns,
> 10 macros). L'écrasante majorité sont des **DTO** `params`/`response`/
> `*Notification` triviaux (champs publics + dérive `Serialize/Deserialize/
> JsonSchema/TS`). Cette section liste **l'API structurante** et **tous les types
> par module** ; les DTO sont énumérés par module dans les tables §4.5.

### 4.1 Trait, macros et types pivots

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `trait ExperimentalApi` | **pub** | `experimental_api` | Signale si une valeur utilise une API expérimentale (`experimental_reason() -> Option<&'static str>`). Impl générique pour `Option`/`Vec`/`HashMap`/`BTreeMap`. |
| `struct ExperimentalField` | **pub** | `experimental_api` | Champ expérimental enregistré (`type_name`, `field_name`, `reason`), collecté via `inventory::collect!`. |
| `enum ClientRequest` | **pub** (généré) | `common` | ~90 variantes : toutes les requêtes client→serveur. Tag serde `method`, chaque variante porte `request_id` + `params`. |
| `enum ClientResponse` | **pub** (généré) | `common` | Réponse typée serveur→client (miroir de `ClientRequest`). |
| `enum ClientResponsePayload` | **pub** (généré) | `common` | Payload de réponse sans `request_id` + variante `InterruptConversation`. |
| `enum ServerRequest` | **pub** (généré) | `common` | Requêtes serveur→client (approbations, élicitations, dynamic tool call, attestation…). |
| `enum ServerResponse` | **pub** (généré) | `common` | Réponses client→serveur (miroir). |
| `enum ServerRequestPayload` | **pub** (généré) | `common` | Payload de `ServerRequest` sans id (`request_with_id`). |
| `enum ServerNotification` | **pub** (généré) | `common` | ~70 variantes : notifications serveur→client (threads, items, turns, deltas, realtime…). Dérive `Display` + `ExperimentalApi`. |
| `enum ClientNotification` | **pub** (généré) | `common` | Notifications client→serveur (`Initialized`). |
| `enum ClientRequestSerializationScope` | **pub** | `common` | Clé de sérialisation/ordonnancement d'une requête : `Global`, `GlobalSharedRead`, `Thread`, `ThreadPath`, `CommandExecProcess`, `Process`, `FuzzyFileSearchSession`, `FsWatch`, `McpOauth`. |
| `enum AuthMode` | **pub** | `common` | `ApiKey`, `Chatgpt`, `ChatgptAuthTokens`, `AgentIdentity`. |
| `enum RequestId` | **pub** | `jsonrpc_lite` | `String(String)` \| `Integer(i64)` (untagged). |
| `enum JSONRPCMessage` | **pub** | `jsonrpc_lite` | `Request` \| `Notification` \| `Response` \| `Error` (untagged). |
| `struct JSONRPCRequest / Notification / Response / Error / ErrorError` | **pub** | `jsonrpc_lite` | Enveloppes JSON-RPC allégées (sans champ `jsonrpc`). |
| `type Result` | **pub** | `jsonrpc_lite` | Alias `serde_json::Value` (résultat JSON-RPC brut). |

**Macros déclaratives** (toutes `macro_rules!`, locales à `common.rs`, non exportées) :

| Macro | Rôle |
|-------|------|
| `client_request_definitions!` | Génère `ClientRequest`/`ClientResponse`/`ClientResponsePayload`, leurs impls (`id`, `method`, `serialization_scope`, conversions JSON-RPC), l'impl `ExperimentalApi`, les constantes `EXPERIMENTAL_CLIENT_*` et les exporteurs TS/JSON. |
| `server_request_definitions!` | Génère `ServerRequest`/`ServerResponse`/`ServerRequestPayload` + exporteurs. |
| `server_notification_definitions!` | Génère `ServerNotification` (+ `Display`, `ExperimentalApi`, `TryFrom<JSONRPCNotification>`) + exporteur de schémas. |
| `client_notification_definitions!` | Génère `ClientNotification` + exporteur. |
| `client_response_payload_from_impl!` | Génère `From<$response> for ClientResponsePayload` (sauf si `manual`). |
| `experimental_reason_expr!` | Choisit la raison expérimentale d'une variante (gate méthode vs `inspect_params`). |
| `experimental_method_entry!` / `experimental_type_entry!` | Remplissent les tables `EXPERIMENTAL_CLIENT_METHODS` / `*_PARAM_TYPES` / `*_RESPONSE_TYPES`. |
| `serialization_scope_expr!` | Traduit la directive `serialization: …` d'une variante en `ClientRequestSerializationScope`. |
| `v2_enum_from_core!` | (`shared.rs`) Déclare un enum v2 camelCase miroir d'un enum core + `to_core`/`From`. |

### 4.2 Fonctions publiques (hors méthodes des DTO)

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `experimental_fields() -> Vec<&'static ExperimentalField>` | **pub** | `experimental_api` | Tous les champs expérimentaux enregistrés (via `inventory`). |
| `experimental_required_message(reason: &str) -> String` | **pub** | `experimental_api` | Message d'erreur cohérent « … requires experimentalApi capability ». |
| `item_event_to_server_notification(msg, thread_id, turn_id) -> ServerNotification` | **pub** | `event_mapping` | Projection 1-pour-1 stateless d'un `EventMsg` core en notification v2. |
| `build_turns_from_rollout_items(items: &[RolloutItem]) -> Vec<Turn>` | **pub** | `thread_history` | Reconstruit les turns d'un thread depuis les items de rollout. |
| `build_file_change_approval_request_item / _begin_item / _end_item` | **pub** | `item_builders` | Construisent un `ThreadItem::FileChange` depuis les events patch. |
| `build_command_execution_approval_request_item / _begin_item / _end_item` | **pub** | `item_builders` | Construisent un `ThreadItem::CommandExecution`. |
| `build_item_from_guardian_event(assessment, status) -> Option<ThreadItem>` | **pub** | `item_builders` | Item synthétique depuis une évaluation guardian (command/execve). |
| `guardian_auto_approval_review_notification(...) -> ServerNotification` | **pub** | `item_builders` | Notification started/completed de revue d'auto-approbation. |
| `convert_patch_changes(changes) -> Vec<FileUpdateChange>` | **pub** | `item_builders` | Convertit une map de `FileChange` core en `FileUpdateChange` v2 triés. |
| `generate_types / generate_ts / generate_ts_with_options` | **pub** | `export` | Génère les bindings TS (+ JSON pour `generate_types`). |
| `generate_json / generate_json_with_experimental / generate_internal_json_schema` | **pub** | `export` | Génère les JSON Schemas (public / + expérimental / internal). |
| `read_schema_fixture_tree / _subtree` | **pub** | `schema_fixtures` | Relit les fixtures vendorisées (TS+JSON). |
| `write_schema_fixtures / _with_options` | **pub** | `schema_fixtures` | Régénère les fixtures sur disque. |
| `generate_typescript_schema_fixture_subtree_for_tests` | **pub** `#[doc(hidden)]` | `schema_fixtures` | Sous-arbre TS pour les tests. |
| `experimental_method_entry`-générées : `export_client_responses`, `export_client_response_schemas`, `export_client_param_schemas`, `export_server_responses`, `export_server_response_schemas`, `export_server_param_schemas`, `export_server_notification_schemas`, `export_client_notification_schemas` | **pub** (générées par macros) | `common` | Exporteurs TS/JSON par famille de message. |
| + fonctions privées de `export.rs` | privé/`pub(crate)` | `export` | `filter_experimental_ts_tree`, `write_json_schema`, `trim_trailing_line_whitespace`, `generate_index_ts_tree` + ~30 helpers (normalisation de schémas, ordonnancement, déduplication, exécution de Prettier). |

**Méthodes notables des DTO** (impl sur types v2) :

| Méthode | Type | Rôle |
|---------|------|------|
| `ClientRequest::{id, method, serialization_scope}` | `ClientRequest` | Accès id, méthode wire, scope de sérialisation. |
| `ClientResponse::{id, method, into_jsonrpc_parts}` | `ClientResponse` | Conversion vers parties JSON-RPC. |
| `ClientResponsePayload::{into_jsonrpc_parts_and_payload, into_client_response, into_jsonrpc_parts, to_jsonrpc_parts}` | `ClientResponsePayload` | Encodage de réponse + variante interrupt. |
| `ServerRequest::{id, response_from_result}`, `ServerResponse::{id, method}`, `ServerRequestPayload::request_with_id` | server types | Symétrique côté serveur. |
| `ServerNotification::to_params`, `TryFrom<JSONRPCNotification>` | `ServerNotification` | (Dé)sérialisation des params. |
| `*::to_core` / `*::into_core` | enums v2 + `SandboxPolicy`, `UserInput`, `ParsedCommand`, `ExecPolicyAmendment`, `NetworkPolicyAmendment`, `McpServerElicitationAction`… | Reconvertissent un type v2 câble vers le type core (`coder-protocol`). |
| `CommandAction::from_core_with_cwd`, `ParsedCommand`-like `into_core` | `item` | Pont core↔v2 pour les commandes parsées. |
| `CommandExecutionRequestApprovalParams::strip_experimental_fields` | `item` | Retire les champs expérimentaux avant envoi à un client non opt-in. |
| `ConfigLayerSource::precedence -> i16`, `ForcedChatgptWorkspaceIds::into_vec` | `config` | Helpers de config. |
| `ThreadHistoryBuilder::{new, reset, finish, handle_event, handle_rollout_item, active_turn_*, has_active_turn}` | `thread_history` | API incrémentale de reconstruction d'historique. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `JSONRPC_VERSION` | **pub** `const &str` | `jsonrpc_lite` | `"2.0"` (déclaré mais non émis sur le câble). |
| `EXPERIMENTAL_CLIENT_METHODS` | `pub(crate)` `const &[&str]` | `common` | Noms wire des méthodes client expérimentales. |
| `EXPERIMENTAL_CLIENT_METHOD_PARAM_TYPES` | `pub(crate)` `const &[&str]` | `common` | Types de params expérimentaux (stringifiés). |
| `EXPERIMENTAL_CLIENT_METHOD_RESPONSE_TYPES` | `pub(crate)` `const &[&str]` | `common` | Types de response expérimentaux. |
| `GENERATED_TS_HEADER` | `pub(crate)` `const &str` | `export` | En-tête « GENERATED CODE! DO NOT MODIFY BY HAND! ». |
| `IGNORED_DEFINITIONS`, `JSON_V1_ALLOWLIST`, `EXPERIMENTAL_CLIENT_METHOD_DEPENDENCY_TYPES`, `SPECIAL_DEFINITIONS`, `FLAT_V2_SHARED_DEFINITIONS`, `V1_CLIENT_REQUEST_METHODS`, `EXCLUDED_SERVER_NOTIFICATION_METHODS_FOR_JSON` | privé `const &[&str]` | `export` | Listes de pilotage de la génération (allowlist v1, types spéciaux, exclusions JSON…). |
| `default_enabled() -> bool` | `pub(super)` `const fn` | `v2::shared` | Valeur par défaut `true` pour les champs `serde(default)`. |

### 4.4 API publique exportée (`pub use`)

Depuis `lib.rs` :

| Réexport | Source |
|----------|--------|
| `experimental_api::*` | `ExperimentalApi`, `ExperimentalField`, `experimental_fields`, `experimental_required_message`. |
| `jsonrpc_lite::*` | `RequestId`, `JSONRPCMessage`, `JSONRPC*`, `Result`, `JSONRPC_VERSION`. |
| `protocol::common::*` | `ClientRequest`, `ClientResponse(Payload)`, `ServerRequest(Payload)`, `ServerResponse`, `ServerNotification`, `ClientNotification`, `AuthMode`, `ClientRequestSerializationScope`, `Fuzzy*`, exporteurs. |
| `protocol::event_mapping::*` | `item_event_to_server_notification`. |
| `protocol::item_builders::*` | tous les `build_*`, `convert_patch_changes`, `guardian_auto_approval_review_notification`. |
| `protocol::thread_history::*` | `ThreadHistoryBuilder`, `build_turns_from_rollout_items`. |
| `protocol::v1::{…}` (sélectif) | `InitializeParams/Response/Capabilities`, `ClientInfo`, `ApplyPatchApproval*`, `ExecCommandApproval*`, `GetAuthStatus*`, `GetConversationSummary*`, `GitDiffToRemote*`, `GitSha`, `ConversationSummary`, `ConversationGitInfo`, `InterruptConversationResponse`, `LoginApiKeyParams`, `SandboxSettings`, `Tools`, `UserSavedConfig`. |
| `protocol::v2::*` | **tous** les types des 25 sous-modules v2 (voir §4.5). |
| `export::{generate_*, GenerateTsOptions}` | fonctions et options de génération. |
| `schema_fixtures::{read_*, write_*, SchemaFixtureOptions, generate_typescript_schema_fixture_subtree_for_tests}` | fixtures. |

### 4.5 Types par sous-module v2 (inventaire exhaustif)

> Tous ces types sont `pub`, dérivent `Serialize/Deserialize/Debug/Clone` (+
> `JsonSchema`, `TS`), et sont réexportés via `pub use v2::*`. Les enums marqués
> *(from core)* sont générés par `v2_enum_from_core!`.

- **`shared`** : `NonSteerableTurnKind`, `CoderErrorInfo`, `AskForApproval`, `ApprovalsReviewer`, `SandboxMode`.
- **`account`** : `Account`, `LoginAccountParams`, `LoginAccountResponse`, `CancelLoginAccountParams`, `CancelLoginAccountStatus`, `CancelLoginAccountResponse`, `AccountSessionsAddParams`, `AccountSessionsListParams`, `AccountSessionsLogoutParams`, `AccountSessionsSwitchParams`, `AccountSessionsResponse`, `AccountSession`, `AccountSessionWorkspace`, `AccountSessionWorkspaceKind`, `LogoutAccountResponse`, `ChatgptAuthTokensRefreshReason`, `ChatgptAuthTokensRefreshParams`, `ChatgptAuthTokensRefreshResponse`, `GetAccountRateLimitsResponse`, `SendAddCreditsNudgeEmailParams`, `AddCreditsNudgeCreditType`, `SendAddCreditsNudgeEmailResponse`, `AddCreditsNudgeEmailStatus`, `GetAccountParams`, `GetAccountResponse`, `AccountUpdatedNotification`, `AccountRateLimitsUpdatedNotification`, `RateLimitSnapshot`, `RateLimitReachedType`, `RateLimitWindow`, `CreditsSnapshot`, `SpendControlLimitSnapshot`, `AccountLoginCompletedNotification`.
- **`thread`** : `ThreadStartSource`, `DynamicToolSpec`, `ThreadStartParams/Response`, `MockExperimentalMethodParams/Response`, `ThreadSettingsUpdateParams/Response`, `ThreadSettings`, `ThreadSettingsUpdatedNotification`, `ThreadResumeParams/Response`, `ThreadResumeInitialTurnsPageParams`, `TurnsPage`, `ThreadForkParams/Response`, `ThreadArchiveParams/Response`, `ThreadUnsubscribeParams/Response`, `ThreadUnsubscribeStatus`, `ThreadIncrementElicitationParams/Response`, `ThreadDecrementElicitationParams/Response`, `ThreadSetNameParams/Response`, `ThreadUnarchiveParams/Response`, `ThreadGoalStatus`*(from core)*, `ThreadGoal`, `ThreadGoalSet/Get/ClearParams/Response`, `ThreadMetadataUpdateParams/Response`, `ThreadMetadataGitInfoUpdateParams`, `ThreadMemoryMode`, `ThreadMemoryModeSetParams/Response`, `MemoryResetResponse`, `ThreadCompactStartParams/Response`, `ThreadShellCommandParams/Response`, `ThreadApproveGuardianDeniedActionParams/Response`, `ThreadBackgroundTerminalsCleanParams/Response`, `ThreadRollbackParams/Response`, `ThreadListParams/Response`, `ThreadSearchParams/Result/Response`, `ThreadListCwdFilter`, `ThreadSourceKind`, `ThreadSortKey`, `SortDirection`, `ThreadLoadedListParams/Response`, `ThreadStatus`, `ThreadActiveFlag`, `ThreadReadParams/Response`, `ThreadInjectItemsParams/Response`, `ThreadTurnsListParams/Response`, `ThreadTurnsItemsListParams/Response`, `ThreadTokenUsageUpdatedNotification`, `ThreadTokenUsage`, `TokenUsageBreakdown`, et les notifications `Thread{Started,StatusChanged,Archived,Unarchived,Closed,NameUpdated,GoalUpdated,GoalCleared}Notification`, `ContextCompactedNotification`.
- **`thread_data`** : `SessionSource`, `ThreadSource`, `GitInfo`, `Thread`, `Turn`, `TurnItemsView`, `TurnError`.
- **`turn`** : `TurnStatus`, `TurnEnvironmentParams`, `AdditionalContextKind`, `AdditionalContextEntry`, `TurnStartParams/Response`, `TurnSteerParams/Response`, `TurnInterruptParams/Response`, `ByteRange`, `TextElement`, `UserInput`, `TurnStartedNotification`, `Usage`, `TurnCompletedNotification`, `TurnDiffUpdatedNotification`, `TurnPlanUpdatedNotification`, `TurnPlanStep`, `TurnPlanStepStatus`.
- **`item`** : `CommandExecutionApprovalDecision`, `FileChangeApprovalDecision`, `CommandAction`, `MemoryCitation`, `MemoryCitationEntry`, `ThreadItem` (UserMessage, HookPrompt, AgentMessage, Plan, Reasoning, WebSearch, ImageView/Generation, FileChange, CommandExecution, McpToolCall, DynamicToolCall, CollabAgentToolCall, ContextCompaction…), `HookPromptFragment`, `GuardianApprovalReviewStatus`, `AutoReviewDecisionSource`, `GuardianRiskLevel`, `GuardianUserAuthorization`, `GuardianApprovalReview`, `GuardianCommandSource`, `Guardian{Command,Execve,ApplyPatch,NetworkAccess,McpToolCall,RequestPermissions}ReviewAction`, `GuardianApprovalReviewAction`, `WebSearchAction`, `CommandExecutionStatus`, `CommandExecutionSource`*(from core)*, `CollabAgentTool`, `FileUpdateChange`, `PatchChangeKind`, `PatchApplyStatus`, `McpToolCallStatus`, `DynamicToolCallStatus`, `CollabAgentToolCallStatus`, `CollabAgentStatus`, `CollabAgentState`, + toutes les `*Notification` d'item (`ItemStarted`, `ItemCompleted`, `ItemGuardianApprovalReview{Started,Completed}`, `RawResponseItemCompleted`, `AgentMessageDelta`, `PlanDelta`, `Reasoning*Delta`, `TerminalInteraction`, `CommandExecutionOutputDelta`, `FileChange{OutputDelta,PatchUpdated}`), `CommandExecutionRequestApprovalParams/Response`, `FileChangeRequestApprovalParams/Response`, `DynamicToolCallParams/Response`, `DynamicToolCallOutputContentItem`, `ToolRequestUserInput{Option,Question,Params,Answer,Response}`.
- **`command_exec`** : `CommandExecTerminalSize`, `CommandExecParams/Response`, `CommandExecWriteParams/Response`, `CommandExecTerminateParams/Response`, `CommandExecResizeParams/Response`, `CommandExecOutputStream`, `CommandExecOutputDeltaNotification`.
- **`process`** : `ProcessTerminalSize`, `ProcessSpawnParams/Response`, `ProcessWriteStdinParams/Response`, `ProcessKillParams/Response`, `ProcessResizePtyParams/Response`, `ProcessOutputStream`, `ProcessOutputDeltaNotification`, `ProcessExitedNotification`.
- **`fs`** : `FsReadFile/WriteFile/CreateDirectory/GetMetadata/ReadDirectory/Remove/Copy/Watch/UnwatchParams/Response`, `FsReadDirectoryEntry`, `FsChangedNotification`.
- **`mcp`** : `McpAuthStatus`*(from core)*, `ListMcpServerStatusParams/Response`, `McpServerStatusDetail`, `McpServerStatus`, `McpResourceReadParams/Response`, `McpServerToolCallParams/Response`, `McpToolCallResult`, `McpToolCallError`, `McpServerRefreshParams/Response`, `McpServerOauthLoginParams/Response`, `McpToolCallProgressNotification`, `McpServerOauthLoginCompletedNotification`, `McpServerStartupState`, `McpServerStatusUpdatedNotification`, `McpServerElicitationAction`, `McpServerElicitationRequestParams/Response`, `McpServerElicitationRequest`, et toute la famille de schémas d'élicitation `McpElicitation*` (Schema/ObjectType/PrimitiveSchema/String/Number/Boolean/Enum/Array, single/multi-select titled/untitled, const option…).
- **`model`** : `ModelRerouteReason`*(from core)*, `ModelVerification`*(from core)*, `ModelProviderCapabilitiesReadParams/Response`, `ModelListParams/Response`, `ModelAvailabilityNux`, `ModelServiceTier`, `Model`, `ModelUpgradeInfo`, `ReasoningEffortOption`, `ModelReroutedNotification`, `ModelVerificationNotification`.
- **`config`** : `ConfigLayerSource`, `SandboxWorkspaceWrite`, `ToolsV2`, `AnalyticsConfig`, `AppToolApproval`, `AppsDefaultConfig`, `AppToolConfig`, `AppToolsConfig`, `AppConfig`, `AppsConfig`, `ForcedChatgptWorkspaceIds`, `Config`, `ConfigLayerMetadata`, `ConfigLayer`, `MergeStrategy`, `WriteStatus`, `OverriddenMetadata`, `ConfigWriteResponse`, `ConfigWriteErrorCode`, `ConfigReadParams/Response`, `ConfigRequirements`, `ComputerUseRequirements`, `ManagedHooksRequirements`, `ConfiguredHookMatcherGroup`, `ConfiguredHookHandler`, `NetworkRequirements`, `NetworkDomainPermission`, `NetworkUnixSocketPermission`, `ResidencyRequirement`, `ConfigRequirementsReadResponse`, `ExternalAgentConfigMigrationItemType`, `PluginsMigration`, `SessionMigration`, `McpServerMigration`, `HookMigration`, `SubagentMigration`, `CommandMigration`, `MigrationDetails`, `ExternalAgentConfigMigrationItem`, `ExternalAgentConfigDetectParams/Response`, `ExternalAgentConfigImportParams/Response`, `ExternalAgentConfigImportCompletedNotification`, `ConfigValueWriteParams`, `ConfigBatchWriteParams`, `ConfigEdit`, `TextPosition`, `TextRange`, `ConfigWarningNotification`.
- **`plugin`** : `SkillsListParams/Response`, `SkillsExtraRootsSetParams/Response`, `HooksListParams/Response`, `Marketplace{Add,Remove,Upgrade}Params/Response`, `MarketplaceUpgradeErrorInfo`, `PluginListParams/Response`, `PluginInstalledParams/Response`, `PluginListMarketplaceKind`, `MarketplaceLoadErrorInfo`, `PluginReadParams/Response`, `PluginSkillReadParams/Response`, `PluginShare{Save,UpdateTargets,List,Checkout,Delete}Params/Response`, `PluginShareListItem`, `PluginShareDiscoverability`, `PluginShareUpdateDiscoverability`, `PluginSharePrincipalType`, `PluginShareTarget`, `PluginSharePrincipal`, `PluginShareTargetRole`, `PluginSharePrincipalRole`, `SkillScope`, `SkillMetadata`, `SkillInterface`, `SkillDependencies`, `SkillToolDependency`, `SkillErrorInfo`, `SkillsListEntry`, `HooksListEntry`, `HookMetadata`, `HookErrorInfo`, `PluginMarketplaceEntry`, `MarketplaceInterface`, `PluginInstallPolicy`, `PluginAuthPolicy`, `PluginAvailability`, `PluginSummary`, `PluginShareContext`, `PluginDetail`, `PluginHookSummary`, `SkillSummary`, `PluginInterface`, `PluginSource`, `SkillsConfigWriteParams/Response`, `PluginInstallParams/Response`, `PluginUninstallParams/Response`, `SkillsChangedNotification`.
- **`permissions`** : `NetworkApprovalProtocol`*(from core)*, `NetworkApprovalContext`, `AdditionalFileSystemPermissions`, `AdditionalNetworkPermissions`, `RequestPermissionProfile`, `FileSystemAccessMode`*(from core)*, `FileSystemSpecialPath`, `FileSystemPath`, `FileSystemSandboxEntry`, `PermissionProfileListParams/Response`, `PermissionProfileSummary`, `ActivePermissionProfile`, `AdditionalPermissionProfile`, `GrantedPermissionProfile`, `NetworkAccess`, `SandboxPolicy`, `ExecPolicyAmendment`, `NetworkPolicyRuleAction`*(from core)*, `NetworkPolicyAmendment`, `PermissionsRequestApprovalParams/Response`, `PermissionGrantScope`*(from core)*.
- **`hook`** : `HookEventName`, `HookHandlerType`, `HookExecutionMode`, `HookScope`, `HookSource`, `HookTrustStatus`, `HookRunStatus`, `HookOutputEntryKind` (tous *(from core)*), `HookOutputEntry`, `HookRunSummary`, `HookStartedNotification`, `HookCompletedNotification`.
- **`review`** : `ReviewDelivery`*(from core)*, `ReviewStartParams/Response`, `ReviewTarget`.
- **`realtime`** : `ThreadRealtimeAudioChunk`, `ThreadRealtimeStartParams/Response`, `ThreadRealtimeStartTransport`, `ThreadRealtimeAppendAudioParams/Response`, `ThreadRealtimeAppendTextParams/Response`, `ThreadRealtimeStopParams/Response`, `ThreadRealtimeListVoicesParams/Response`, + notifications `ThreadRealtime{Started,ItemAdded,TranscriptDelta,TranscriptDone,OutputAudioDelta,Sdp,Error,Closed}Notification`.
- **`remote_control`** : `RemoteControlStatusChangedNotification`, `RemoteControlEnableResponse`, `RemoteControlDisableResponse`, `RemoteControlStatusReadResponse`, `RemoteControlPairingStartParams/Response`, `RemoteControlClientsListParams/Response`, `RemoteControlClientsListOrder`, `RemoteControlClient`, `RemoteControlClientsRevokeParams/Response`, `RemoteControlConnectionStatus`.
- **`apps`** : `AppsListParams/Response`, `AppBranding`, `AppReview`, `AppScreenshot`, `AppMetadata`, `AppInfo`, `AppSummary`, `AppListUpdatedNotification`.
- **`collaboration_mode`** : `CollaborationModeListParams/Response`, `CollaborationModeMask`.
- **`environment`** : `EnvironmentAddParams/Response`.
- **`experimental_feature`** : `ExperimentalFeatureListParams/Response`, `ExperimentalFeatureStage`, `ExperimentalFeature`, `ExperimentalFeatureEnablementSetParams/Response`.
- **`feedback`** : `FeedbackUploadParams/Response`.
- **`notification`** : `DeprecationNoticeNotification`, `WarningNotification`, `GuardianWarningNotification`, `ErrorNotification`, `ServerRequestResolvedNotification`.
- **`attestation`** : `AttestationGenerateParams/Response`.
- **`windows_sandbox`** : `WindowsWorldWritableWarningNotification`, `WindowsSandboxSetupMode`, `WindowsSandboxReadiness`, `WindowsSandboxSetupStartParams/Response`, `WindowsSandboxReadinessResponse`, `WindowsSandboxSetupCompletedNotification`.

### 4.6 Types v1 (legacy)

`InitializeParams`, `ClientInfo`, `InitializeCapabilities`, `InitializeResponse`,
`GetConversationSummaryParams/Response`, `ConversationSummary`,
`ConversationGitInfo`, `LoginApiKeyParams`, `GitDiffToRemoteParams/Response`,
`ApplyPatchApprovalParams/Response`, `ExecCommandApprovalParams/Response`,
`GetAuthStatusParams/Response`, `ExecOneOffCommandParams`, `UserSavedConfig`,
`Tools`, `SandboxSettings`, `InterruptConversationResponse` (+ réexport `GitSha`
depuis `coder-protocol`).

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_app_server_protocol (lib.rs)"]
        LIB["lib.rs (façade pub use)"]

        subgraph wire["Enveloppe câble"]
            JSONRPC["jsonrpc_lite<br/>RequestId · JSONRPCMessage<br/>Request/Notification/Response/Error"]
            EXP["experimental_api<br/>trait ExperimentalApi<br/>ExperimentalField (inventory)"]
        end

        subgraph proto["protocol::common (4 macros)"]
            COMMON["ClientRequest · ClientResponse(Payload)<br/>ServerRequest(Payload) · ServerResponse<br/>ServerNotification · ClientNotification<br/>AuthMode · ClientRequestSerializationScope<br/>EXPERIMENTAL_CLIENT_*"]
        end

        subgraph versions["Types versionnés"]
            V1["protocol::v1 (legacy)<br/>Initialize · *Approval · AuthStatus"]
            V2["protocol::v2 (25 sous-modules)<br/>thread · turn · item · fs · process<br/>mcp · model · config · plugin<br/>permissions · account · realtime…"]
            SHARED["v2::shared<br/>macro v2_enum_from_core!"]
        end

        subgraph bridge["Mapping & history"]
            EVMAP["event_mapping<br/>item_event_to_server_notification"]
            ITEMB["item_builders<br/>build_* · convert_patch_changes"]
            HIST["thread_history<br/>ThreadHistoryBuilder"]
            MAP["mappers (v1 → v2)"]
            SH["serde_helpers"]
        end

        subgraph gen["Génération de types"]
            EXPORT["export<br/>generate_ts/json · filtre expérimental"]
            FIX["schema_fixtures<br/>read/write fixtures vendorisées"]
        end

        subgraph bins["Binaires"]
            BEXPORT["bin/export"]
            BFIX["bin/write_schema_fixtures"]
        end
    end

    LIB --> JSONRPC & EXP & COMMON & V1 & V2 & EVMAP & ITEMB & HIST & EXPORT & FIX

    COMMON -->|"variantes → params/response"| V1
    COMMON -->|"variantes → params/response"| V2
    COMMON -->|"impl ExperimentalApi"| EXP
    COMMON -->|"enveloppe"| JSONRPC
    V2 --> SHARED
    EVMAP --> ITEMB
    HIST --> ITEMB
    MAP --> V1
    MAP --> V2
    EXPORT --> COMMON
    EXPORT --> EXP
    FIX --> EXPORT
    BEXPORT --> EXPORT
    BFIX --> FIX

    crate -.->|"types core mappés"| CP["coder-protocol"]
    crate -.->|"derive ExperimentalApi"| MACROS["coder-experimental-api-macros"]
    crate -.->|"parse_command / shlex_join"| SHELL["coder-shell-command"]
    crate -.->|"TS bindings"| TSRS["ts-rs"]
    crate -.->|"JSON Schema"| SCHEMARS["schemars"]
    crate -.->|"types MCP"| RMCP["rmcp"]
```

## 6. Diagramme de flux (génération des types & schémas)

```mermaid
flowchart TD
    A["bin/export --out DIR [--experimental]"] --> B["generate_ts_with_options(DIR, prettier, opts)"]
    B --> C["ClientRequest/Response · ServerRequest/Response<br/>· ServerNotification · ClientNotification<br/>::export_all_to (ts-rs)"]
    C --> D{"opts.experimental_api ?"}
    D -->|"non"| E["filter_experimental_ts_tree<br/>(retire méthodes/champs gated)"]
    D -->|"oui"| F["conserve tout"]
    E --> G["generate_index_ts_tree<br/>(barrels index.ts)"]
    F --> G
    G --> H["ensure_headers (GENERATED_TS_HEADER)<br/>+ Prettier optionnel"]
    H --> I["écrit DIR/*.ts et DIR/v2/*.ts"]

    A --> J["generate_json_with_experimental(DIR, exp)"]
    J --> K["export_client_param_schemas<br/>export_client_response_schemas<br/>export_server_*_schemas<br/>export_server_notification_schemas"]
    K --> L["write_json_schema::<T> (schemars)<br/>normalisation + dédup"]
    L --> M["écrit DIR/json/**.json (+ v1 allowlist)"]

    subgraph CI["Vérification CI (tests/schema_fixtures.rs)"]
        N["generate_typescript_schema_fixture_subtree_for_tests"] --> O["compare à schema/ vendorisé"]
        O -->|"diff"| P["échec : lancer bin/write_schema_fixtures"]
        O -->|"identique"| Q["OK"]
    end
```

## 7. Diagramme de séquence (cycle requête/notification d'un turn)

```mermaid
sequenceDiagram
    participant Client as "Client (VS Code / Desktop)"
    participant Wire as "jsonrpc_lite (JSONRPCMessage)"
    participant Server as "coder-app-server"
    participant Proto as "coder-app-server-protocol"
    participant Core as "coder-protocol (EventMsg)"

    Client->>Wire: JSONRPCRequest { id, method: "turn/start", params }
    Wire->>Server: décode
    Server->>Proto: ClientRequest::TurnStart { request_id, params: TurnStartParams }
    Proto->>Proto: ClientRequest::serialization_scope() -> Thread { thread_id }
    Proto->>Proto: ExperimentalApi::experimental_reason() (inspect_params)
    Server-->>Client: ClientResponse::TurnStart { id, response: TurnStartResponse }

    loop "déroulé du turn"
        Core->>Proto: EventMsg (ItemStarted / ExecCommandBegin / …)
        Proto->>Proto: item_event_to_server_notification(msg, thread_id, turn_id)
        Proto->>Proto: item_builders::build_* (ThreadItem synthétique)
        Proto-->>Server: ServerNotification::{ItemStarted, CommandExecutionOutputDelta, …}
        Server-->>Client: JSONRPCNotification { method, params }
    end

    alt "approbation requise"
        Server-->>Client: ServerRequest::CommandExecutionRequestApproval { id, params }
        Client-->>Server: ServerResponse::CommandExecutionRequestApproval { id, response }
        Server->>Proto: ServerRequest::response_from_result(result)
    end

    Core->>Proto: EventMsg::TurnComplete
    Proto-->>Server: ServerNotification::TurnCompleted(TurnCompletedNotification)
    Server-->>Client: JSONRPCNotification "turn/completed"
```

## 8. Points d'attention

- **Crate quasi-100% générée par macros** : `common.rs` (~3 300 lignes, dont >1 500
  de tests) concentre 4 macros déclaratives qui produisent les six enums de
  messages et toutes leurs impls. La table de vérité du protocole est la **liste
  d'invocations** `client_request_definitions! { … }` / `server_*` : ajouter une
  méthode = ajouter une ligne (variante + `params`/`response`/`serialization`).
  Le reste (id, method, scope, conversion JSON-RPC, export TS/JSON) est dérivé.

- **JSON-RPC volontairement non conforme** : l'enveloppe n'émet ni n'exige le champ
  `"jsonrpc": "2.0"` (cf. `//!` de `jsonrpc_lite.rs`). La constante
  `JSONRPC_VERSION` existe mais n'est pas sérialisée. Les enums `JSONRPCMessage` /
  `RequestId` sont `untagged` : l'ordre de désérialisation compte.

- **Double protocole, double conversion** : v2 ré-emballe les types de
  `coder-protocol` en camelCase via `v2_enum_from_core!` (génère `to_core` +
  `From`). Beaucoup de types portent des méthodes `to_core`/`into_core` : la
  frontière câble n'est jamais le type métier directement. Le module `mappers`
  fournit en plus les ponts **v1 → v2** (ex. `ExecOneOffCommandParams` →
  `CommandExecParams`).

- **Gating expérimental à deux niveaux** : (1) méthode entière via
  `#[experimental("wire/method")]` sur la variante ; (2) champ via le derive
  `ExperimentalApi` + `inspect_params: true` (ex. `ThreadStart`, `TurnStart`,
  `LoginAccount`). Au runtime, un client sans capacité `experimentalApi` doit voir
  ces champs retirés — d'où `CommandExecutionRequestApprovalParams::strip_experimental_fields`
  et le `filter_experimental_ts_tree` côté génération. Les `ExperimentalField`
  sont enregistrés globalement via `inventory::collect!` (registre runtime).

- **`serialization_scope` = ordonnancement serveur** : chaque variante déclare une
  portée (`Global`, `Thread`, `CommandExecProcess`, `FsWatch`…). Le serveur
  l'utilise pour sérialiser/paralléliser les requêtes. Les opérations FS, les
  reads de turns et `FuzzyFileSearch` legacy sont **explicitement concurrentes**
  (`serialization: None`) — commentaires in-code à respecter pour éviter des
  régressions de perf/cohérence.

- **Fixtures de schémas vendorisées** : `schema/typescript/` et `schema/json/`
  sont committées et vérifiées par `tests/schema_fixtures.rs`. Toute modification
  de type public change la sortie générée ; il faut **régénérer** via
  `cargo run --bin write_schema_fixtures` (ou `--bin export`) sinon la CI casse.
  Le binaire `export` produit les bindings consommés par les clients TS.

- **`#[allow(clippy::large_enum_variant)]`** récurrent sur `ClientResponse`,
  `ServerRequest`, `ServerNotification`, `ServerRequestPayload` : les variantes ont
  des tailles très hétérogènes (certains `response` sont volumineux). Choix
  assumé plutôt que de tout boxer.

- **`unwrap_or` / `try_from` saturants** dans les conversions de durée et de
  timeout (`item_builders`, `mappers`) : `i64::try_from(duration.as_millis())
  .unwrap_or(i64::MAX)` et `timeout.map(... .unwrap_or(60_000))`. Comportement
  volontaire (clamp) plutôt que panique, cohérent avec l'interdiction projet de
  `unwrap`/`panic`.

- **`v1` est déprécié mais toujours monté** : les méthodes `getConversationSummary`,
  `gitDiffToRemote`, `getAuthStatus` et les approbations legacy
  (`ApplyPatchApproval`, `ExecCommandApproval`) restent dans `ClientRequest` /
  `ServerRequest` pour la compatibilité ascendante. La génération JSON les place
  dans un répertoire/allowlist v1 dédié (`JSON_V1_ALLOWLIST`,
  `V1_CLIENT_REQUEST_METHODS`).

- **Pas de doctests** (`doctest = false`) : la couverture vient de `common_tests`,
  `v2::tests` (~3 800 lignes), `v2::remote_control_tests`,
  `experimental_api::tests` et du test d'intégration `tests/schema_fixtures.rs`.
