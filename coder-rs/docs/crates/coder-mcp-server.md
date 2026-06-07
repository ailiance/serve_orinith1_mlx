# coder-mcp-server

> Serveur MCP (Model Context Protocol) exposé par Coder : permet à un LLM hôte de lancer et
> piloter des sessions Coder complètes via les outils `coder` et `coder-reply`, avec délégation
> des approbations shell et patch au client via `elicitation/create`.

| | |
|---|---|
| **Couche** | 19 |
| **Type** | lib + bin |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-mcp-server` est le **serveur MCP autonome** de Coder. Il expose deux outils MCP :

- **`coder`** : démarre une nouvelle session Coder avec un prompt initial et une configuration
  optionnelle (modèle, répertoire, politique d'approbation, sandbox, instructions, surcharges
  config).
- **`coder-reply`** : continue une session existante identifiée par son `threadId` (ou
  l'ancien champ `conversationId` pour la rétrocompatibilité).

Le serveur lit des messages JSON-RPC 2.0 ligne-par-ligne depuis `stdin` et écrit les réponses
sur `stdout`. Les événements de session Coder (`EventMsg`) sont retransmis au client MCP sous
forme de notifications `coder/event`. Les demandes d'approbation d'exécution shell
(`ExecApprovalRequest`) et de patch (`ApplyPatchApprovalRequest`) sont transférées au client
via `elicitation/create`.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas le protocole MCP via le crate `rmcp` en mode serveur actif — le
  transport JSON-RPC est géré manuellement (boucle stdin/stdout, canaux tokio).
- Elle ne gère pas les mémoires, le TUI, ni le mode CLI interactif.
- Elle n'expose pas de ressources ou prompts MCP (stubs de logs uniquement).
- Elle ne supporte pas les tâches MCP (`tasks/get_info`, etc.) — retourne
  `METHOD_NOT_FOUND`.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-arg0` — `Arg0DispatchPaths`, `arg0_dispatch_or_else` (dispatch du binaire
    multi-usage selon argv[0]).
  - `coder-config` — types de configuration (`OtelExporterKind`, etc.).
  - `coder-core` — `ConfigBuilder`, `ThreadManager`, `CoderThread`, `NewThread`,
    `EnvironmentManager`, `StateDbHandle`, `resolve_installation_id`, `otel_init`,
    `thread_store_from_config`.
  - `coder-exec-server` — `EnvironmentManager`, `ExecServerRuntimePaths`.
  - `coder-extension-api` — `empty_extension_registry`.
  - `coder-login` — `AuthManager`, `USER_AGENT_SUFFIX`, `get_coder_user_agent`,
    `set_default_client_residency_requirement`.
  - `coder-protocol` — `ThreadId`, `SessionId`, `Op`, `Submission`, `Event`, `EventMsg`,
    `TurnCompleteEvent`, `ExecApprovalRequestEvent`, `ApplyPatchApprovalRequestEvent`,
    `ReviewDecision`, `FileChange`, `ParsedCommand`, `AskForApproval`, `SandboxMode`,
    `SessionSource`.
  - `coder-utils-cli` — `CliConfigOverrides`.
  - `coder-utils-json-to-toml` — `json_to_toml` (conversion des surcharges config JSON → TOML).
- **Dépendances externes notables** :
  - `anyhow` — propagation d'erreurs.
  - `rmcp` — types du protocole MCP (`JsonRpcMessage`, `ClientRequest`, `ClientNotification`,
    `Tool`, `CallToolResult`, `Content`, `RequestId`, `ErrorData`, `InitializeResult`,
    `ServerCapabilities`, etc.).
  - `schemars` — génération de schéma JSON Draft 2019-09 pour les paramètres des outils.
  - `serde` / `serde_json` — sérialisation/désérialisation JSON.
  - `shlex` — échappement de commandes shell pour les messages d'élicitation.
  - `tokio` — runtime async (io-std, macros, process, rt-multi-thread, signal).
  - `tracing` / `tracing-subscriber` — logs + OTEL.
- **Dépendances externes dev** :
  - `coder-utils-absolute-path`, `coder-shell-command`, `core_test_support`,
    `mcp_test_support`, `os_info`, `pretty_assertions`, `tempfile`, `wiremock`.
