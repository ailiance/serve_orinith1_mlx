# coder-app-server-test-client

> Outil de test en ligne de commande (binaire + bibliothèque) permettant
> d'exercer manuellement et programmatiquement le protocole JSON-RPC de
> l'app-server (stdio ou WebSocket), notamment les flux d'approbation, de login,
> d'élicitation et le scénario de pause de timeout.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib + bin |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) ; tests lib désactivés (`test = false`) |

---

## 1. Rôle et responsabilité

`coder-app-server-test-client` est un **harness de test manuel et d'intégration**
pour l'app-server. Il expose :

- Un **binaire CLI** (`coder-app-server-test-client`) avec ~15 sous-commandes
  `clap` couvrant toute la surface du protocole : envoi de messages (v1 et v2),
  approbations de commandes et de patches, login OAuth, rate-limits, liste de
  modèles et threads, gestion de l'élicitation, scénario de pause de timeout
  en conditions réelles.
- Une **fonction `run()`** publique utilisée par `coder-cli` pour les tests
  d'intégration, et une fonction `send_message_v2` directement appelable depuis
  d'autres crates de test.
- Un **client synchrone** (`CoderClient`) capable de se connecter via stdio
  (spawn d'un sous-processus `coder app-server`) ou via WebSocket TCP.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas le protocole de l'app-server (c'est `coder-app-server-protocol`).
- Elle n'effectue aucune assertion automatique (sauf pour les scénarios
  `trigger-zsh-fork-multi-cmd-approval` et `live-elicitation-timeout-pause` qui
  contiennent des vérifications programmatiques et retournent des erreurs).
- Elle n'est pas utilisée en production.

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-app-server-protocol` — tous les types JSON-RPC : `ClientRequest`,
    `ServerNotification`, `ServerRequest`, `ThreadItem`, `TurnStartParams`,
    `InitializeParams`, `CommandExecutionRequestApprovalParams`, etc.
  - `coder-core` — `Config::load_with_cli_overrides`, `otel_init::build_provider`.
  - `coder-otel` — `OtelProvider`, `current_span_w3c_trace_context`.
  - `coder-protocol` — `openai_models::ReasoningEffort`, `protocol::W3cTraceContext`.
  - `coder-utils-cli` — `CliConfigOverrides`.
- **Dépendances externes notables** :
  - `clap` (features `derive`, `env`) — CLI.
  - `tungstenite` — WebSocket synchrone pour `CoderClient::WebSocket`.
  - `tokio` (feature `rt`) — runtime current-thread pour `main`.
  - `tracing` + `tracing-subscriber` — instrumentation OTEL.
  - `url` — parsing d'URL WebSocket.
  - `uuid` (feature `v4`) — génération des `RequestId`.
  - `serde` / `serde_json` — sérialisation JSON-RPC.
- **Crates dépendantes** : `coder-cli` (via la fonction `send_message_v2`
  et le binaire dans les tests d'intégration).

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `main.rs` | — | Point d'entrée binaire : runtime Tokio current-thread + appel `run()`. |
| `lib.rs` (racine) | — | Toute la logique : CLI `clap`, `CoderClient`, gestion du transport, sous-commandes, `send_message_v2` publique, helpers tracing/OTEL. |

La crate n'a qu'un seul module fonctionnel (`lib.rs`, ~2 238 lignes) ; tout est
colocalisé pour faciliter l'utilisation ad-hoc.

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Cli` | privé | Struct clap racine : `coder_bin?`, `url?`, `config_overrides`, `dynamic_tools?`, `command: CliCommand`. |
| `enum CliCommand` | privé | 15 variantes de sous-commandes : `Serve`, `SendMessage`, `SendMessageV2`, `ResumeMessageV2`, `ThreadResume`, `Watch`, `TriggerCmdApproval`, `TriggerPatchApproval`, `NoTriggerCmdApproval`, `SendFollowUpV2`, `TriggerZshForkMultiCmdApproval`, `TestLogin`, `GetAccountRateLimits`, `ModelList`, `ThreadList`, `ThreadIncrementElicitation`, `ThreadDecrementElicitation`, `LiveElicitationTimeoutPause`. |
| `enum Endpoint` | privé | `SpawnCodex(PathBuf)` ou `ConnectWs(String)` — source de connexion au transport. |
| `struct BackgroundAppServer` | privé | App-server lancé en arrière-plan pour les tests WebSocket : `process: Child`, `url: String`. Arrêt automatique dans `Drop`. |
| `struct SendMessagePolicies<'a>` | privé | Paramètres communs d'approbation pour les scénarios V2 : `command_name`, `experimental_api`, `approval_policy?`, `sandbox_policy?`, `dynamic_tools`. |
| `enum ClientTransport` | privé | `Stdio { child, stdin?, stdout }` ou `WebSocket { url, socket }`. |
| `struct CoderClient` | privé | Client synchrone JSON-RPC. Champs : `transport`, `pending_notifications: VecDeque`, état de suivi des approbations et de l'élicitation (`command_approval_behavior`, `command_approval_count`, `command_approval_item_ids`, `command_execution_statuses`, `command_execution_outputs`, `command_output_stream`, `command_item_started`, `helper_done_seen`, `turn_completed_before_helper_done`, `unexpected_items_before_helper_done`, `last_turn_status`, `last_turn_error_message`). |
| `enum CommandApprovalBehavior` | privé | `AlwaysAccept` ou `AbortOn(usize)` — politique d'approbation des commandes. |
| `struct TestClientTracing` | privé | Garde de durée de vie de l'`OtelProvider` + flag `traces_enabled`. |
| `enum TraceSummary` | privé | `Enabled { url }` ou `Disabled` — résumé du lien Datadog. |

### 4.2 Fonctions et méthodes

**Fonctions publiques**

| Signature | Module | Rôle |
|-----------|--------|------|
| `async fn run() -> Result<()>` | `lib` | Point d'entrée principal : parse CLI et dispatch vers la sous-commande. |
| `async fn send_message_v2(coder_bin, config_overrides, user_message, dynamic_tools) -> Result<()>` | `lib` | Entrée directe pour les tests d'intégration externes (spawn stdio + thread/start + turn/start + stream). |

**Fonctions privées notables**

| Signature | Rôle |
|-----------|------|
| `fn serve(coder_bin, config_overrides, listen, kill) -> Result<()>` | Lance `coder app-server` via `nohup sh -c` en arrière-plan, log dans `/tmp/coder-app-server-test-client/`. |
| `fn kill_listeners_on_same_port(listen) -> Result<()>` | Tue via `lsof` + `kill`/`kill -9` les processus écoutant sur le même port. |
| `async fn send_message_v2_with_policies(endpoint, config_overrides, message, policies) -> Result<()>` | Orchestre le flux complet V2 : initialize → thread/start → turn/start → stream_turn. |
| `async fn trigger_zsh_fork_multi_cmd_approval(…) -> Result<()>` | Teste les approbations multiples sur un fork zsh ; vérifie les compteurs d'approbation et statuts d'exécution. |
| `fn live_elicitation_timeout_pause(…) -> Result<()>` | Harness temps-réel : prouve que la pause d'élicitation empêche un timeout de 10 s de tuer un script de 15 s. |
| `async fn with_client(command_name, endpoint, config_overrides, f) -> Result<T>` | Wrapper générique : initialise le tracing OTEL, crée un `CoderClient`, exécute la closure, affiche le lien Datadog. |
| `fn thread_increment_elicitation(url, thread_id) -> Result<()>` | Incrémente le compteur d'élicitation sur un thread existant (connexion WebSocket partagée). |
| `fn thread_decrement_elicitation(url, thread_id) -> Result<()>` | Décrémente le compteur d'élicitation. |

**Méthodes `CoderClient`**

| Signature | Rôle |
|-----------|------|
| `fn connect(endpoint, config_overrides) -> Result<Self>` | Spawn stdio ou connexion WebSocket TCP (retry 10 s). |
| `fn initialize() -> Result<InitializeResponse>` | Handshake : envoie `initialize` (experimental_api=true) + `initialized`. |
| `fn thread_start(params) -> Result<ThreadStartResponse>` | JSON-RPC `thread/start`. |
| `fn thread_resume(params) -> Result<ThreadResumeResponse>` | JSON-RPC `thread/resume`. |
| `fn turn_start(params) -> Result<TurnStartResponse>` | JSON-RPC `turn/start`. |
| `fn stream_turn(thread_id, turn_id) -> Result<()>` | Consomme les notifications jusqu'à `turn/completed` pour le turn demandé ; gère les approbations serveur (`CommandExecution`, `FileChange`). |
| `fn stream_notifications_forever() -> Result<()>` | Boucle infinie de lecture des notifications (commandes `watch`, `thread-resume`). |
| `fn handle_server_request(request) -> Result<()>` | Dispatche les requêtes serveur : approbations commandes / fichiers. |
| `fn handle_command_execution_request_approval(request_id, params) -> Result<()>` | Accept ou Cancel selon `CommandApprovalBehavior`, incrémente les compteurs. |
| `fn approve_file_change_request(request_id, params) -> Result<()>` | Toujours Accept. |
| `fn wait_for_account_login_completion(login_id) -> Result<AccountLoginCompletedNotification>` | Attend la notification `account/login/completed` pour un `login_id` donné. |

### 4.3 Constantes / statiques

| Symbole | Valeur / Rôle |
|---------|---------------|
| `NOTIFICATIONS_TO_OPT_OUT` | `["command/exec/outputDelta", "item/agentMessage/delta", "item/plan/delta", "item/fileChange/outputDelta", "item/reasoning/summaryTextDelta", "item/reasoning/textDelta"]` — notifications à désactiver dans `InitializeCapabilities`. |
| `APP_SERVER_GRACEFUL_SHUTDOWN_TIMEOUT` | `5 s` — délai d'arrêt gracieux dans `Drop`. |
| `APP_SERVER_GRACEFUL_SHUTDOWN_POLL_INTERVAL` | `100 ms` |
| `DEFAULT_ANALYTICS_ENABLED` | `true` |
| `OTEL_SERVICE_NAME` | `"coder-app-server-test-client"` |
| `TRACE_DISABLED_MESSAGE` | Message affiché quand le tracing n'est pas configuré. |

### 4.4 API publique exportée (`pub use`)

Aucun réexport. Seules `run()` et `send_message_v2()` sont `pub`.

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_app_server_test_client"]
        MAIN["main.rs\nruntime Tokio current-thread\nrun()"]
        LIB["lib.rs\nCLI clap · CoderClient\nsend_message_v2 · run\nwith_client · TestClientTracing"]

        subgraph transport["Transport"]
            STDIO["ClientTransport::Stdio\n(spawn coder app-server)"]
            WS["ClientTransport::WebSocket\n(tungstenite TCP sync)"]
        end

        subgraph commands["Sous-commandes"]
            CMD1["serve · watch"]
            CMD2["send-message-v2\nresume-message-v2\nsend-follow-up-v2"]
            CMD3["trigger-cmd-approval\ntrigger-patch-approval\nno-trigger-cmd-approval"]
            CMD4["trigger-zsh-fork-multi-cmd-approval"]
            CMD5["test-login\nget-account-rate-limits\nmodel-list\nthread-list"]
            CMD6["thread-increment-elicitation\nthread-decrement-elicitation\nlive-elicitation-timeout-pause"]
        end
    end

    MAIN --> LIB
    LIB --> STDIO
    LIB --> WS
    LIB --> CMD1 & CMD2 & CMD3 & CMD4 & CMD5 & CMD6

    crate -.->|"types JSON-RPC"| ASP["coder-app-server-protocol"]
    crate -.->|"Config · otel_init"| CORE["coder-core"]
    crate -.->|"OtelProvider"| OTEL["coder-otel"]
    crate -.->|"ReasoningEffort · W3cTraceContext"| PROTO["coder-protocol"]
    crate -.->|"CliConfigOverrides"| UCLI["coder-utils-cli"]
```

---

## 6. Diagramme de flux (scénario `send-message-v2`)

```mermaid
flowchart TD
    A["send-message-v2\n(user_message)"] --> B["with_client()"]
    B --> C["TestClientTracing::initialize()"]
    C --> D["CoderClient::connect()\n(spawn stdio ou WebSocket)"]
    D --> E["client.initialize()\ninitialize + initialized"]
    E --> F["client.thread_start()\nthread/start"]
    F --> G["client.turn_start()\nturn/start\n(+ approval_policy, sandbox_policy, dynamic_tools)"]
    G --> H["client.stream_turn()"]

    subgraph "stream_turn loop"
        H --> I["next_notification()"]
        I --> J{"ServerNotification ?"}
        J -->|"AgentMessageDelta"| K["print delta"]
        J -->|"CommandExecutionOutputDelta"| L["print + note_helper_output"]
        J -->|"ItemStarted / ItemCompleted"| M["print + track command status"]
        J -->|"TurnCompleted (turn_id match)"| N["→ break"]
        J -->|"server Request: CommandExecution approval"| O["handle_command_execution_request_approval\n→ Accept / Cancel"]
        J -->|"server Request: FileChange approval"| P["approve_file_change_request\n→ Accept"]
        K & L & M & O & P --> I
    end

    N --> Q["print_trace_summary()"]
```

---

## 7. Diagramme de séquence (scénario `live-elicitation-timeout-pause`)

```mermaid
sequenceDiagram
    participant Harness as "live_elicitation_timeout_pause"
    participant Server as "app-server (WebSocket)"
    participant Helper as "live_elicitation_hold.sh"
    participant EliClient as "thread-increment-elicitation\n(sous-processus séparé)"

    Harness->>Server: initialize + thread/start (model)
    Harness->>Server: turn/start (AskForApproval::Never, DangerFullAccess)\nprompt: exec_command → shell script

    Server->>Helper: exécution du script
    Helper->>EliClient: APP_SERVER_TEST_CLIENT_BIN thread-increment-elicitation
    EliClient->>Server: thread/increment_elicitation
    Note over Helper: sleep hold_seconds (ex. 15s)

    Server-->>Harness: item/started (CommandExecution)
    Server-->>Harness: command/exec/outputDelta (streaming)

    Helper->>EliClient: thread-decrement-elicitation
    EliClient->>Server: thread/decrement_elicitation

    Server-->>Harness: item/completed (CommandExecution Completed)
    Server-->>Harness: turn/completed (status: Completed)

    Harness->>Server: thread/decrement_elicitation (cleanup)
    Harness->>Harness: vérifier elapsed >= hold_seconds-1\n+ helper_done_seen + last_turn_status == Completed
```

---

## 8. Points d'attention

- **Transport synchrone** : `CoderClient` utilise `tungstenite` synchrone (non
  Tokio) pour la variante WebSocket, et `std::io::BufReader` pour stdio. Cela
  simplifie le code mais interdit l'utilisation dans un contexte Tokio multi-thread
  (thread de spawn, `tokio::spawn`). Le runtime est `current_thread`.

- **Opt-out des notifications delta** : `InitializeCapabilities.opt_out_notification_methods`
  exclut les six variantes de delta verbeux pour alléger la sortie console ; cela
  masque les notifications dans `stream_notifications_forever` pour `watch`.

- **Vérifications programmatiques dans `TriggerZshForkMultiCmdApproval`** : le
  scénario vérifie qu'un seul item de commande a reçu au moins `min_approvals`
  approbations et que le statut final correspond à la politique (`abort_on`).
  C'est le seul sous-commande avec des assertions de correction (hormis
  `live-elicitation-timeout-pause`).

- **Scénario `live-elicitation-timeout-pause` fragile** : il fait intervenir deux
  processus séparés (le harness et le script shell qui lance lui-même le binaire
  test-client pour incrémenter l'élicitation), un timer réseau, et une validation
  temporelle (`elapsed >= hold_seconds - 1`). Les échecs peuvent être dus à la
  lenteur du modèle plutôt qu'à un bug protocol.

- **Pas de tests unitaires** : `[lib] test = false` — la crate ne contient aucun
  test automatisé. Toute la couverture passe par les tests d'intégration de
  `coder-cli` qui spawn ce binaire.

- **`BackgroundAppServer::Drop`** : l'arrêt gracieux via `try_wait` / `kill` est
  best-effort et n'attend pas la fin du processus après `kill`.

- **Traceparent Datadog** : `trace_url_from_context` extrait l'identifiant de
  trace W3C et construit une URL `go/trace/<trace_id>` (lien interne Datadog).
  Affiché systématiquement en fin de commande même si désactivé.
