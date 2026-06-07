# coder-app-server

> Serveur applicatif de Coder : backend JSON-RPC 2.0 bidirectionnel consommé par
> le TUI, l'extension VS Code et les clients programmatiques. Il pilote
> `coder-core` (threads, tours, outils) derrière un protocole stable, multiplexe
> plusieurs connexions, traduit les `EventMsg` du cœur en notifications serveur
> et expose ~115 méthodes JSON-RPC réparties sur une vingtaine de processeurs de
> domaine. Crate volumineuse : **154 fichiers / ~96 974 LOC** (dont ~40 k LOC
> dans `src/` sur 68 fichiers ; le reste est de l'intégration de test).

| | |
|---|---|
| **Couche** | 22 |
| **Type** | lib (+ bins `coder-app-server` et `coder-app-server-test-notify-capture`) |
| **Édition / version** | workspace |
| **Crate name (Rust)** | `coder_app_server` |
| **Doctests** | désactivés (`doctest = false`) |

> **Note de cadrage.** Vu la taille (~97 k LOC), ce document est une **carte
> d'architecture de référence**, pas un inventaire exhaustif par symbole.
> Il décrit les grands sous-systèmes, leurs **types publics structurants** et
> leurs **points d'entrée**, liste les méthodes JSON-RPC repérables, et résume
> le reste en narratif. L'exhaustivité par-symbole est explicitement hors de
> portée à cette échelle. Tout symbole cité existe (vérifié par grep dans `src/`).

---

## 1. Rôle et responsabilité

`coder-app-server` est le **serveur d'application** de Coder : un démon qui
expose le runtime `coder-core` via un protocole JSON-RPC 2.0 bidirectionnel
(requêtes client→serveur, requêtes serveur→client pour les approbations, et
notifications de streaming). C'est la couche que pilotent le TUI (`coder-cli`),
l'extension VS Code et les clients de test.

Responsabilités principales :

- **Boucle serveur multi-connexion** : `run_main_with_transport_options`
  orchestre deux tâches Tokio coordonnées (boucle de traitement des messages
  entrants + boucle de routage sortant), gère l'ouverture/fermeture de
  connexions, le drain de redémarrage gracieux (SIGTERM/SIGHUP) et l'arrêt.
- **Transports interchangeables** : stdio (JSONL, défaut), websocket
  (`ws://IP:PORT`), socket Unix (control-plane local), ou `off`. La machinerie
  d'acceptation est fournie par `coder-app-server-transport` et re-exportée ici.
- **Dispatch protocole** : `MessageProcessor` désérialise un `ClientRequest`
  typé et le route, via un grand `match` (~115 bras), vers le processeur de
  domaine compétent (thread, turn, config, mcp, account, fs, git, plugins…).
- **Gestion des threads & tours** : démarrage/reprise/fork de threads,
  abonnement des connexions, lancement de tours (`turn/start`), pilotage
  (`turn/steer`, `turn/interrupt`), realtime (audio/voix), review.
- **Streaming d'events** : une **tâche listener par thread** consomme
  `CoderThread::next_event()` et traduit chaque `EventMsg` du cœur en
  `ServerNotification` (`item/started`, `item/completed`, `turn/*`, erreurs…),
  ou en **requête serveur→client** pour les approbations (exec, patch,
  permissions, élicitations, input utilisateur).
- **Intégrations** : MCP (statut, refresh, OAuth, appels d'outils, ressources),
  comptes/auth (login ChatGPT/API key, rate limits), config (lecture/écriture,
  features expérimentales), filesystem distant, git diff, plugins/marketplace,
  apps, skills, exec one-shot / PTY, sandbox Windows, remote control.
- **Hôte in-process** : `in_process` permet d'exécuter ce runtime **sans
  frontière de processus** (channels mémoire) pour les surfaces CLI co-localisées.

**Ce que la crate ne fait PAS** :

- Elle ne définit pas le protocole : les types `ClientRequest`,
  `ServerNotification`, `*Params`, `*Response` viennent de
  `coder-app-server-protocol`.
- Elle n'implémente pas la logique d'agent (boucle SQ/EQ, outils, sandbox) :
  c'est `coder-core`, qu'elle se contente d'orchestrer.
- Elle n'implémente pas la machinerie de transport bas-niveau (accepteurs
  socket/websocket, handshake, control socket) : c'est
  `coder-app-server-transport`.
- Pas d'I/O directe sur stdout/stderr : `lib.rs` active
  `#![deny(clippy::print_stdout, clippy::print_stderr)]` (les logs passent par
  `tracing`).

## 2. Position architecturale

### Dépendances internes (workspace, cf. `Cargo.toml`)

Cœur et protocole : `coder-core`, `coder-app-server-protocol`,
`coder-app-server-transport`, `coder-protocol`, `coder-config`.
Threads & persistance : `coder-thread-store`, `coder-rollout`, `coder-state`.
Modèles & auth : `coder-model-provider`, `coder-models-manager`, `coder-login`,
`coder-chatgpt`, `coder-backend-client`, `coder-cloud-config`.
Outils & extensions : `coder-tools`, `coder-mcp`, `coder-rmcp-client`,
`coder-core-plugins`, `coder-plugin`, `coder-extension-api`, `coder-hooks`,
`coder-image-generation-extension`, `coder-memories-extension`,
`coder-memories-write`, `coder-web-search-extension`.
Exécution & système : `coder-exec-server`, `coder-shell-command`,
`coder-utils-pty`, `coder-sandboxing`, `coder-file-watcher`,
`coder-file-search`, `coder-git-utils`, `coder-windows-sandbox` (Windows).
Agents externes : `coder-external-agent-migration`,
`coder-external-agent-sessions`.
Transverses : `coder-analytics`, `coder-otel`, `coder-feedback`,
`coder-features`, `coder-arg0`, et divers `coder-utils-*`.

### Dépendances externes notables

`tokio` (runtime async, process, signal, io-std), `axum` (websocket/HTTP côté
transport ; features `http1`/`json`/`ws`), `futures`, `tokio-util`
(`CancellationToken`, `TaskTracker`), `serde`/`serde_json`/`toml`/`toml_edit`,
`clap` (CLI du binaire), `uuid` (v7), `chrono`/`time`, `thiserror`,
`tracing`/`tracing-subscriber` (incl. layer JSON et filtres OTEL).

### Crates dépendantes (consommateurs)

`coder-app-server-client`, `coder-app-server-test-client`, `coder-cli`
(le TUI lance/embarque l'app-server). En tests : `app_test_support`.

## 3. Structure interne (modules de premier niveau)

Extrait de `lib.rs` (`mod`/`pub mod`). La crate expose une **petite** surface
publique (`run_main*`, `AppServerTransport`, l'API `in_process`, quelques codes
d'erreur et types d'auth) ; l'essentiel est `pub(crate)`.

| Module(s) | Visibilité | Responsabilité |
|-----------|-----------|----------------|
| `lib.rs` (racine) | **pub** (façade) | Bootstrap du serveur : `run_main`, `run_main_with_transport_options`, options runtime, drain de redémarrage gracieux (`ShutdownState`), construction des layers `tracing`/OTEL, câblage des deux tâches (processor + outbound) et des `OutboundControlEvent`. |
| `main.rs` (bin) | — | CLI (`clap`) : parse `--listen`, `--session-source`, `--strict-config`, auth websocket, remote-control ; dispatch via `arg0_dispatch_or_else` ; appelle `run_main_with_transport_options`. |
| `message_processor` | `pub(crate)` | **Dispatcher central** : `MessageProcessor` détient tous les processeurs de domaine, désérialise `ClientRequest` et route via un `match` ~115 bras. Gère `initialize`, l'état de session par connexion, la sérialisation des requêtes, les notifications de réponse/erreur. |
| `request_processors` (+ ~22 sous-modules) | `pub(crate)` | Un **processeur par domaine** (account, apps, catalog, command_exec, config, environment, external_agent_config, feedback, fs, git, initialize, marketplace, mcp, plugins, process_exec, remote_control, search, thread, thread_goal, turn, windows_sandbox) + helpers (`thread_lifecycle`, `thread_summary`, `thread_resume_redaction`, `token_usage_replay`, `config_errors`, `request_errors`). |
| `transport` | mixte (façade `pub` partielle) | Glue de transport : ré-exporte `AppServerTransport` et les accepteurs de `coder-app-server-transport` ; définit `ConnectionState`/`OutboundConnectionState` et `route_outgoing_envelope` (routage d'un message sortant vers les writers de connexion, avec filtrage des notifications opt-out). |
| `outgoing_message` | `pub(crate)` | Émission sortante : `OutgoingMessageSender` (réponses, erreurs, notifications globales/ciblées, requêtes serveur→client + suivi des réponses), `ThreadScopedOutgoingMessageSender`, `RequestContext`, `ConnectionRequestId`, `OutgoingEnvelope`. |
| `bespoke_event_handling` | `pub(crate)` | **Traduction `EventMsg` → protocole** : `apply_bespoke_event_handling` mappe chaque variante d'event du cœur sur une `ServerNotification` ou une requête serveur→client (approbations exec/patch/permissions, élicitations, input). |
| `thread_state` | `pub(crate)` | État runtime d'un thread côté serveur : `ThreadStateManager` (abonnements connexion↔thread, listeners), `ThreadState`, `ThreadListenerCommand`, résolution des requêtes serveur sur le listener. |
| `thread_status` | `pub(crate)` | `ThreadWatchManager` : statut observable des threads (running/idle, compteur de tours actifs via `watch`), notifications de changement de statut, `resolve_thread_status`. |
| `config_manager` / `config_manager_service` | `pub(crate)` | `ConfigManager` : chargement/rechargement de la config (couches, cloud bundle, thread config loader), service de mutation de config. |
| `command_exec` | `pub(crate)` | `CommandExecManager` : exécution de commandes interactives PTY (`commandExec/*` : start, write, resize, terminate). |
| `connection_rpc_gate` | `pub(crate)` | `ConnectionRpcGate` : portail par connexion qui empêche le démarrage de nouveaux handlers pendant la fermeture (drain). |
| `request_serialization` | `pub(crate)` | Files de sérialisation des requêtes initialisées (`RequestSerializationQueues`) pour ordonner les requêtes par scope (ex. mutations de config/thread) au lieu de tout paralléliser. |
| `fs_watch` / `skills_watcher` / `mcp_refresh` | `pub(crate)` | Watchers : changements FS (`fs/watch`), rechargement de skills, refresh des serveurs MCP. |
| `fuzzy_file_search` | `pub(crate)` | Sessions de recherche floue de fichiers (`fuzzyFileSearch/*`). |
| `dynamic_tools` | `pub(crate)` | Pont des appels d'outils dynamiques (event cœur → requête serveur→client → réponse réinjectée). |
| `extensions` | `pub(crate)` | Câblage des extensions du cœur côté app-server (spawner d'agents guardian, event sink). |
| `attestation` | `pub(crate)` | Fournisseur d'attestation d'identité de requête (preuve adressée au client). |
| `models` | `pub` (partiel) | `supported_models` : résolution de la liste de modèles exposée par `model/list`. |
| `filters` | `pub(crate)` | Filtres de source de thread (interactif vs sous-agent) pour `thread/list`. |
| `error_code` | **pub** (partiel) | Codes d'erreur JSON-RPC (`INPUT_TOO_LARGE_ERROR_CODE`, `INVALID_PARAMS_ERROR_CODE`) + helpers `invalid_params`/`invalid_request`/`internal_error`. |
| `app_server_tracing` | `pub(crate)` | Construction des spans `tracing` typés par requête. |
| `analytics_utils` | `pub(crate)` | Construction du client d'événements analytics depuis la config. |
| `server_request_error` | `pub(crate)` | Classification des erreurs de requête serveur (ex. transitions de tour). |
| `in_process` | **pub** | Hôte in-process : `start`, `InProcessClientHandle`, `InProcessStartArgs`, `InProcessServerEvent` — runtime app-server sur channels mémoire (pas de socket). |

### Surface publique (`pub use` dans `lib.rs`)

| Réexport / symbole pub | Source |
|------------------------|--------|
| `run_main`, `run_main_with_transport_options` | `lib.rs` (points d'entrée serveur) |
| `AppServerRuntimeOptions`, `PluginStartupTasks` | `lib.rs` |
| `AppServerTransport` | `crate::transport` (← `coder-app-server-transport`) |
| `app_server_control_socket_path` | `crate::transport` |
| `AppServerWebsocketAuthArgs`, `AppServerWebsocketAuthSettings`, `WebsocketAuthCliMode` | `crate::transport::auth` |
| `INPUT_TOO_LARGE_ERROR_CODE`, `INVALID_PARAMS_ERROR_CODE` | `crate::error_code` |
| `in_process` (module entier) | `crate::in_process` |

## 4. Inventaire ciblé (API structurante)

> Inventaire **ciblé** : exhaustivité par-symbole hors de portée pour ~97 k LOC.
> On liste les points d'entrée, les types structurants, et les méthodes JSON-RPC
> repérables. Les processeurs sont `pub(crate)` (consommés par `MessageProcessor`).

### 4.1 Points d'entrée serveur (façade `lib.rs` + bin)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `fn run_main(...)` | **pub** | Démarrage par défaut (stdio, source VSCode, auth par défaut). Délègue à `run_main_with_transport_options`. |
| `fn run_main_with_transport_options(...)` | **pub** | **Cœur du démarrage** : charge la config, init OTEL/state DB, applique la migration personnalité, monte le transport choisi, construit `MessageProcessor`, lance les tâches processor + outbound, gère le drain de redémarrage. |
| `struct AppServerRuntimeOptions` { `plugin_startup_tasks`, `remote_control_enabled`, `install_shutdown_signal_handler` } | **pub** | Options runtime du serveur. |
| `enum PluginStartupTasks` { `Start`, `Skip` } | **pub** | Active/désactive les tâches de démarrage plugins (Skip en test). |
| `enum AppServerTransport` { `Stdio`, `UnixSocket{socket_path}`, `WebSocket{bind_address}`, `Off` } | **pub** (réexport) | Sélection du transport (parse `--listen`). |
| `struct AppServerArgs` (bin) | privé | CLI `clap` du binaire. |
| `enum OutboundControlEvent` { `Opened`, `Closed`, `DisconnectAll` } | privé | Coordination processor → tâche outbound (registre des writers de connexion). |
| `struct ShutdownState`, `enum ShutdownAction`, `enum ShutdownSignal` | privé | Machine d'état du drain de redémarrage gracieux. |

### 4.2 Dispatcher central (`message_processor`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct MessageProcessor` | `pub(crate)` | Détient les ~22 processeurs de domaine + `OutgoingMessageSender`, `SkillsWatcher`, `RequestSerializationQueues`. |
| `MessageProcessor::new(MessageProcessorArgs)` | `pub(crate)` | Construit le `ThreadManager` (via `Arc::new_cyclic`), le `ThreadStore`, et tous les processeurs. |
| `MessageProcessor::process_request(...)` | `pub(crate)` | Point d'entrée d'une requête JSON-RPC brute depuis une connexion. |
| `MessageProcessor::process_client_request(...)` | `pub(crate)` | Variante typée (clients in-process). |
| `handle_client_request` → `dispatch_initialized_client_request` → `handle_initialized_client_request` | privé | Pipeline : `initialize` d'abord, puis garde « initialisé », garde feature expérimentale, file de sérialisation, et **grand `match` ~115 bras** routant vers `self.<domaine>_processor.<méthode>()`. |
| `process_notification`/`process_client_notification`/`process_response`/`process_error` | `pub(crate)` | Traitement des autres types de messages JSON-RPC. |
| `try_attach_thread_listener`, `connection_initialized`, `connection_closed`, `shutdown_threads`, `drain_background_tasks`, `subscribe_running_assistant_turn_count`, `thread_created_receiver` | `pub(crate)` | Hooks de cycle de vie appelés par la boucle de `lib.rs`. |
| `struct ConnectionSessionState` / `InitializedConnectionSessionState` | `pub(crate)` | État par connexion : `rpc_gate`, flags initialisé / API expérimentale / opt-out de notifications, nom & version du client, attestation. |
| `struct MessageProcessorArgs` | `pub(crate)` | Bundle d'injection de dépendances du processeur (config, managers, auth, analytics, state DB, feedback…). |

### 4.3 Processeurs de domaine (`request_processors`) et méthodes JSON-RPC

Chaque processeur est un `struct …RequestProcessor` `pub(crate)` exposant des
méthodes `async fn` une-par-méthode JSON-RPC. Les noms de méthodes du protocole
correspondent aux variantes `ClientRequest::*` du `match` de dispatch.

| Processeur | Méthodes JSON-RPC (variantes `ClientRequest`) gérées |
|-----------|------------------------------------------------------|
| `InitializeRequestProcessor` | `initialize` (+ envoi des notifications d'initialisation par connexion) |
| `ThreadRequestProcessor` | `thread/start`, `thread/resume`, `thread/fork`, `thread/unsubscribe`, `thread/archive`, `thread/unarchive`, `thread/setName`, `thread/metadataUpdate`, `thread/memoryModeSet`, `thread/incrementElicitation`, `thread/decrementElicitation`, `thread/compactStart`, `thread/backgroundTerminalsClean`, `thread/rollback`, `thread/list`, `thread/loadedList`, `thread/search`, `thread/read`, `thread/turnsList`, `thread/turnsItemsList`, `thread/shellCommand`, `thread/approveGuardianDeniedAction`, `getConversationSummary`, `memory/reset` |
| `TurnRequestProcessor` | `turn/start`, `turn/steer`, `turn/interrupt`, `thread/injectItems`, `thread/settingsUpdate`, `thread/realtimeStart`, `thread/realtimeAppendAudio`, `thread/realtimeAppendText`, `thread/realtimeStop`, `thread/realtimeListVoices`, `review/start` |
| `ThreadGoalRequestProcessor` | `thread/goalSet`, `thread/goalGet`, `thread/goalClear` |
| `ConfigRequestProcessor` | `config/read`, `config/requirementsRead`, `config/valueWrite`, `config/batchWrite`, `experimentalFeature/enablementSet`, `modelProvider/capabilitiesRead` |
| `CatalogRequestProcessor` | `model/list`, `experimentalFeature/list`, `permissionProfile/list`, `collaborationMode/list`, `skills/list`, `skills/extraRootsSet`, `skills/configWrite`, `hooks/list`, `mockExperimentalMethod`, `getConversationSummary` (catalogue/listings) |
| `AccountRequestProcessor` | `account/login`, `account/logout`, `account/cancelLogin`, `account/get`, `account/getAuthStatus`, `account/getRateLimits`, `account/sendAddCreditsNudgeEmail` |
| `McpRequestProcessor` | `mcpServer/oauthLogin`, `mcpServer/refresh`, `mcpServer/statusList`, `mcpResource/read`, `mcpServer/toolCall` |
| `FsRequestProcessor` | `fs/readFile`, `fs/writeFile`, `fs/createDirectory`, `fs/getMetadata`, `fs/readDirectory`, `fs/remove`, `fs/copy`, `fs/watch`, `fs/unwatch` |
| `GitRequestProcessor` | `git/diffToRemote` |
| `SearchRequestProcessor` | `fuzzyFileSearch`, `fuzzyFileSearch/sessionStart`, `fuzzyFileSearch/sessionUpdate`, `fuzzyFileSearch/sessionStop` |
| `CommandExecRequestProcessor` | `oneOffCommandExec`, `commandExec/*` (start/write/resize/terminate) |
| `ProcessExecRequestProcessor` | exécution de processus (process exec) |
| `EnvironmentRequestProcessor` | `environment/add` |
| `PluginRequestProcessor` (`plugins`) | `plugin/list`, `plugin/installed`, `plugin/read`, `plugin/skillRead`, `plugin/install`, `plugin/uninstall`, `pluginShare/{save,updateTargets,list,checkout,delete}` |
| `MarketplaceRequestProcessor` | `marketplace/add`, `marketplace/remove`, `marketplace/upgrade` |
| `AppsRequestProcessor` | `apps/list` |
| `FeedbackRequestProcessor` | `feedback/upload` (+ doctor report) |
| `ExternalAgentConfigRequestProcessor` | `externalAgentConfig/detect`, `externalAgentConfig/import` |
| `RemoteControlRequestProcessor` | `remoteControl/{enable,disable,statusRead,pairingStart,clientsList,clientsRevoke}` |
| `WindowsSandboxRequestProcessor` | `windowsSandbox/readiness`, `windowsSandbox/setupStart` |

> Le `match` de dispatch compte **115 bras `ClientRequest::`** ; la table ci-dessus
> regroupe par processeur. Les noms exacts de méthode sur le fil sont définis
> dans `coder-app-server-protocol` (variantes `ClientRequest`).

### 4.4 Émission sortante & streaming (`outgoing_message`, `bespoke_event_handling`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct OutgoingMessageSender` | `pub(crate)` | Émetteur central : `send_response`, `send_error`, `send_server_notification` (globale), `send_server_notification_to_connections` (ciblée), `send_request`/`send_request_to_connections` (serveur→client + suivi des réponses), `cancel_requests_for_thread`, `register_request_context`. |
| `struct ThreadScopedOutgoingMessageSender` | `pub(crate)` | Émetteur restreint aux connexions abonnées à un thread donné (utilisé par le listener). |
| `struct RequestContext`, `struct ConnectionRequestId` | `pub(crate)` | Contexte de requête (span, trace W3C) et identité (connexion + id de requête). |
| `enum OutgoingEnvelope` | `pub(crate)` | Enveloppe routée vers la tâche outbound. |
| `fn apply_bespoke_event_handling(...)` | `pub(crate)` | **Traducteur d'events** : `match` sur `EventMsg` → `ServerNotification` (`TurnStarted`, `TurnCompleted`, `ItemStarted`, `ItemCompleted`, `Error`, `TokenCount`, `GuardianWarning`, `DeprecationNotice`, realtime, MCP startup…) **ou** requête serveur→client (`ApplyPatchApprovalRequest`, `ExecApprovalRequest`, `RequestPermissions`, `ElicitationRequest`, `RequestUserInput`, `DynamicToolCallRequest`). |
| `fn maybe_emit_hook_prompt_item_completed(...)` | `pub(crate)` | Émission ciblée d'item completed pour les hooks quand les raw events sont désactivés. |

### 4.5 État de thread & listeners (`thread_state`, `thread_status`, `thread_lifecycle`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ThreadStateManager` | `pub(crate)` | Gère le mapping connexion↔thread : abonnements, ids abonnés, `try_ensure_connection_subscribed`, `unsubscribe_connection_from_thread`, `remove_connection`, `has_subscribers`, `subscribe_to_has_connections`. |
| `struct ThreadState` | `pub(crate)` | État serveur d'un thread : listener courant (génération), commande de listener, opt-in raw events, snapshot du tour actif, settings. |
| `enum ThreadListenerCommand` | `pub(crate)` | Commandes pilotant la tâche listener (resume, unsubscribe, etc.). |
| `fn resolve_server_request_on_thread_listener(...)` | `pub(crate)` | Résout une requête serveur→client (approbation/élicitation) sur le listener du thread. |
| `struct ThreadWatchManager` | `pub(crate)` | Statut observable des threads : upsert/remove, `note_turn_started/completed/interrupted`, `note_permission_requested`, `running_turn_count` + `subscribe_running_turn_count` (alimente le drain de redémarrage). |
| `struct ListenerTaskContext` | `pub(super)` | Bundle passé à la tâche listener (managers, outgoing, watcher, permit, coder_home). |
| `ensure_conversation_listener` / `ensure_listener_task_running` | `pub(super)` | Démarre/garantit la **tâche listener par thread** (boucle `select!` sur `next_event` + commandes + déclencheur d'unload). |
| `unload_thread_without_subscribers` / `wait_for_thread_shutdown` | `pub(super)` | Décharge un thread idle sans abonné (annule requêtes en attente, shutdown borné, `ThreadClosed`). |

### 4.6 Hôte in-process (`in_process`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `fn start(InProcessStartArgs) -> IoResult<InProcessClientHandle>` | **pub** | Démarre le runtime app-server sur channels mémoire et effectue le handshake `initialize`/`initialized` en interne. |
| `struct InProcessStartArgs` | **pub** | Configuration de démarrage in-process. |
| `struct InProcessClientHandle` | **pub** | Poignée client : `request`, `notify`, `respond_to_server_request`, `fail_server_request`, `next_event`, `shutdown`, `sender`. |
| `struct InProcessClientSender` | **pub** | Émetteur clonable (request/notify/respond/fail) découplé du handle. |
| `enum InProcessServerEvent` | **pub** | Events consommables par l'embedder (notifications/requêtes serveur). |

### 4.7 Briques transverses

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ConnectionRpcGate` | `pub(crate)` | Portail par connexion : ferme l'admission de nouveaux handlers pendant le drain, laisse finir ceux déjà partis. |
| `struct RequestSerializationQueues`, `enum RequestSerializationQueueKey`, `enum RequestSerializationAccess`, `struct QueuedInitializedRequest` | `pub(crate)` | Sérialisation ordonnée des requêtes par scope (lecteurs/écrivains) au lieu d'un spawn parallèle systématique. |
| `struct ConfigManager` | `pub(crate)` | Chargement/rechargement de config (couches, cloud bundle, thread config loader). |
| `struct CommandExecManager` | `pub(crate)` | Sessions PTY interactives (`commandExec/*`). |
| `struct FsWatchManager` / `struct SkillsWatcher` | `pub(crate)` | Watchers FS / skills émettant des notifications. |
| `struct FuzzyFileSearchSession` | `pub(crate)` | Session de recherche floue incrémentale. |
| `route_outgoing_envelope(...)` | `pub(crate)` | Routage d'un message sortant vers les writers de connexion (avec opt-out de notifications). |
| `INPUT_TOO_LARGE_ERROR_CODE`, `INVALID_PARAMS_ERROR_CODE` | **pub** | Codes d'erreur JSON-RPC ; helpers `invalid_params`/`invalid_request`/`internal_error`. |

## 5. Diagramme — carte des sous-systèmes

```mermaid
graph TD
    subgraph entry["Démarrage (lib.rs + bin)"]
        MAIN["main.rs (clap)"]
        RUN["run_main_with_transport_options"]
        SHUT["ShutdownState (drain gracieux)"]
    end

    subgraph transport["Transport"]
        TR["AppServerTransport (stdio / ws / unix / off)"]
        ACC["accepteurs (coder-app-server-transport)"]
        ROUTE["route_outgoing_envelope"]
    end

    subgraph dispatch["Dispatch protocole"]
        MP["MessageProcessor (match ~115 bras)"]
        GATE["ConnectionRpcGate + RequestSerializationQueues"]
        SESS["ConnectionSessionState"]
    end

    subgraph procs["Processeurs de domaine"]
        THP["ThreadRequestProcessor"]
        TUP["TurnRequestProcessor"]
        CFP["ConfigRequestProcessor"]
        MCP["McpRequestProcessor"]
        ACP["AccountRequestProcessor"]
        OTH["fs · git · plugins · apps · search · catalog · remote_control · windows_sandbox · ..."]
    end

    subgraph stream["Threads & streaming"]
        TSM["ThreadStateManager"]
        TWM["ThreadWatchManager"]
        LIS["tâche listener / thread"]
        BESPOKE["apply_bespoke_event_handling"]
        OUT["OutgoingMessageSender"]
    end

    CORE["coder-core : ThreadManager / CoderThread"]

    MAIN --> RUN --> TR --> ACC
    RUN --> MP
    RUN --> SHUT
    ACC --> MP
    MP --> GATE --> SESS
    MP --> THP & TUP & CFP & MCP & ACP & OTH
    THP --> TSM
    TUP --> CORE
    THP --> CORE
    TSM --> LIS
    LIS -->|"next_event"| CORE
    LIS --> BESPOKE --> OUT
    BESPOKE --> TWM
    OUT --> ROUTE --> ACC
```

## 6. Diagramme — flux de traitement d'une requête

```mermaid
flowchart TD
    A["Client"] -->|"JSON-RPC Request"| ACC["acceptor transport"]
    ACC -->|"TransportEvent::IncomingMessage"| LOOP["boucle processor (lib.rs)"]
    LOOP --> PR["MessageProcessor::process_request"]
    PR --> INIT{"méthode = initialize ?"}
    INIT -->|"oui"| IP["InitializeRequestProcessor::initialize"]
    IP --> NOTIF["notifications d'init + connection_initialized"]
    INIT -->|"non"| G1{"connexion initialisée ?"}
    G1 -->|"non"| ERR1["erreur invalid_request"]
    G1 -->|"oui"| G2{"feature expérimentale requise ?"}
    G2 -->|"manquante"| ERR2["erreur invalid_request"]
    G2 -->|"ok"| QUEUE{"scope de sérialisation ?"}
    QUEUE -->|"oui"| SQ["RequestSerializationQueues::enqueue"]
    QUEUE -->|"non"| SPAWN["tokio::spawn"]
    SQ --> DISP["dispatch match ~115 bras"]
    SPAWN --> DISP
    DISP --> PROC["self.<domaine>_processor.<méthode>()"]
    PROC --> RES{"résultat"}
    RES -->|"Ok(payload)"| SR["OutgoingMessageSender::send_response"]
    RES -->|"Err"| SE["OutgoingMessageSender::send_error"]
    SR --> RT["route_outgoing_envelope → writer"]
    SE --> RT
    RT --> A
```

## 7. Diagramme — séquence d'un turn (envoi d'un tour)

```mermaid
sequenceDiagram
    participant Client as "Client (TUI / VS Code)"
    participant Proc as "MessageProcessor"
    participant Turn as "TurnRequestProcessor"
    participant Core as "coder-core (CoderThread)"
    participant Lis as "tâche listener (thread_lifecycle)"
    participant Out as "OutgoingMessageSender"

    Client->>Proc: "ClientRequest::TurnStart { thread_id, input }"
    Proc->>Turn: "turn_start(request_id, params)"
    Turn->>Core: "CoderThread::submit(Op::UserInput)"
    Turn-->>Client: "TurnStartResponse (turn_id)"

    loop "streaming d'events"
        Lis->>Core: "CoderThread::next_event()"
        Core-->>Lis: "EventMsg (delta / item / approbation)"
        Lis->>Lis: "apply_bespoke_event_handling(event)"
        alt "event de progression"
            Lis->>Out: "ServerNotification::ItemStarted / ItemCompleted"
            Out-->>Client: "notification (connexions abonnées)"
        else "approbation requise"
            Lis->>Out: "ServerRequest (ExecApprovalRequest / FileChange / Permissions)"
            Out-->>Client: "server request"
            Client-->>Out: "réponse d'approbation"
            Out->>Core: "Op::ExecApproval(decision)"
        end
    end

    Core-->>Lis: "EventMsg::TurnComplete"
    Lis->>Out: "ServerNotification::TurnCompleted"
    Out-->>Client: "turn/completed"
```

## 8. Points d'attention

- **Surface publique minimale, cœur `pub(crate)`.** L'API exportée se résume à
  `run_main*`, `AppServerTransport`, l'API `in_process`, quelques codes d'erreur
  et types d'auth. Tout le reste (processeurs, dispatch, listeners) est
  `pub(crate)` : la crate est un **binaire-bibliothèque**, pas une API de
  bibliothèque réutilisable. Le contrat externe stable est le **protocole**
  (`coder-app-server-protocol`), pas les types Rust.

- **Deux boucles coordonnées sans état partagé mutable.** `lib.rs` sépare la
  boucle *processor* (traitement entrant, dispatch) de la boucle *outbound*
  (écritures potentiellement lentes par connexion). Elles communiquent via
  `OutboundControlEvent` (`Opened`/`Closed`/`DisconnectAll`) ; l'outbound tient
  le registre des writers. Ce découplage évite qu'une écriture lente bloque le
  dispatch.

- **Une tâche listener par thread.** Le streaming d'events n'est pas dans la
  boucle principale : `ensure_listener_task_running` (dans `thread_lifecycle.rs`)
  spawn une tâche dédiée par thread qui `select!` sur `next_event()`, les
  commandes de listener, et un déclencheur d'unload. La **génération** de
  listener (`listener_generation`) évite qu'un listener périmé écrase l'état
  d'un nouveau. Attention aux verrous : `ThreadState` est derrière
  `Mutex`, et le listener prend/relâche ce lock à chaque event.

- **Le mapping `EventMsg → protocole` est concentré.** `apply_bespoke_event_handling`
  (`bespoke_event_handling.rs`, ~1400 lignes) est le **seul** endroit qui
  traduit les events du cœur en notifications/requêtes serveur. C'est le point
  de couplage critique avec `coder-core` et `coder-app-server-protocol` : toute
  nouvelle variante d'`EventMsg` doit y être mappée (un `match` exhaustif),
  sinon elle est silencieusement ignorée.

- **Sérialisation sélective des requêtes.** Toutes les requêtes ne sont pas
  parallélisées : `serialization_scope()` peut router une requête vers une file
  ordonnée (`RequestSerializationQueues`) — typiquement les mutations de config
  ou d'un thread — pour préserver l'ordre. Le reste est `tokio::spawn` libre.

- **Drain de redémarrage gracieux.** `ShutdownState` distingue SIGTERM/Ctrl-C
  (`Forceable`) de SIGHUP (`GracefulOnly`). Sur signal, le serveur arrête
  d'accepter de nouvelles connexions mais **continue d'accepter des requêtes**
  jusqu'à ce qu'aucun tour assistant ne tourne (`subscribe_running_assistant_turn_count`).
  Un second signal force l'arrêt. Le drain n'est actif **qu'en mode multi-client**
  (websocket/unix) ; en stdio (`single_client_mode`), le serveur s'arrête quand
  la connexion se ferme. Le `ConnectionRpcGate` ferme proprement l'admission.

- **Unload des threads idle.** Un thread sans abonné et idle est déchargé
  automatiquement (`unload_thread_without_subscribers`) : annulation des
  requêtes serveur→client en attente, shutdown borné (10 s), puis `ThreadClosed`.
  `pending_thread_unloads` empêche les doubles unloads concurrents.

- **`ThreadManager` construit en cycle.** `MessageProcessor::new` utilise
  `Arc::new_cyclic` pour le `ThreadManager` car les extensions (spawner d'agents
  guardian) ont besoin d'une `Weak` référence au manager lui-même. Le
  `ThreadStore` est **intentionnellement process-scopé** : un reload de config
  ne doit pas déplacer un thread déjà démarré vers un autre backend de
  persistance (commentaire in-code explicite).

- **Configuration & démarrage non triviaux.** `run_main_with_transport_options`
  fait beaucoup en séquence : double chargement de config (préchauffage du cloud
  bundle puis chargement effectif), init OTEL + state DB SQLite (bloquant si
  échec), migration de personnalité (peut recharger la config), collecte des
  warnings de config (exec-policy, projets non trustés, bwrap…) émis en
  `ConfigWarningNotification`. Les échecs de préchargement en mode non-strict
  retombent sur la config par défaut avec warning ; un `TODO` in-code questionne
  si ces échecs devraient bloquer le démarrage.

- **Auth & remote control optionnels.** L'auth websocket (`AppServerWebsocketAuthSettings`)
  n'est pertinente qu'en transport ws/unix. Le remote control n'est activé que
  si la state DB SQLite est disponible (sinon désactivé avec erreur loguée).

- **Hôte in-process = même contrat, sans socket.** `in_process` réutilise
  `MessageProcessor` et le routage outbound sur des channels mémoire : les
  requêtes sont des `ClientRequest` typés mais les réponses repassent par le
  même envelope JSON-RPC, pour garder l'alignement avec le transport réseau
  (pas de second contrat d'exécution).

- **Tests massifs hors `src/`.** Sur les 154 fichiers / ~97 k LOC, ~86 fichiers
  vivent dans `tests/` (intégration via `app_test_support` / `core_test_support`,
  `wiremock`, `rmcp` serveur). Le code de production (`src/`) fait ~68 fichiers /
  ~40 k LOC. La navigation par grep reste indispensable : `message_processor.rs`,
  `bespoke_event_handling.rs` et `thread_processor.rs` sont les plus volumineux.