- **Crates dépendantes** : `coder-cli`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Point d'entrée `run_main`, boucle stdin/stdout/processor, initialisation OTEL et config, constantes de canaux. |
| `coder_tool_config` | privé (exports pub) | Définition des paramètres `CoderToolCallParam` et `CoderToolCallReplyParam`, schémas JSON des outils `coder` et `coder-reply`, conversion en `Config`. |
| `coder_tool_runner` | privé | Exécution d'une session Coder dans un tokio task : démarrage, boucle d'événements, dispatch approbations, réponse finale `tools/call`. |
| `exec_approval` | privé (exports pub) | Traitement des `ExecApprovalRequest` → `elicitation/create` → `Op::ExecApproval`. |
| `message_processor` | `pub(crate)` | Traitement de tous les messages JSON-RPC MCP entrants (requêtes, réponses, notifications). |
| `outgoing_message` | privé (exports pub(crate)) | File de messages sortants : `OutgoingMessageSender`, sérialisation `OutgoingMessage` → `OutgoingJsonRpcMessage`. |
| `patch_approval` | privé (exports pub) | Traitement des `ApplyPatchApprovalRequest` → `elicitation/create` → `Op::PatchApproval`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `CoderToolCallParam` | **pub** (`#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, Default)]`) | `coder_tool_config` | Paramètres de l'outil `coder` : `prompt`, `model`, `cwd`, `approval_policy`, `sandbox`, `config`, `base_instructions`, `developer_instructions`, `compact_prompt`. |
| `CoderToolCallApprovalPolicy` | **pub** (`#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]`) | `coder_tool_config` | Enum de politique d'approbation MCP-compatible : `Untrusted`, `OnFailure`, `OnRequest`, `Never`. |
| `CoderToolCallSandboxMode` | **pub** (`#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]`) | `coder_tool_config` | Enum de mode sandbox MCP-compatible : `ReadOnly`, `WorkspaceWrite`, `DangerFullAccess`. |
| `CoderToolCallReplyParam` | **pub** (`#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]`) | `coder_tool_config` | Paramètres de l'outil `coder-reply` : `conversation_id` (déprécié), `thread_id`, `prompt`. |
| `ExecApprovalElicitRequestParams` | **pub** (`#[derive(Debug, Deserialize, Serialize)]`) | `exec_approval` | Paramètres `elicitation/create` pour une approbation shell : `message`, `requested_schema`, `thread_id`, champs `coder_*`. |
| `ExecApprovalResponse` | **pub** (`#[derive(Debug, Serialize, Deserialize)]`) | `exec_approval` | Réponse d'approbation shell : `decision: ReviewDecision`. |
| `PatchApprovalElicitRequestParams` | **pub** (`#[derive(Debug, Deserialize, Serialize)]`) | `patch_approval` | Paramètres `elicitation/create` pour une approbation patch : `message`, `requested_schema`, `thread_id`, `coder_changes`, champs `coder_*`. |
| `PatchApprovalResponse` | **pub** (`#[derive(Debug, Deserialize, Serialize)]`) | `patch_approval` | Réponse d'approbation patch : `decision: ReviewDecision`. |
| `MessageProcessor` | `pub(crate)` | `message_processor` | Récepteur de tous les messages JSON-RPC MCP. Maintient `initialized`, `thread_manager`, `running_requests_id_to_coder_uuid`. |
| `OutgoingMessageSender` | `pub(crate)` | `outgoing_message` | Gestionnaire de la file de sortie : envoie réponses, notifications, erreurs, requêtes vers le client ; gère les callbacks oneshot. |
| `OutgoingMessage` | `pub(crate)` | `outgoing_message` | Enum interne : `Request(OutgoingRequest)`, `Notification(OutgoingNotification)`, `Response(OutgoingResponse)`, `Error(OutgoingError)`. |
| `OutgoingJsonRpcMessage` | `pub(crate)` | `outgoing_message` | Alias : `JsonRpcMessage<CustomRequest, Value, CustomNotification>`. |
| `OutgoingRequest` | `pub(crate)` (`#[derive(Debug, Clone, PartialEq, Serialize)]`) | `outgoing_message` | Requête sortante : `id`, `method`, `params`. |
| `OutgoingNotification` | `pub(crate)` (`#[derive(Debug, Clone, PartialEq, Serialize)]`) | `outgoing_message` | Notification sortante : `method`, `params`. |
| `OutgoingNotificationParams` | `pub(crate)` (`#[derive(Debug, Clone, PartialEq, Serialize)]`) | `outgoing_message` | Params d'une notification `coder/event` : `_meta` + event flattenné. |
| `OutgoingNotificationMeta` | `pub(crate)` (`#[derive(Debug, Clone, PartialEq, Serialize)]`) | `outgoing_message` | Métadonnées MCP `_meta` : `request_id`, `thread_id`. |
| `OutgoingResponse` | `pub(crate)` (`#[derive(Debug, Clone, PartialEq, Serialize)]`) | `outgoing_message` | Réponse sortante : `id`, `result`. |
| `OutgoingError` | `pub(crate)` (`#[derive(Debug, Clone, PartialEq, Serialize)]`) | `outgoing_message` | Erreur sortante : `error`, `id`. |
| `IncomingMessage` | privé (alias) | `lib.rs` | `JsonRpcMessage<ClientRequest, Value, ClientNotification>`. |

