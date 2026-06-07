# coder-app-server-daemon

> Gestion du cycle de vie du processus `app-server` sur Unix : démarrage, arrêt,
> redémarrage, bootstrap, mise à jour automatique et pilotage du contrôle distant,
> via des fichiers PID persistants et un verrou d'opération.

| | |
|---|---|
| **Couche** | 16 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-app-server-daemon` offre à `coder-cli` un ensemble de fonctions `async`
permettant de piloter le processus `app-server` (le serveur WebSocket qui tourne
en arrière-plan sur la machine de l'utilisateur). Ses responsabilités sont :

- **Cycle de vie** : `start`, `restart`, `stop`, `version` — avec détection
  d'un process déjà actif, poll de disponibilité sur la socket de contrôle, et
  message d'erreur contextuel (version daemon + queue des dernières lignes stderr).
- **Bootstrap** : première installation complète — démarre `app-server` *et* le
  processus `pid-update-loop` (updater).
- **Contrôle distant** (`remoteControl`) : active ou désactive le flag
  `--remote-control` et attend la confirmation de connexion via le protocole
  JSON-RPC `remoteControl/enable` + notification `remoteControl/status/changed`.
- **Boucle de mise à jour** (`update_loop`) : télécharge `install.sh` depuis
  `chatgpt.com/coder/install.sh`, l'exécute dans un shell, détecte si le binaire
  géré a changé (SHA-256), et redémarre l'app-server + se re-exec si nécessaire.
- **Isolation Unix** : chaque processus enfant est séparé de la session courante
  via `setsid()` ; les signaux sont `SIGTERM` puis `SIGKILL` après la période de
  grâce.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas le protocole JSON-RPC de l'app-server (c'est
  `coder-app-server-protocol`).
- Elle ne gère pas la configuration utilisateur ni les sessions agent.
- Elle ne fonctionne pas sur Windows (garde `ensure_supported_platform`).

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-app-server-protocol` — types JSON-RPC : `InitializeParams`,
    `InitializeResponse`, `RemoteControlEnableResponse`,
    `RemoteControlConnectionStatus`, `RemoteControlStatusChangedNotification`, etc.
  - `coder-app-server-transport` — `app_server_control_socket_path` (résolution
    du chemin UDS de contrôle depuis `AILIANCE_CODER_HOME`).
  - `coder-uds` — `UnixStream` (connexion à la socket de contrôle).
  - `coder-utils-home-dir` — `find_coder_home` (résolution de `AILIANCE_CODER_HOME`).
- **Dépendances externes notables** :
  - `anyhow` — gestion d'erreur narrative avec contexte.
  - `libc` — `flock`, `kill`, `SIGTERM`, `SIGKILL`, `setsid`, `kill(0, …)`.
  - `reqwest` (feature `rustls-tls`) — téléchargement de `install.sh` dans
    `update_loop`.
  - `sha2` — empreinte SHA-256 du binaire géré (`ExecutableIdentity`).
  - `serde` / `serde_json` — `PidRecord`, `DaemonSettings`, sorties JSON.
  - `tokio` (features `fs`, `io-util`, `macros`, `process`, `rt-multi-thread`,
    `signal`, `time`) — I/O asynchrone, `Command::spawn`, signaux Unix.
  - `tokio-tungstenite` — WebSocket asynchrone vers la socket de contrôle.
  - `futures` — `FutureExt::now_or_never` dans l'update loop.