### 4.2 Fonctions et méthodes

#### Publiques (`pub use` depuis `lib.rs`)

| Signature | Module source | Rôle |
|-----------|---------------|------|
| `pub async fn run_main(arg0_paths: Arg0DispatchPaths, cli_config_overrides: CliConfigOverrides, strict_config: bool) -> IoResult<()>` | `lib.rs` | Point d'entrée du serveur : parse config, init OTEL, crée les canaux, lance les 3 tasks (stdin reader, processor, stdout writer). |
| `pub struct CoderToolCallParam` | `coder_tool_config` | (voir §4.1) |
| `pub struct CoderToolCallReplyParam` | `coder_tool_config` | (voir §4.1) |
| `pub struct ExecApprovalElicitRequestParams` | `exec_approval` | (voir §4.1) |
| `pub struct ExecApprovalResponse` | `exec_approval` | (voir §4.1) |
| `pub struct PatchApprovalElicitRequestParams` | `patch_approval` | (voir §4.1) |
| `pub struct PatchApprovalResponse` | `patch_approval` | (voir §4.1) |

#### `CoderToolCallParam`

| Signature | Rôle |
|-----------|------|
| `pub async fn into_config(self, arg0_paths: Arg0DispatchPaths) -> std::io::Result<(String, Config)>` | Convertit les paramètres MCP en `(prompt, Config)` via `ConfigBuilder`. |

#### `CoderToolCallReplyParam`

| Signature | Rôle |
|-----------|------|
| `pub(crate) fn get_thread_id(&self) -> anyhow::Result<ThreadId>` | Résout `thread_id` ou `conversation_id` (rétrocompatibilité) en `ThreadId`. |

#### `coder_tool_config` (fonctions libres, pub(crate))

| Signature | Rôle |
|-----------|------|
| `pub(crate) fn create_tool_for_coder_tool_call_param() -> Tool` | Génère le `Tool` MCP pour l'outil `coder` (schéma JSON Draft 2019-09 inliné). |
| `pub(crate) fn create_tool_for_coder_tool_call_reply_param() -> Tool` | Génère le `Tool` MCP pour l'outil `coder-reply`. |
| `fn coder_tool_output_schema() -> Arc<JsonObject>` | Construit le schéma de sortie `{ threadId: string, content: string }`. |
| `fn create_tool_input_schema(schema, panic_message) -> Arc<JsonObject>` | Extrait les clés JSON Schema utiles (`properties`, `required`, `type`, etc.) depuis un `RootSchema`. |

#### `coder_tool_runner`

| Signature | Rôle |
|-----------|------|
| `pub(crate) fn create_call_tool_result_with_thread_id(thread_id, text, is_error) -> CallToolResult` | Construit une réponse `tools/call` avec `content` (texte) et `structuredContent` (`{threadId, content}`). |
| `pub async fn run_coder_tool_session(id, initial_prompt, config, outgoing, thread_manager, running_requests_id_to_coder_uuid)` | Lance une nouvelle session, soumet le prompt, boucle sur les événements jusqu'à `TurnComplete` ou erreur. |
| `pub async fn run_coder_tool_session_reply(thread_id, thread, outgoing, request_id, prompt, running_requests_id_to_coder_uuid)` | Continue une session existante avec un nouveau prompt. |
| `async fn run_coder_tool_session_inner(thread_id, thread, outgoing, request_id, running_requests_id_to_coder_uuid)` | Boucle d'événements commune aux deux modes (nouveau / reply). |

#### `exec_approval`

| Signature | Rôle |
|-----------|------|
| `pub(crate) async fn handle_exec_approval_request(command, cwd, outgoing, coder, request_id, tool_call_id, event_id, call_id, approval_id, coder_parsed_cmd, thread_id)` | Formate un message d'élicitation shell et envoie `elicitation/create` ; spawn une task pour attendre la réponse. |
| `async fn on_exec_approval_response(approval_id, event_id, receiver, coder)` | Reçoit la réponse d'élicitation et soumet `Op::ExecApproval` au thread. |

#### `patch_approval`

| Signature | Rôle |
|-----------|------|
| `pub(crate) async fn handle_patch_approval_request(call_id, reason, grant_root, changes, outgoing, coder, request_id, tool_call_id, event_id, thread_id)` | Formate un message d'élicitation patch et envoie `elicitation/create`. |
| `pub(crate) async fn on_patch_approval_response(approval_id, receiver, coder)` | Reçoit la réponse et soumet `Op::PatchApproval` (deny par défaut si erreur). |

#### `MessageProcessor` (pub(crate))

| Méthode | Rôle |
|---------|------|
| `pub(crate) async fn new(outgoing, arg0_paths, config, environment_manager, state_db, installation_id) -> Self` | Crée le processeur : construit `AuthManager` et `ThreadManager`. |
| `pub(crate) async fn process_request(&mut self, request)` | Dispatche vers les handlers `handle_initialize`, `handle_ping`, `handle_list_tools`, `handle_call_tool`, etc. |
| `pub(crate) async fn process_response(&mut self, response)` | Notifie le callback oneshot enregistré pour cet `id`. |
| `pub(crate) async fn process_notification(&mut self, notification)` | Gère `CancelledNotification` (interrupt Coder), `ProgressNotification`, `RootsListChangedNotification`, `InitializedNotification`. |
| `pub(crate) fn process_error(&mut self, err)` | Log l'erreur JSON-RPC. |
| Handlers privés : `handle_initialize`, `handle_ping`, `handle_list_tools`, `handle_call_tool`, `handle_tool_call_coder`, `handle_tool_call_coder_session_reply`, `handle_set_level`, `handle_complete`, `handle_unsupported_request`, `handle_cancelled_notification`, `handle_progress_notification`, `handle_roots_list_changed`, `handle_initialized_notification` | Implémentation de chaque méthode MCP. |

#### `OutgoingMessageSender` (pub(crate))