- **Crates dépendantes** : `coder-cli` (unique consommateur connu).

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique : constantes de timing, types `pub`, fonctions `pub async`, struct privée `Daemon`, helpers `try_lock_file` / `restart_decision` / `should_reexec_updater`. |
| `backend/mod.rs` | `mod backend` (privé) | Réexporte `PidBackend`, définit `BackendKind` (pub), `BackendPaths` (pub(crate)), et les deux constructeurs `pid_backend` / `pid_update_loop_backend`. |
| `backend/pid.rs` | `mod pid` (privé) | Gestion bas niveau du fichier PID : `PidBackend`, `PidRecord`, `PidLogTail`, `PidFileState`, `PidCommandKind`; démarrage du processus enfant (setsid, réservation de lock, écriture atomique via rename), arrêt (SIGTERM→SIGKILL), lecture de la queue stderr. |
| `client.rs` | `mod client` (privé) | Sonde JSON-RPC sur la socket UDS : `probe`, `connect`, `initialize`, `send_message`, `read_message`, `parse_version_from_user_agent`. Expose `ProbeInfo` et `CONTROL_SOCKET_RESPONSE_TIMEOUT`. |
| `managed_install.rs` | `mod managed_install` (privé) | Chemins et version du binaire géré : `managed_coder_bin`, `resolved_managed_coder_bin`, `managed_coder_version`, `ExecutableIdentity` (SHA-256), `executable_identity`. |
| `remote_control_client.rs` | `mod remote_control_client` (privé) | Protocole `remoteControl/enable` : `enable_remote_control`, `enable_remote_control_with_connect_retry`, attente de `remoteControl/status/changed`. Conversions `From<RemoteControlEnableResponse>` et `From<RemoteControlStatusChangedNotification>` vers `RemoteControlReadyStatus`. |
| `settings.rs` | `mod settings` (privé) | `DaemonSettings { remote_control_enabled: bool }` — chargement/sauvegarde JSON (`settings.json`). |
| `update_loop.rs` | `mod update_loop` (privé) | Boucle de mise à jour : `run` (délai initial 5 min, intervalle 1 h), `install_latest_standalone`, `update_once`, `reexec_managed_updater`. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum LifecycleCommand` | **pub** | `lib` | `Start`, `Restart`, `Stop`, `Version` — commande à exécuter. |
| `enum LifecycleStatus` | **pub** | `lib` | `AlreadyRunning`, `Started`, `Restarted`, `Stopped`, `NotRunning`, `Running` — résultat sérialisé JSON (camelCase). |
| `struct LifecycleOutput` | **pub** | `lib` | Résultat des commandes lifecycle : `status`, `backend?`, `pid?`, `managed_coder_path`, `managed_coder_version?`, `socket_path`, `cli_version?`, `app_server_version?`. |
| `struct BootstrapOptions` | **pub** | `lib` | Options bootstrap : `remote_control_enabled`. |
| `enum BootstrapStatus` | **pub** | `lib` | `Bootstrapped`. |
| `struct BootstrapOutput` | **pub** | `lib` | Résultat du bootstrap : contient `backend`, `auto_update_enabled`, `remote_control_enabled`, chemins, versions. |
| `enum RemoteControlStartOutput` | **pub** | `lib` | `#[serde(untagged)]` : `Bootstrap(BootstrapOutput)` ou `Start(LifecycleOutput)`. |
| `struct RemoteControlReadyStatus` | **pub** | `lib` | Statut de connexion remote-control : `status`, `server_name`, `environment_id?`, `timed_out`. |
| `struct RemoteControlReadyOutput` | **pub** | `lib` | `daemon: RemoteControlStartOutput` + `remote_control: RemoteControlReadyStatus`. |
| `enum RemoteControlMode` | **pub** | `lib` | `Enabled`, `Disabled`. |
| `enum RemoteControlStatus` | **pub** | `lib` | `Enabled`, `Disabled`, `AlreadyEnabled`, `AlreadyDisabled` (JSON camelCase). |
| `struct RemoteControlOutput` | **pub** | `lib` | Résultat `set_remote_control` : `status`, `backend?`, `remote_control_enabled`, `socket_path`, `cli_version`, `app_server_version?`. |
| `enum RestartIfRunningOutcome` | `pub(crate)` | `lib` | `Busy`, `NotRunning`, `NotReady`, `AlreadyCurrent`, `Restarted`. |
| `enum RestartMode` | `pub(crate)` | `lib` | `IfVersionChanged`, `Always`. |
| `enum UpdaterRefreshMode` | `pub(crate)` | `lib` | `None`, `ReexecIfManagedBinaryChanged`. |
| `enum RestartDecision` | privé | `lib` | `NotReady`, `AlreadyCurrent`, `Restart`. |
| `struct Daemon` | privé | `lib` | Chemins résolus : `socket_path`, `pid_file`, `update_pid_file`, `operation_lock_file`, `settings_file`, `managed_coder_bin`. |
| `enum BackendKind` | **pub** | `backend/mod` | `Pid` (seule variante, JSON `"pid"`). |
| `struct BackendPaths` | `pub(crate)` | `backend/mod` | `coder_bin`, `pid_file`, `update_pid_file`, `remote_control_enabled`. |
| `struct PidBackend` | `pub(crate)` | `backend/pid` | Contrôleur de processus PID : champs `coder_bin`, `pid_file`, `lock_file`, `command_kind`. |
| `struct PidRecord` | privé | `backend/pid` | `{ pid: u32, process_start_time: String }` — JSON sérialisé dans le fichier PID. |
| `struct PidLogTail` | `pub(crate)` | `backend/pid` | `{ path, contents }` — queue du fichier stderr. |
| `enum PidFileState` | privé | `backend/pid` | `Missing`, `Starting`, `Running(PidRecord)`. |
| `enum PidCommandKind` | privé | `backend/pid` | `AppServer { remote_control_enabled }`, `UpdateLoop`. |
| `enum EmptyPidReservation` | privé | `backend/pid` | `Active`, `Stale`, `Record(PidRecord)`. |
| `struct ProbeInfo` | `pub(crate)` | `client` | `{ app_server_version: String }`. |
| `struct DaemonSettings` | `pub(crate)` | `settings` | `{ remote_control_enabled: bool }` — JSON (`settings.json`). |
| `struct ExecutableIdentity` | `pub(crate)` | `managed_install` | `{ digest: [u8; 32] }` — SHA-256 du binaire. |
| `enum UpdateLoopControl` | privé | `update_loop` | `Continue`, `Stop`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `run(command: LifecycleCommand) -> Result<LifecycleOutput>` | **pub** | `lib` | Dispatch vers `Daemon::run`. |
| `bootstrap(options: BootstrapOptions) -> Result<BootstrapOutput>` | **pub** | `lib` | Bootstrap complet (app-server + updater). |
| `ensure_remote_control_started() -> Result<RemoteControlStartOutput>` | **pub** | `lib` | Bootstrap ou démarrage si déjà bootstrappé, avec remote-control. |
| `ensure_remote_control_ready() -> Result<RemoteControlReadyOutput>` | **pub** | `lib` | Idem + attend la connexion effective. |
| `enable_remote_control_on_socket(socket_path, connect_timeout, connect_retry_delay) -> Result<RemoteControlReadyStatus>` | **pub** | `lib` | Active remote-control sur une socket existante avec retry de connexion. |
| `set_remote_control(mode: RemoteControlMode) -> Result<RemoteControlOutput>` | **pub** | `lib` | Active/désactive remote-control (redémarre l'app-server si besoin). |
| `run_pid_update_loop() -> Result<()>` | **pub** | `lib` | Lance la boucle de mise à jour dans le process courant. |
| `probe_app_server_version(socket_path: &Path) -> Result<String>` | **pub** | `lib` | Sonde passive : retourne la version sans side-effect. |
| `Daemon::from_environment() -> Result<Self>` | privé | `lib` | Résout les chemins depuis `AILIANCE_CODER_HOME`. |
| `Daemon::try_restart_if_running(mode, updater_refresh_mode, managed_coder_bin) -> Result<RestartIfRunningOutcome>` | `pub(crate)` | `lib` | Redémarrage conditionnel sous verrou non-bloquant (appelé par `update_loop`). |
| `Daemon::wait_until_ready() -> Result<ProbeInfo>` | privé | `lib` | Poll sur `client::probe` jusqu'à `START_TIMEOUT` (10 s). |
| `Daemon::acquire_operation_lock() -> Result<tokio::fs::File>` | privé | `lib` | Verrouille `daemon.lock` (LOCK_EX) ; timeout 75 s. |
| `restart_decision(mode, info?, managed_version?) -> RestartDecision` | privé | `lib` | Détermine si le redémarrage est nécessaire selon mode et version. |
| `should_reexec_updater(mode, outcome) -> bool` | privé | `lib` | Vrai seulement si `ReexecIfManagedBinaryChanged` et `Restarted`. |
| `try_lock_file(file: &tokio::fs::File) -> Result<bool>` | privé | `lib` | `flock(LOCK_EX | LOCK_NB)` non-bloquant. |
| `pid_backend(paths) -> PidBackend` | `pub(crate)` | `backend/mod` | Construit un `PidBackend` pour l'app-server. |
| `pid_update_loop_backend(paths) -> PidBackend` | `pub(crate)` | `backend/mod` | Construit un `PidBackend` pour l'updater. |
| `append_stderr_log_tail_context(pid_file, context)` | `pub(crate)` | `backend/mod` | Ajoute la queue stderr au message d'erreur contextuel. |
| `PidBackend::new(coder_bin, pid_file, remote_control_enabled) -> Self` | `pub(crate)` | `backend/pid` | Constructeur app-server. |
| `PidBackend::new_update_loop(coder_bin, pid_file) -> Self` | `pub(crate)` | `backend/pid` | Constructeur updater. |
| `PidBackend::is_starting_or_running() -> Result<bool>` | `pub(crate)` | `backend/pid` | Lit l'état du fichier PID et vérifie que le process est actif. |
| `PidBackend::start() -> Result<Option<u32>>` | `pub(crate)` | `backend/pid` | Démarre le processus enfant (Unix seulement) avec setsid + fichier PID atomique. |
| `PidBackend::stop() -> Result<()>` | `pub(crate)` | `backend/pid` | SIGTERM → attente → SIGKILL après grâce (60 s) → timeout (70 s). |
| `read_stderr_log_tail(pid_file: &Path) -> Result<Option<PidLogTail>>` | `pub(crate)` | `backend/pid` | Lit les 4 096 derniers octets du fichier stderr correspondant. |
| `client::probe(socket_path) -> Result<ProbeInfo>` | `pub(crate)` | `client` | Handshake JSON-RPC complet (`initialize` + `initialized`) avec timeout 2 s. |
| `client::connect(socket_path) -> Result<WebSocketStream<UnixStream>>` | `pub(crate)` | `client` | Connexion WebSocket sur UDS. |
| `client::initialize(websocket, experimental_api) -> Result<InitializeResponse>` | `pub(crate)` | `client` | Envoie `initialize`, attend la réponse matchée par `RequestId`. |
| `managed_coder_bin(coder_home: &Path) -> PathBuf` | `pub(crate)` | `managed_install` | `$AILIANCE_CODER_HOME/packages/standalone/current/coder`. |
| `managed_coder_version(coder_bin: &Path) -> Result<String>` | `pub(crate)` | `managed_install` | Invoque `coder --version` et parse la sortie. |
| `executable_identity(executable: &Path) -> Result<ExecutableIdentity>` | `pub(crate)` | `managed_install` | Lit + SHA-256 le binaire. |
| `enable_remote_control(socket_path) -> Result<RemoteControlReadyStatus>` | `pub(crate)` | `remote_control_client` | Protocole `remoteControl/enable` puis attente notification. |
| `enable_remote_control_with_connect_retry(…) -> Result<RemoteControlReadyStatus>` | `pub(crate)` | `remote_control_client` | Idem avec retry de connexion WebSocket jusqu'à `connect_timeout`. |
| `update_loop::run() -> Result<()>` | `pub(crate)` | `update_loop` | Boucle : délai 5 min, puis `update_once` toutes les heures. |
| `reexec_managed_updater(managed_coder_bin) -> Result<()>` | `pub(crate)` | `update_loop` | `exec()` du binaire géré avec `app-server daemon pid-update-loop`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `START_POLL_INTERVAL` | privé | `lib` | `50 ms` — intervalle de sondage lors du démarrage. |
| `START_TIMEOUT` | privé | `lib` | `10 s` — délai max avant échec de démarrage. |
| `OPERATION_LOCK_TIMEOUT` | privé | `lib` | `75 s` — délai max pour acquérir `daemon.lock`. |
| `PID_FILE_NAME` | privé | `lib` | `"app-server.pid"` |
| `UPDATE_PID_FILE_NAME` | privé | `lib` | `"app-server-updater.pid"` |
| `OPERATION_LOCK_FILE_NAME` | privé | `lib` | `"daemon.lock"` |
| `SETTINGS_FILE_NAME` | privé | `lib` | `"settings.json"` |
| `STATE_DIR_NAME` | privé | `lib` | `"app-server-daemon"` — sous-répertoire de `AILIANCE_CODER_HOME`. |
| `STOP_POLL_INTERVAL` | privé | `backend/pid` | `50 ms` |
| `STOP_GRACE_PERIOD` | privé | `backend/pid` | `60 s` — SIGTERM → SIGKILL. |
| `STOP_TIMEOUT` | privé | `backend/pid` | `70 s` — timeout d'arrêt total. |
| `START_TIMEOUT` | privé | `backend/pid` | `10 s` — attente de publication du fichier PID. |
| `STDERR_LOG_TAIL_BYTES` | privé | `backend/pid` | `4 096` — octets lus en queue du fichier stderr. |
| `CONTROL_SOCKET_RESPONSE_TIMEOUT` | `pub(crate)` | `client` | `2 s` — timeout de réponse JSON-RPC. |
| `REMOTE_CONTROL_READY_TIMEOUT` | privé | `remote_control_client` | `10 s` — attente de la connexion remote-control. |
| `INITIAL_UPDATE_DELAY` | privé | `update_loop` | `5 min` |
| `RESTART_RETRY_INTERVAL` | privé | `update_loop` | `50 ms` |
| `UPDATE_INTERVAL` | privé | `update_loop` | `1 h` |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `BackendKind` | `backend::BackendKind` |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_app_server_daemon"]
        LIB["lib.rs\nLifecycleCommand · LifecycleStatus · LifecycleOutput\nBootstrapOptions · BootstrapOutput\nRemoteControl* · Daemon\nrestart_decision · try_lock_file"]

        subgraph backend_mod["backend/"]
            BACKMOD["mod.rs\nBackendKind · BackendPaths\npid_backend · pid_update_loop_backend"]
            PID["pid.rs\nPidBackend · PidRecord\nPidFileState · PidCommandKind\nPidLogTail · read_stderr_log_tail"]
        end

        CLIENT["client.rs\nProbeInfo · probe · connect\ninitialize · send_message · read_message"]
        MANAGED["managed_install.rs\nmanaged_coder_bin\nmanaged_coder_version\nExecutableIdentity · executable_identity"]
        RC_CLIENT["remote_control_client.rs\nenable_remote_control\nenable_remote_control_with_connect_retry"]
        SETTINGS["settings.rs\nDaemonSettings"]
        UPDATER["update_loop.rs\nrun · update_once\ninstall_latest_standalone\nreexec_managed_updater"]
    end

    LIB --> BACKMOD
    LIB --> CLIENT
    LIB --> MANAGED
    LIB --> RC_CLIENT
    LIB --> SETTINGS
    LIB --> UPDATER
    BACKMOD --> PID
    RC_CLIENT --> CLIENT
    UPDATER --> MANAGED
    UPDATER --> LIB

    crate -.->|"JSON-RPC types"| ASP["coder-app-server-protocol"]
    crate -.->|"socket path"| AST["coder-app-server-transport"]
    crate -.->|"UnixStream"| UDS["coder-uds"]
    crate -.->|"find_coder_home"| HOME["coder-utils-home-dir"]
    crate -.->|"flock / kill / setsid"| LIBC["libc"]
    crate -.->|"install.sh fetch"| REQWEST["reqwest"]
    crate -.->|"SHA-256"| SHA2["sha2"]
```

---

## 6. Diagramme de flux (cycle de vie d'un démarrage géré)

```mermaid
flowchart TD
    A["run(Start)"] --> B["acquire_operation_lock()"]
    B --> C{"probe socket\nOK ?"}
    C -->|"oui"| D["→ AlreadyRunning"]
    C -->|"non"| E{"PidBackend\nis_starting_or_running ?"}
    E -->|"oui"| F["wait_until_ready()"]
    F --> G["→ AlreadyRunning (PID)"]
    E -->|"non"| H["ensure_managed_coder_bin()"]
    H --> I["PidBackend::start()\n(setsid + écriture atomique PID)"]
    I --> J["wait_until_ready()\n(poll probe toutes 50ms / 10s max)"]
    J -->|"OK"| K["→ Started + app_server_version"]
    J -->|"timeout"| L["Err: contexte daemon + stderr tail"]

    subgraph "PidBackend::start()"
        I1["acquire_reservation_lock()"]
        I2["create_new pid_file (réservation)"]
        I3["Command::new(coder_bin)\n.args(...)\n.pre_exec(setsid)\n.spawn()"]
        I4["read_process_start_time(pid)\n(ps -p PID -o lstart=)"]
        I5["écrire PidRecord JSON\nrename pid.tmp → pid_file"]
        I1 --> I2 --> I3 --> I4 --> I5
    end
```

---

## 7. Diagramme de séquence (activation du contrôle distant)

```mermaid
sequenceDiagram
    participant CLI as "coder-cli"
    participant Daemon as "Daemon"
    participant Backend as "PidBackend"
    participant Socket as "app-server (UDS)"
    participant RC as "remote_control_client"

    CLI->>Daemon: ensure_remote_control_ready()
    Daemon->>Daemon: acquire_operation_lock()
    Daemon->>Daemon: is_bootstrapped() → check updater PID

    alt "non bootstrappé"
        Daemon->>Backend: PidBackend::start() (app-server)
        Daemon->>Backend: pid_update_loop_backend::start()
    else "déjà bootstrappé"
        Daemon->>Daemon: set_remote_control_locked(Enabled)
        Daemon->>Backend: backend.stop() si remote_control_enabled a changé
        Daemon->>Backend: PidBackend::start() (avec --remote-control)
    end

    Daemon->>Socket: client::probe() → wait_until_ready()
    Socket-->>Daemon: ProbeInfo { app_server_version }

    Daemon->>RC: enable_remote_control(socket_path)
    RC->>Socket: WebSocket connect + initialize (experimental_api=true)
    Socket-->>RC: InitializeResponse
    RC->>Socket: remoteControl/enable (JSON-RPC)
    Socket-->>RC: RemoteControlEnableResponse { status: Connecting, ... }

    alt "status == Connecting"
        Socket-->>RC: Notification remoteControl/status/changed\n{ status: Connected, environment_id }
    end

    RC-->>Daemon: RemoteControlReadyStatus { status: Connected, ... }
    Daemon-->>CLI: RemoteControlReadyOutput
```

---

## 8. Points d'attention

- **Unix uniquement** : `ensure_supported_platform()` retourne une erreur
  explicite sur toute plateforme non-Unix. Les blocs `#[cfg(unix)]` couvrent
  `start`, `setsid`, `kill`, la lecture du temps de démarrage via `ps`.

- **Invariant PID atomique** : la publication du fichier PID suit trois étapes —
  création vide (réservation via `O_CREAT | O_EXCL`), écriture dans `pid.tmp`,
  `rename` atomique vers `pid_file`. Un fichier vide avec le lock tenu signifie
  `Starting` ; un fichier vide sans lock est un résidu stale nettoyé.

- **Identification de processus par horodatage** : `process_matches_record`
  utilise `ps -p PID -o lstart=` comme heuristique de PID-recycling — si le PID
  existe mais l'horodatage ne correspond pas, le process est considéré remplacé.

- **Verrou non-bloquant `try_restart_if_running`** : l'update loop utilise
  `flock(LOCK_NB)` et renvoie `Busy` plutôt que d'attendre, pour ne pas bloquer
  une opération en cours de l'utilisateur.

- **Re-exec de l'updater** : si le binaire géré a changé (SHA-256 différent),
  l'updater se remplace lui-même via `exec()` du nouveau binaire avec les mêmes
  arguments. Cela garantit que l'updater lui-même est toujours à jour.

- **Boucle de mise à jour réseau** : `install_latest_standalone` récupère le
  script d'installation via `reqwest` et le passe à `/bin/sh -s` par stdin.
  L'URL est codée en dur : `https://chatgpt.com/coder/install.sh`. En cas
  d'échec réseau, la boucle continue sans planter (erreur loguée, retry au
  prochain intervalle d'1 heure).

- **Pas de tests d'intégration réseau** : les tests sont tous unitaires et
  synchrones (tempdir + manipulation directe de fichiers PID). L'interaction
  réelle avec l'app-server n'est couverte que par les tests de `remote_control_client`
  via un faux serveur WebSocket `tokio::spawn` + `tokio_tungstenite::accept_async`.

- **Sérialisation camelCase** : tous les types `pub` sérialisés (`LifecycleStatus`,
  `RemoteControlStatus`, `BootstrapOutput`, etc.) utilisent
  `#[serde(rename_all = "camelCase")]` pour la sortie JSON consommée par le CLI.