| Méthode | Rôle |
|---------|------|
| `pub(crate) fn new(sender: mpsc::UnboundedSender<OutgoingMessage>) -> Self` | Constructeur. |
| `pub(crate) async fn send_request(method, params) -> oneshot::Receiver<Value>` | Envoie une requête serveur→client et retourne un receiver oneshot pour la réponse. |
| `pub(crate) async fn notify_client_response(id, result)` | Notifie le callback oneshot associé à cet `id`. |
| `pub(crate) async fn send_response<T: Serialize>(id, response)` | Sérialise et envoie une réponse JSON-RPC. |
| `pub(crate) async fn send_event_as_notification(event, meta)` | Sérialise un `Event` Coder et l'envoie comme notification `coder/event` (avec `_meta` optionnel). |
| `pub(crate) async fn send_notification(notification)` | Envoie une notification brute. |
| `pub(crate) async fn send_error(id, error)` | Envoie une erreur JSON-RPC. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `CHANNEL_CAPACITY` | privé | `lib.rs` | `128` — taille du canal borné `incoming_tx`. |
| `DEFAULT_ANALYTICS_ENABLED` | privé | `lib.rs` | `true` — activation par défaut des analytics OTEL. |
| `OTEL_SERVICE_NAME` | privé | `lib.rs` | `"coder_mcp_server"` |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `CoderToolCallParam` | `coder_tool_config` |
| `CoderToolCallReplyParam` | `coder_tool_config` |
| `ExecApprovalElicitRequestParams` | `exec_approval` |
| `ExecApprovalResponse` | `exec_approval` |
| `PatchApprovalElicitRequestParams` | `patch_approval` |
| `PatchApprovalResponse` | `patch_approval` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    MAIN["main.rs\n(bin)"]
    LIB["lib.rs\nrun_main"]
    MP["message_processor\nMessageProcessor"]
    TC["coder_tool_config\nCoderToolCallParam\nCoderToolCallReplyParam"]
    TR["coder_tool_runner\nrun_coder_tool_session"]
    EA["exec_approval\nhandle_exec_approval_request"]
    PA["patch_approval\nhandle_patch_approval_request"]
    OUT["outgoing_message\nOutgoingMessageSender"]

    MAIN -->|"appelle"| LIB
    LIB -->|"crée"| MP
    LIB -->|"crée"| OUT
    MP -->|"utilise"| TC
    MP -->|"spawne"| TR
    TR -->|"utilise"| EA
    TR -->|"utilise"| PA
    TR -->|"utilise"| OUT
    EA -->|"utilise"| OUT
    PA -->|"utilise"| OUT

    LIB -->|"coder-core"| TM["ThreadManager\nCoderThread"]
    MP -->|"coder-core"| TM
    LIB -->|"coder-exec-server"| ENV["EnvironmentManager"]
    LIB -->|"coder-login"| AUTH["AuthManager"]
    TC -->|"coder-core ConfigBuilder"| CFG["Config"]
    OUT -->|"rmcp"| RPC["JsonRpcMessage\nCustomRequest\nCustomNotification"]
```

## 6. Diagramme de flux (traitement d'un appel `coder` tool)

```mermaid
flowchart LR
    STDIN["stdin (JSON-RPC ligne)"]
    DES["serde_json désérialisation\n→ IncomingMessage"]
    CHAN_IN["mpsc::channel incoming_tx"]
    PROC["MessageProcessor\nprocess_request"]
    PARSE["Désérialiser\nCoderToolCallParam"]
    CONV["into_config()\n→ (prompt, Config)"]
    SPAWN_T["tokio::spawn\nrun_coder_tool_session"]
    START_T["ThreadManager\nstart_thread(config)"]
    SUBMIT["thread.submit_with_id\n(Op::UserInput)"]
    EVT_LOOP["Boucle next_event()"]

    subgraph "Événements"
        EXEC_EV["ExecApprovalRequest\n→ handle_exec_approval_request\n→ elicitation/create"]
        PATCH_EV["ApplyPatchApprovalRequest\n→ handle_patch_approval_request\n→ elicitation/create"]
        TURN_DONE["TurnComplete\n→ send_response (tools/call)"]
        OTHER["Autres events\n→ send_event_as_notification\n(coder/event)"]
    end

    CHAN_OUT["mpsc::unbounded outgoing_tx"]
    STDOUT["stdout (JSON-RPC ligne)"]

    STDIN --> DES --> CHAN_IN --> PROC
    PROC --> PARSE --> CONV --> SPAWN_T
    SPAWN_T --> START_T --> SUBMIT --> EVT_LOOP
    EVT_LOOP --> EXEC_EV
    EVT_LOOP --> PATCH_EV
    EVT_LOOP --> TURN_DONE
    EVT_LOOP --> OTHER
    EXEC_EV --> CHAN_OUT
    PATCH_EV --> CHAN_OUT
    TURN_DONE --> CHAN_OUT
    OTHER --> CHAN_OUT
    CHAN_OUT --> STDOUT
```

## 7. Diagramme de séquence (approbation shell via élicitation)

```mermaid
sequenceDiagram
    participant CL as "Client MCP"
    participant MP as "MessageProcessor"
    participant TR as "coder_tool_runner"
    participant EA as "exec_approval"
    participant OUT as "OutgoingMessageSender"
    participant TH as "CoderThread"

    CL->>MP: tools/call {name: "coder", prompt: "..."}
    MP->>TR: tokio::spawn run_coder_tool_session
    TR->>TH: submit_with_id(Op::UserInput)
    TH-->>TR: Event(ExecApprovalRequest)
    TR->>EA: handle_exec_approval_request(...)
    EA->>OUT: send_request("elicitation/create", params)
    OUT-->>CL: elicitation/create {coder_elicitation: "exec-approval", ...}
    CL-->>OUT: response {decision: "approved"}
    OUT->>EA: oneshot receiver notified
    EA->>TH: submit(Op::ExecApproval {decision: Approved})
    TH-->>TR: Event(TurnComplete {last_agent_message: "..."})
    TR->>OUT: send_response(id, CallToolResult)
    OUT-->>CL: tools/call response {content, structuredContent: {threadId, content}}
```

## 8. Points d'attention

- **Transport manuel** : le serveur n'utilise pas le mode serveur `rmcp` mais implémente
  directement la boucle `stdin → channel → processor → channel → stdout`. Cela donne un
  contrôle total sur le multiplexage de plusieurs sessions sur une seule connexion MCP, mais
  impose de gérer manuellement la conformité JSON-RPC 2.0 (sérialisation `OutgoingMessage`
  → `OutgoingJsonRpcMessage`).
- **Multiplexage de sessions** : plusieurs appels `coder` concurrents sont possibles sur la
  même connexion MCP. `running_requests_id_to_coder_uuid` (Mutex) maintient la correspondance
  `RequestId → ThreadId` pour le routage des cancellations et des réponses. Un appel
  `CancelledNotification` soumet `Op::Interrupt` au thread concerné.
- **`structuredContent` miroir** : la réponse `tools/call` duplique le texte dans `content`
  (liste de `Content::text`) ET dans `structuredContent.content` pour les clients MCP qui
  ignorent `content` quand `structuredContent` est présent. `threadId` est inclus pour
  permettre l'enchaînement via `coder-reply`.
- **Rétrocompatibilité `conversationId`** : `CoderToolCallReplyParam` accepte toujours
  `conversation_id` (déprécié, skipped si `None`) en plus de `thread_id`. `get_thread_id()`
  préfère `thread_id`.
- **Élicitations non-conformes** : `ExecApprovalResponse` et `PatchApprovalResponse` ne
  respectent pas encore le shape `{action, content}` de la spec MCP 2025-06-18 — un TODO
  explicite est noté dans le code. Les clients actuels envoient directement `{decision: ...}`.
- **Approbation conservatrice** : si la désérialisation d'une réponse d'élicitation échoue,
  la décision par défaut est `ReviewDecision::Denied` pour les deux types d'approbation.
  Pour `on_patch_approval_response`, si le receiver oneshot est lui-même en erreur, un
  `PatchApproval { decision: Denied }` est quand même soumis pour débloquer l'agent.
- **`deny(clippy::print_stdout, clippy::print_stderr)`** : tout affichage direct sur
  stdout/stderr est interdit dans la lib (le stdout est réservé au transport JSON-RPC).
  Les logs passent exclusivement par `tracing` vers stderr ou OTEL.
- **Méthodes MCP non implémentées** : `resources/*`, `prompts/*`, `completion/*`,
  `logging/setLevel` et les endpoints `tasks/*` sont stubbed (log uniquement, pas de réponse
  envoyée pour les méthodes non-`tools`). Toute méthode custom ou task retourne
  `METHOD_NOT_FOUND`.
- **Initialisation unique** : `handle_initialize` vérifie `self.initialized` et retourne
  `invalid_request` si appelé plus d'une fois.
- **User-agent MCP** : lors de l'`initialize`, le nom et la version du client MCP sont injectés
  dans `USER_AGENT_SUFFIX` (global statique de `coder-login`) pour l'identifier dans les
  logs/telemetry.
- **Tests d'intégration** : les tests dans `tests/suite/coder_tool.rs` utilisent
  `mcp_test_support::McpProcess` pour lancer le binaire réel et un `wiremock` MockServer
  comme backend de modèle. Ils valident le flux complet d'élicitation (shell et patch).
  Ces tests sont skippés si la variable `AILIANCE_CODER_SANDBOX_NETWORK_DISABLED_ENV_VAR`
  est définie.
