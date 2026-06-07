<!--
Documentation détaillée de la crate coder-shell-escalation.
Inventaire complet (pub + privé), symboles réels uniquement.
-->

# coder-shell-escalation

> Implémentation du protocole Unix de *shell-escalation* : un shell patché
> intercepte chaque `execve(2)` et délègue la décision (exécuter, escalader ou
> refuser) à un serveur via un descripteur de fichier partagé
> (`AILIANCE_CODER_ESCALATE_SOCKET`). La crate fournit la bibliothèque du
> protocole **et** le binaire `coder-execve-wrapper` qui joue le rôle de wrapper
> côté shell.

| | |
|---|---|
| **Couche** | 4 |
| **Type** | **lib + bin** (`coder-execve-wrapper`) |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`[lib] doctest = false`) |
| **Plateforme** | Unix uniquement (tout est `#[cfg(unix)]`) |

---

## 1. Rôle et responsabilité

`coder-shell-escalation` matérialise le protocole de **délégation de décision
d'exécution** entre un shell sandboxé et le processus parent (le serveur Coder).
Le mécanisme repose sur un shell `zsh` patché (cf. `patches/zsh-exec-wrapper.patch`)
qui, via la variable `EXEC_WRAPPER`, invoque un wrapper à chaque tentative
d'`exec()`. Ce wrapper est le binaire `coder-execve-wrapper`.

À chaque interception, le wrapper :

1. récupère le descripteur de fichier hérité (variable d'environnement
   `AILIANCE_CODER_ESCALATE_SOCKET`) — un socket **datagramme** Unix partagé par
   tous les descendants du serveur ;
2. crée une paire de sockets **flux** dédiée à *cette* requête, et en transfère
   un bout au serveur via un datagramme de *handshake* (transport `SCM_RIGHTS`) ;
3. envoie un `EscalateRequest` (fichier, `argv`, `workdir`, `env`) sur le socket
   flux dédié ;
4. reçoit un `EscalateResponse` portant l'une des trois actions :
   - **`Run`** : le wrapper exécute lui-même la commande dans le shell sandboxé
     via `libc::execv` (transparence maximale, pas de `std::process::Command`) ;
   - **`Escalate`** : le wrapper duplique ses `stdin`/`stdout`/`stderr` et les
     transfère au serveur, qui exécute la commande **hors sandbox** puis renvoie
     le code de sortie (`SuperExecResult`) ;
   - **`Deny`** : le wrapper imprime un message d'erreur sur `stderr` et sort
     avec le code `1`.

Côté serveur, `EscalateServer` ouvre la paire de sockets datagramme, exporte
l'overlay d'environnement nécessaire au shell (`AILIANCE_CODER_ESCALATE_SOCKET`
+ `EXEC_WRAPPER`), et fait tourner une tâche asynchrone (`escalate_task`) qui
accepte les handshakes et traite chaque session. La **décision** est déléguée à
un trait `EscalationPolicy` (fourni par l'appelant), et l'**exécution effective**
de la commande de shell ou de la commande escaladée est déléguée à un trait
`ShellCommandExecutor` (également fourni par l'appelant).

**Frontières (ce que la crate ne fait PAS)** :

- Elle **ne définit pas la politique** d'escalade : `EscalationPolicy` est un
  trait, la décision concrète est externalisée (typiquement `coder-core`).
- Elle **ne lance pas le shell elle-même** dans `start_session` : la création de
  processus appartient à l'appelant via `ShellCommandExecutor`.
- Elle **ne porte aucun type de permission propre** : `EscalationPermissions` et
  `ResolvedPermissionProfile` sont de simples **réexports** de
  `coder_protocol::approvals`.
- Elle est **Unix-only** : sur les autres plateformes, le binaire imprime une
  erreur et sort avec `1`, et la lib n'expose rien.

## 2. Position architecturale

- **Couche** : 4.
- **Dépendances internes** (crates du workspace) :
  - `coder-protocol` — fournit `approvals::EscalationPermissions`,
    `approvals::ResolvedPermissionProfile`, et les modèles
    (`AdditionalPermissionProfile`, `NetworkPermissions`) utilisés en test.
  - `coder-utils-absolute-path` — `AbsolutePathBuf` (chemins absolus validés,
    résolution `resolve_path_against_base`, `current_dir`).
- **Dépendances externes notables** :
  - `libc` — appels système bruts (`execv`, `dup2`, `CMSG_*`, `fcntl`, …) et
    constantes `SCM_RIGHTS` / `SOL_SOCKET`.
  - `socket2` — `Socket`, `MsgHdr`/`MsgHdrMut`, `recvmsg`/`sendmsg`, `pair_raw`,
    contrôle `CLOEXEC` ; passage de FD par `SCM_RIGHTS`.
  - `tokio` (multi-thread, `net`, `process`, `signal`, `time`, `io-std`,
    `macros`) — runtime async, `AsyncFd`, `tokio::process::Command`,
    `tokio::select!`, `#[tokio::main]`.
  - `tokio-util` — `CancellationToken`.
  - `serde` + `serde_json` — sérialisation des messages du protocole (cadrage
    JSON longueur-préfixée sur les sockets flux).
  - `anyhow` — propagation d'erreurs (`Result`, `Context`).
  - `async-trait` — traits `EscalationPolicy` / `ShellCommandExecutor` async.
  - `clap` (derive) — parsing CLI du binaire (`ExecveWrapperCli`).
  - `tracing` + `tracing-subscriber` — logs (init dans `main_execve_wrapper`).
  - dev : `pretty_assertions`, `tempfile`.
- **Crates dépendantes** (qui l'utilisent) :
  - `coder-core` — orchestre les sessions d'escalade (serveur + politique).
  - `coder-arg0` — dispatch du multi-call binaire (point d'entrée du wrapper).

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade : `#[cfg(unix)] mod unix;` puis réexports `pub use unix::*` (chacun gardé par `#[cfg(unix)]`). |
| `unix` (`src/unix/mod.rs`) | `mod unix` (privé) | Doc du protocole (diagrammes ASCII des flux escalade / non-escalade). Déclare les sous-modules `pub(crate)` et réexpose l'API publique. |
| `unix::escalate_protocol` | `pub(crate)` | Types « fil » du protocole (`EscalateRequest`, `EscalateResponse`, `EscalateAction`, `SuperExecMessage`, `SuperExecResult`), l'enum logique `EscalationDecision`/`EscalationExecution`, et les constantes d'environnement. |
| `unix::escalate_client` | `pub(crate)` | Côté **wrapper** : `run_shell_escalation_execve_wrapper` — handshake, envoi de la requête, traitement `Run`/`Escalate`/`Deny`. |
| `unix::escalate_server` | `pub(crate)` | Côté **serveur** : `EscalateServer`, `EscalationSession`, traits `ShellCommandExecutor`, types `ExecParams`/`ExecResult`/`PreparedExec`, et les fonctions internes `escalate_task` / `handle_escalate_session_with_policy`. |
| `unix::escalation_policy` | `pub(crate)` | Trait `EscalationPolicy` (décision d'action). |
| `unix::execve_wrapper` | `pub(crate)` | Entrée binaire : `main_execve_wrapper` (init tracing + parse CLI `ExecveWrapperCli`). |
| `unix::socket` | `pub(crate)` | Couche transport bas niveau : `AsyncSocket` (flux, cadrage longueur-préfixée) et `AsyncDatagramSocket` (datagramme), passage de FD par `SCM_RIGHTS` via `socket2`/`libc`. |
| `unix::stopwatch` | `pub(crate)` | Chronomètre pausable produisant un `CancellationToken` à expiration (timeout de commande). |
| `src/bin/main_execve_wrapper.rs` | binaire | Cible `[[bin]] coder-execve-wrapper` : `pub use coder_shell_escalation::main_execve_wrapper as main;` (et stub non-Unix). |

> Tous les sous-modules de `unix` sont `pub(crate)` ; leur API publique est
> réexposée à plat à la racine de la crate via deux niveaux de `pub use`
> (`unix/mod.rs` puis `lib.rs`), chacun derrière `#[cfg(unix)]`.

## 4. Inventaire complet (pub + privé)

> **lib vs binaire** : tous les symboles listés appartiennent à la **bibliothèque**.
> Le **binaire** `coder-execve-wrapper` (`src/bin/main_execve_wrapper.rs`) ne
> contient qu'un `fn main` non-Unix (stub) et un alias
> `pub use coder_shell_escalation::main_execve_wrapper as main;` — il ne définit
> aucun type ni fonction propre, il consomme la lib.

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct EscalateRequest` | **pub** | `escalate_protocol` | Requête client→serveur : `file: PathBuf`, `argv: Vec<String>`, `workdir: AbsolutePathBuf`, `env: HashMap<String,String>`. `Serialize`/`Deserialize`. |
| `struct EscalateResponse` | **pub** | `escalate_protocol` | Réponse serveur→client : `action: EscalateAction`. |
| `enum EscalationDecision` | **pub** | `escalate_protocol` | Décision logique de la politique : `Run`, `Escalate(EscalationExecution)`, `Deny { reason }`. **Pas** sérialisé (type interne, distinct de `EscalateAction`). |
| `enum EscalationExecution` | **pub** | `escalate_protocol` | Mode d'exécution escaladée : `Unsandboxed`, `TurnDefault`, `Permissions(EscalationPermissions)`. `#[allow(clippy::large_enum_variant)]`. |
| `enum EscalateAction` | **pub** | `escalate_protocol` | Action « fil » sérialisée dans `EscalateResponse` : `Run`, `Escalate`, `Deny { reason: Option<String> }`. |
| `struct SuperExecMessage` | **pub** | `escalate_protocol` | Message client→serveur listant les FD destinataires : `fds: Vec<RawFd>`. |
| `struct SuperExecResult` | **pub** | `escalate_protocol` | Réponse serveur→client après exécution escaladée : `exit_code: i32`. |
| `impl EscalationDecision` | — | `escalate_protocol` | Constructeurs `run`/`escalate`/`deny`. |
| `trait EscalationPolicy` | **pub** | `escalation_policy` | `#[async_trait]` ; `determine_action(file, argv, workdir) -> Result<EscalationDecision>`. Implémenté par l'appelant. |
| `trait ShellCommandExecutor` | **pub** | `escalate_server` | `#[async_trait]` + `Send + Sync` ; `run(...)` (exécute la commande de shell) et `prepare_escalated_exec(...)` (prépare la commande escaladée). |
| `struct ExecParams` | **pub** | `escalate_server` | Paramètres d'exécution : `command`, `workdir`, `timeout_ms: Option<u64>`, `login: Option<bool>`. `Serialize`/`Deserialize`. |
| `struct ExecResult` | **pub** | `escalate_server` | Résultat capturé : `exit_code`, `stdout`, `stderr`, `output` (agrégé), `duration`, `timed_out`. `Serialize`/`Deserialize`. |
| `struct PreparedExec` | **pub** | `escalate_server` | Commande escaladée prête : `command: Vec<String>`, `cwd: PathBuf`, `env`, `arg0: Option<String>`. |
| `struct EscalationSession` | **pub** | `escalate_server` | Handle de session : overlay `env`, `task: JoinHandle`, `client_socket: Arc<Mutex<Option<Socket>>>`, `cancellation_token`. **`Drop`** ferme le socket, annule le token et `abort()` la tâche. |
| `impl EscalationSession` | — | `escalate_server` | `env()`, `close_client_socket()`. |
| `impl Drop for EscalationSession` | — | `escalate_server` | Nettoyage de session (socket + cancel + abort). |
| `struct EscalateServer` | **pub** | `escalate_server` | Serveur d'escalade : `shell_path`, `execve_wrapper`, `policy: Arc<dyn EscalationPolicy>`. |
| `impl EscalateServer` | — | `escalate_server` | `new`, `exec`, `start_session`. |
| `struct ExecveWrapperCli` | **pub** | `execve_wrapper` | CLI `clap` du wrapper : `file: String`, `argv: Vec<String>` (`#[arg(trailing_var_arg = true)]`). |
| `struct AsyncSocket` | `pub(crate)` | `socket` | Socket **flux** Unix non-bloquant (`AsyncFd<Socket>`) ; cadrage longueur-préfixée + FD via `SCM_RIGHTS`. |
| `impl AsyncSocket` | — | `socket` | `new` (privé), `from_fd`, `pair`, `send_with_fds`, `receive_with_fds`, `send`, `receive`, `into_inner`. |
| `struct AsyncDatagramSocket` | `pub(crate)` | `socket` | Socket **datagramme** Unix non-bloquant ; canal de handshake partagé. |
| `impl AsyncDatagramSocket` | — | `socket` | `new` (privé), `from_raw_fd` (`unsafe`), `pair`, `send_with_fds`, `receive_with_fds`, `into_inner`. |
| `struct Stopwatch` | **pub** | `stopwatch` | Chronomètre pausable (`limit: Option<Duration>`, état partagé `Arc<Mutex<StopwatchState>>`, `Arc<Notify>`). `Clone`. |
| `struct StopwatchState` | privé | `stopwatch` | État interne : `elapsed`, `running_since: Option<Instant>`, `active_pauses: u32`. |
| `impl Stopwatch` | — | `stopwatch` | `new`, `unlimited`, `cancellation_token`, `pause_for`, `pause` (privé), `resume` (privé). |

> Types de test (non publics, `#[cfg(test)]`) — non exhaustivement réexportés
> mais présents : `DeterministicEscalationPolicy`, `AssertingEscalationPolicy`,
> `ForwardingShellCommandExecutor`, `PermissionAssertingShellCommandExecutor`,
> `AfterSpawnAssertingShellCommandExecutor`, `RestoredFd` (+ son `Drop`),
> `TestPayload`.

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `run_shell_escalation_execve_wrapper(file: String, argv: Vec<String>) -> anyhow::Result<i32>` (async) | **pub** | `escalate_client` | Cœur du wrapper : handshake, envoi `EscalateRequest`, dispatch `Escalate`/`Run`/`Deny`. |
| `get_escalate_client() -> anyhow::Result<AsyncDatagramSocket>` | privé | `escalate_client` | Lit `AILIANCE_CODER_ESCALATE_SOCKET`, valide le FD, construit le socket datagramme (`unsafe from_raw_fd`). |
| `duplicate_fd_for_transfer(fd: impl AsFd, name: &str) -> anyhow::Result<OwnedFd>` | privé | `escalate_client` | Duplique un FD (`try_clone_to_owned`) avant transfert, sans fermer l'original. |
| `EscalationDecision::run() -> Self` | **pub** | `escalate_protocol` | Constructeur `Run`. |
| `EscalationDecision::escalate(execution: EscalationExecution) -> Self` | **pub** | `escalate_protocol` | Constructeur `Escalate`. |
| `EscalationDecision::deny(reason: Option<String>) -> Self` | **pub** | `escalate_protocol` | Constructeur `Deny`. |
| `EscalationPolicy::determine_action(&self, file: &AbsolutePathBuf, argv: &[String], workdir: &AbsolutePathBuf) -> anyhow::Result<EscalationDecision>` (async) | **pub** (trait) | `escalation_policy` | Décide l'action pour une requête. |
| `ShellCommandExecutor::run(&self, command: Vec<String>, cwd: PathBuf, env_overlay: HashMap<String,String>, cancel_rx: CancellationToken, after_spawn: Option<Box<dyn FnOnce() + Send>>) -> anyhow::Result<ExecResult>` (async) | **pub** (trait) | `escalate_server` | Exécute la commande de shell ; `after_spawn` ferme la copie parent du socket. |
| `ShellCommandExecutor::prepare_escalated_exec(&self, program: &AbsolutePathBuf, argv: &[String], workdir: &AbsolutePathBuf, env: HashMap<String,String>, execution: EscalationExecution) -> anyhow::Result<PreparedExec>` (async) | **pub** (trait) | `escalate_server` | Prépare la commande escaladée à exécuter côté serveur. |
| `EscalationSession::env(&self) -> &HashMap<String, String>` | **pub** | `escalate_server` | Overlay d'environnement (socket + wrapper) à fusionner par l'appelant. |
| `EscalationSession::close_client_socket(&self)` | **pub** | `escalate_server` | Ferme (drop) la copie parent du socket client. |
| `EscalateServer::new<Policy>(shell_path: PathBuf, execve_wrapper: PathBuf, policy: Policy) -> Self` où `Policy: EscalationPolicy + Send + Sync + 'static` | **pub** | `escalate_server` | Construit le serveur, encapsule la politique dans un `Arc`. |
| `EscalateServer::exec(&self, params: ExecParams, cancel_rx: CancellationToken, command_executor: Arc<dyn ShellCommandExecutor>) -> anyhow::Result<ExecResult>` (async) | **pub** | `escalate_server` | Démarre une session, construit la ligne de commande shell (`-c`/`-lc`), délègue à `command_executor.run`. |
| `EscalateServer::start_session(&self, parent_cancellation_token: CancellationToken, command_executor: Arc<dyn ShellCommandExecutor>) -> anyhow::Result<EscalationSession>` | **pub** | `escalate_server` | Crée la paire datagramme, désactive `CLOEXEC` sur le bout client, lance `escalate_task`, retourne l'overlay env. |
| `escalate_task(socket, policy, command_executor, parent_cancellation_token, session_cancellation_token) -> anyhow::Result<()>` (async) | privé | `escalate_server` | Boucle : reçoit le handshake (1 FD), convertit en `AsyncSocket`, spawn une session par requête. |
| `handle_escalate_session_with_policy(socket, policy, command_executor, parent_cancellation_token, session_cancellation_token) -> anyhow::Result<()>` (async) | privé | `escalate_server` | Reçoit `EscalateRequest`, résout le chemin, applique la politique, envoie la réponse ; pour `Escalate`, reçoit les FD, `prepare_escalated_exec`, lance le child (`pre_exec` dup2), renvoie le code de sortie. |
| `main_execve_wrapper() -> anyhow::Result<()>` (`#[tokio::main]`) | **pub** | `execve_wrapper` | Init tracing, parse `ExecveWrapperCli`, appelle `run_shell_escalation_execve_wrapper`, `process::exit(exit_code)`. |
| `main()` (stub `#[cfg(not(unix))]`) | privé (bin) | `src/bin/main_execve_wrapper.rs` | Imprime « only implemented for UNIX », sort avec `1`. |
| `Stopwatch::new(limit: Duration) -> Self` | **pub** | `stopwatch` | Chronomètre limité, démarré immédiatement. |
| `Stopwatch::unlimited() -> Self` | **pub** | `stopwatch` | Chronomètre sans limite (ne déclenche jamais l'annulation). |
| `Stopwatch::cancellation_token(&self) -> CancellationToken` | **pub** | `stopwatch` | Token annulé à l'expiration (tâche tokio qui surveille l'`elapsed`, respecte les pauses). |
| `Stopwatch::pause_for<F, T>(&self, fut: F) -> T` où `F: Future<Output = T>` (async) | **pub** | `stopwatch` | Met en pause pendant `fut`, reprend ensuite (pauses imbriquées comptées par référence). |
| `Stopwatch::pause(&self)` (async) | privé | `stopwatch` | Incrémente le compteur de pauses, accumule `elapsed`, notifie. |
| `Stopwatch::resume(&self)` (async) | privé | `stopwatch` | Décrémente le compteur, redémarre l'horloge quand toutes les pauses sont levées. |
| `assume_init<T>(buf: &[MaybeUninit<T>]) -> &[T]` | privé | `socket` | Transmute un slice `MaybeUninit<T>` initialisé en `&[T]`. |
| `assume_init_slice<T, const N>(buf: &[MaybeUninit<T>; N]) -> &[T; N]` | privé | `socket` | Variante tableau de taille fixe. |
| `assume_init_vec<T>(buf: Vec<MaybeUninit<T>>) -> Vec<T>` | privé | `socket` | Convertit un `Vec<MaybeUninit<T>>` initialisé en `Vec<T>` (via `from_raw_parts`, `mem::forget`). |
| `control_space_for_fds(count: usize) -> usize` | privé | `socket` | Taille du buffer de contrôle pour `count` FD (`CMSG_SPACE`). |
| `extract_fds(control: &[u8]) -> Vec<OwnedFd>` | privé | `socket` | Parcourt les `cmsghdr`, extrait les FD `SCM_RIGHTS`. |
| `read_frame(async_socket: &AsyncFd<Socket>) -> io::Result<(Vec<u8>, Vec<OwnedFd>)>` (async) | privé | `socket` | Lit une trame complète (header longueur + FD, puis payload). |
| `read_frame_header(async_socket: &AsyncFd<Socket>) -> io::Result<(usize, Vec<OwnedFd>)>` (async) | privé | `socket` | Lit le préfixe de longueur (4 octets LE) et capture les FD du 1er `recvmsg`. |
| `read_frame_payload(async_socket: &AsyncFd<Socket>, message_len: usize) -> io::Result<Vec<u8>>` (async) | privé | `socket` | Lit exactement `message_len` octets de payload. |
| `send_datagram_bytes(socket: &Socket, data: &[u8], fds: &[OwnedFd]) -> io::Result<()>` | privé | `socket` | Envoie un datagramme (`sendmsg`) avec contrôle FD, refuse l'écriture courte. |
| `encode_length(len: usize) -> io::Result<[u8; LENGTH_PREFIX_SIZE]>` | privé | `socket` | Encode la longueur en `u32` LE, erreur si > `u32::MAX`. |
| `make_control_message(fds: &[OwnedFd]) -> io::Result<Vec<u8>>` | privé | `socket` | Construit le `cmsghdr` `SCM_RIGHTS` ; erreur si > `MAX_FDS_PER_MESSAGE`. |
| `receive_datagram_bytes(socket: &Socket) -> io::Result<(Vec<u8>, Vec<OwnedFd>)>` | privé | `socket` | Reçoit un datagramme (jusqu'à `MAX_DATAGRAM_SIZE`) + FD. |
| `send_stream_frame(socket: &AsyncFd<Socket>, frame: &[u8], fds: &[OwnedFd]) -> io::Result<()>` (async) | privé | `socket` | Envoie une trame flux en boucle ; les FD ne voyagent qu'avec le 1er chunk. |
| `send_stream_chunk(socket: &Socket, frame: &[u8], fds: &[OwnedFd], include_fds: bool) -> io::Result<usize>` | privé | `socket` | Un `sendmsg` flux, avec ou sans contrôle FD. |
| `AsyncSocket::new(socket: Socket) -> io::Result<AsyncSocket>` | privé | `socket` | Passe le socket en non-bloquant, l'enveloppe dans `AsyncFd`. |
| `AsyncSocket::from_fd(fd: OwnedFd) -> io::Result<AsyncSocket>` | `pub(crate)` | `socket` | Construit depuis un `OwnedFd` reçu. |
| `AsyncSocket::pair() -> io::Result<(AsyncSocket, AsyncSocket)>` | `pub(crate)` | `socket` | Paire flux Unix (`pair_raw` + `CLOEXEC`). |
| `AsyncSocket::send_with_fds<T: Serialize>(&self, msg: T, fds: &[OwnedFd]) -> io::Result<()>` (async) | `pub(crate)` | `socket` | Sérialise en JSON, ajoute le préfixe longueur, envoie avec FD. |
| `AsyncSocket::receive_with_fds<T: Deserialize>(&self) -> io::Result<(T, Vec<OwnedFd>)>` (async) | `pub(crate)` | `socket` | Lit une trame, désérialise, retourne message + FD. |
| `AsyncSocket::send<T: Serialize>(&self, msg: T) -> io::Result<()>` (async) | `pub(crate)` | `socket` | Envoi sans FD. |
| `AsyncSocket::receive<T: Deserialize>(&self) -> io::Result<T>` (async) | `pub(crate)` | `socket` | Réception sans FD (warn si FD inattendus). |
| `AsyncSocket::into_inner(self) -> Socket` | `pub(crate)` | `socket` | Récupère le `Socket` sous-jacent. |
| `AsyncDatagramSocket::new(socket: Socket) -> io::Result<Self>` | privé | `socket` | Non-bloquant + `AsyncFd`. |
| `AsyncDatagramSocket::from_raw_fd(fd: RawFd) -> io::Result<Self>` (`unsafe`) | `pub(crate)` | `socket` | Construit depuis un FD brut hérité. |
| `AsyncDatagramSocket::pair() -> io::Result<(Self, Self)>` | `pub(crate)` | `socket` | Paire datagramme Unix. |
| `AsyncDatagramSocket::send_with_fds(&self, data: &[u8], fds: &[OwnedFd]) -> io::Result<()>` (async) | `pub(crate)` | `socket` | Envoi datagramme brut + FD. |
| `AsyncDatagramSocket::receive_with_fds(&self) -> io::Result<(Vec<u8>, Vec<OwnedFd>)>` (async) | `pub(crate)` | `socket` | Réception datagramme + FD. |
| `AsyncDatagramSocket::into_inner(self) -> Socket` | `pub(crate)` | `socket` | Récupère le `Socket`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `ESCALATE_SOCKET_ENV_VAR: &str` | **pub** `const` | `escalate_protocol` | `"AILIANCE_CODER_ESCALATE_SOCKET"` — FD hérité du socket d'escalade. |
| `EXEC_WRAPPER_ENV_VAR: &str` | **pub** `const` | `escalate_protocol` | `"EXEC_WRAPPER"` — chemin du wrapper utilisé par le `zsh` patché. |
| `HANDSHAKE_MESSAGE: [u8; 1]` | privé `const` (local à fn) | `escalate_client` | `[0]` — payload du datagramme de handshake. |
| `MAX_FDS_PER_MESSAGE: usize` | privé `const` | `socket` | `16` — plafond de FD par message. |
| `LENGTH_PREFIX_SIZE: usize` | privé `const` | `socket` | `size_of::<u32>()` (4) — taille du préfixe de longueur des trames flux. |
| `MAX_DATAGRAM_SIZE: usize` | privé `const` | `socket` | `8192` — taille max d'un datagramme reçu. |
| `ESCALATE_SERVER_TEST_LOCK: LazyLock<Semaphore>` | privé `static` (`#[cfg(test)]`) | `escalate_server` | Sérialise les tests qui manipulent la table de FD du process. |

### 4.4 API publique exportée (`pub use`)

> Double réexport : `unix/mod.rs` réexpose les symboles des sous-modules
> `pub(crate)`, puis `lib.rs` les réexporte (chacun derrière `#[cfg(unix)]`).

| Réexport (racine de la crate) | Source |
|-------------------------------|--------|
| `ESCALATE_SOCKET_ENV_VAR` | `unix::escalate_protocol::ESCALATE_SOCKET_ENV_VAR` |
| `EscalateAction` | `unix::escalate_protocol::EscalateAction` |
| `EscalationDecision` | `unix::escalate_protocol::EscalationDecision` |
| `EscalationExecution` | `unix::escalate_protocol::EscalationExecution` |
| `EscalateServer` | `unix::escalate_server::EscalateServer` |
| `EscalationSession` | `unix::escalate_server::EscalationSession` |
| `ExecParams` | `unix::escalate_server::ExecParams` |
| `ExecResult` | `unix::escalate_server::ExecResult` |
| `PreparedExec` | `unix::escalate_server::PreparedExec` |
| `ShellCommandExecutor` | `unix::escalate_server::ShellCommandExecutor` |
| `EscalationPolicy` | `unix::escalation_policy::EscalationPolicy` |
| `main_execve_wrapper` | `unix::execve_wrapper::main_execve_wrapper` |
| `run_shell_escalation_execve_wrapper` | `unix::escalate_client::run_shell_escalation_execve_wrapper` |
| `Stopwatch` | `unix::stopwatch::Stopwatch` |
| `EscalationPermissions` | `coder_protocol::approvals::EscalationPermissions` (réexport transitif) |
| `ResolvedPermissionProfile` | `coder_protocol::approvals::ResolvedPermissionProfile` (réexport transitif) |

> Note : `EscalateRequest`, `EscalateResponse`, `SuperExecMessage`,
> `SuperExecResult` ne sont **pas** réexportés à la racine — ils restent
> `pub(crate)`-accessibles via `escalate_protocol` mais n'apparaissent pas dans
> les `pub use` de `lib.rs`. De même, `AsyncSocket`, `AsyncDatagramSocket` et
> `ExecveWrapperCli` ne sont pas dans la façade publique.

## 5. Diagramme d'architecture (modules & binaire)

```mermaid
graph TD
    subgraph bin["bin coder-execve-wrapper (src/bin)"]
        BIN["main (alias de main_execve_wrapper)"]
    end

    subgraph lib["lib coder_shell_escalation (lib.rs facade)"]
        ROOT["pub use unix::* (cfg unix)"]
    end

    subgraph unix["mod unix (prive)"]
        PROTO["escalate_protocol<br/>(EscalateRequest / EscalateResponse<br/>EscalateAction / EscalationDecision<br/>SuperExecMessage / SuperExecResult)"]
        POLICY["escalation_policy<br/>(trait EscalationPolicy)"]
        CLIENT["escalate_client<br/>(run_shell_escalation_execve_wrapper)"]
        SERVER["escalate_server<br/>(EscalateServer / EscalationSession<br/>ShellCommandExecutor)"]
        WRAP["execve_wrapper<br/>(main_execve_wrapper / ExecveWrapperCli)"]
        SOCK["socket<br/>(AsyncSocket / AsyncDatagramSocket)"]
        SW["stopwatch (Stopwatch)"]
    end

    BIN --> ROOT
    ROOT --> WRAP
    ROOT --> CLIENT
    ROOT --> SERVER
    ROOT --> POLICY
    ROOT --> PROTO
    ROOT --> SW

    WRAP --> CLIENT
    CLIENT --> SOCK
    CLIENT --> PROTO
    SERVER --> SOCK
    SERVER --> PROTO
    SERVER --> POLICY
    POLICY --> PROTO

    PROTO -.->|"approvals (EscalationPermissions)"| CP["coder-protocol"]
    PROTO -.->|"AbsolutePathBuf"| AP["coder-utils-absolute-path"]
    SOCK -.->|"SCM_RIGHTS (socket2 / libc)"| EXT["socket2 / libc"]
    SERVER -.->|"process / select / AsyncFd"| TOK["tokio / tokio-util"]
```

## 6. Diagramme de flux (execve intercepté → décision)

```mermaid
flowchart TD
    A["zsh patche intercepte exec()<br/>(via EXEC_WRAPPER)"] --> B["coder-execve-wrapper (file, argv)"]
    B --> C["lit AILIANCE_CODER_ESCALATE_SOCKET<br/>(socket datagramme herite)"]
    C --> D["AsyncSocket::pair() (server, client)<br/>+ handshake (envoi du bout server via SCM_RIGHTS)"]
    D --> E["envoie EscalateRequest<br/>(file, argv, workdir, env)"]
    E --> F["serveur: EscalationPolicy::determine_action"]
    F --> G{"EscalationDecision"}
    G -->|"Run"| H["EscalateResponse (action = Run)"]
    H --> H2["wrapper: libc::execv(file, argv)<br/>(exec dans le shell sandboxe)"]
    G -->|"Escalate (execution)"| I["EscalateResponse (action = Escalate)"]
    I --> I2["wrapper duplique stdio + envoie SuperExecMessage (+ FD)"]
    I2 --> I3["serveur: prepare_escalated_exec → spawn child<br/>(pre_exec dup2 des FD recus, hors sandbox)"]
    I3 --> I4["serveur renvoie SuperExecResult (exit_code)"]
    I4 --> I5["wrapper retourne exit_code"]
    G -->|"Deny (reason)"| J["EscalateResponse (action = Deny)"]
    J --> J2["wrapper: eprintln(reason) + exit(1)"]
```

## 7. Diagramme de séquence (wrapper ↔ serveur via le FD partagé)

```mermaid
sequenceDiagram
    participant Shell as zsh patche (sandbox)
    participant Wrap as coder-execve-wrapper
    participant DG as Socket datagramme (AILIANCE_CODER_ESCALATE_SOCKET)
    participant Srv as EscalateServer (escalate_task)
    participant Pol as EscalationPolicy
    participant Child as Commande escaladee (hors sandbox)

    Shell->>Wrap: exec(file, argv) intercepte
    Wrap->>Wrap: AsyncSocket::pair() (server, client)
    Wrap->>DG: handshake datagramme + FD(server) via SCM_RIGHTS
    DG->>Srv: receive_with_fds() → 1 FD
    Srv->>Srv: AsyncSocket::from_fd(FD) (socket flux dedie)
    Wrap->>Srv: EscalateRequest (file, argv, workdir, env) [flux]
    Srv->>Pol: determine_action(program, argv, workdir)
    Pol-->>Srv: EscalationDecision

    alt decision = Escalate
        Srv-->>Wrap: EscalateResponse (action = Escalate)
        Wrap->>Srv: SuperExecMessage (fds destinataires) + FD(stdio) via SCM_RIGHTS
        Srv->>Child: spawn (pre_exec: dup2 des FD recus)
        Child-->>Srv: exit status
        Srv-->>Wrap: SuperExecResult (exit_code)
        Wrap-->>Shell: retourne exit_code
    else decision = Run
        Srv-->>Wrap: EscalateResponse (action = Run)
        Wrap->>Shell: libc::execv(file, argv) (exec dans la sandbox)
    else decision = Deny
        Srv-->>Wrap: EscalateResponse (action = Deny, reason)
        Wrap-->>Shell: eprintln(reason) + exit(1)
    end
```

## 8. Points d'attention

- **Unix-only, gardé par `#[cfg(unix)]` partout** : `lib.rs` ne déclare et ne
  réexporte `unix` que sous `#[cfg(unix)]` ; le binaire fournit un stub
  `#[cfg(not(unix))]` qui sort avec `1`. Aucun symbole n'existe hors Unix.
- **Deux types d'actions distincts** : `EscalationDecision` (logique, interne,
  non sérialisée, porte `EscalationExecution`) vs `EscalateAction` (transport,
  sérialisée dans `EscalateResponse`). Le mode d'exécution (`Unsandboxed`,
  `TurnDefault`, `Permissions`) est **consommé côté serveur** par
  `prepare_escalated_exec` et **n'est jamais renvoyé au wrapper**.
- **`unsafe` justifié par la FFI** : la crate manipule directement `cmsghdr`,
  `CMSG_*`, `dup2`, `execv`, `from_raw_fd`. Les helpers `assume_init*` exigent
  que les buffers `MaybeUninit` soient réellement initialisés avant le
  transmute — invariant assuré par les compteurs `filled`/`read` des boucles de
  lecture. Le `pre_exec` (dup2) est `unsafe` car il s'exécute entre `fork` et
  `exec` (contraintes async-signal-safety).
- **Transparence d'exécution voulue** : pour `Run`, le wrapper utilise
  `libc::execv` plutôt que `std::os::unix::process::CommandExt::exec`, car ce
  dernier touche les masques de signaux et fait des `dup2` sur les FD standard,
  ce qu'on veut éviter (commentaire explicite dans `escalate_client`).
- **Gestion du `CLOEXEC`** : `start_session` met **explicitement**
  `set_cloexec(false)` sur le bout client du socket datagramme pour qu'il
  traverse l'`exec` jusqu'au wrapper ; les paires (`AsyncSocket::pair`,
  `AsyncDatagramSocket::pair`) restaurent `CLOEXEC(true)` par défaut. La copie
  parent est fermée juste après le spawn du shell (`after_spawn` / le hook dans
  `exec`).
- **Cadrage des messages** : sur les sockets **flux**, chaque message est un
  préfixe de longueur `u32` little-endian suivi du JSON ; les FD ne voyagent
  qu'avec le **premier** chunk (`include_fds` passe à `false` ensuite). Sur les
  sockets **datagramme**, un seul `sendmsg`/`recvmsg`, payload plafonné à
  `MAX_DATAGRAM_SIZE` (8192) et 16 FD max.
- **Cas `src_fd == dst_fd`** : le `dup2` dans `pre_exec` gère le recouvrement
  (un FD reçu peut atterrir sur le numéro destinataire) ; un test dédié
  (`handle_escalate_session_accepts_received_fds_that_overlap_destinations`)
  force ce cas sur `stdin`.
- **Annulation à deux niveaux** : `parent_cancellation_token` (turn) et
  `session_cancellation_token` (session) sont surveillés dans tous les
  `tokio::select!` ; à l'annulation, le child escaladé est `start_kill()` puis
  `wait()`. `EscalationSession::drop` ferme le socket, annule le token et
  `abort()` la tâche d'écoute.
- **`Stopwatch` ≠ horloge murale** : c'est un chronomètre **pausable** (pauses
  comptées par référence via `active_pauses`) dont le seul effet visible est de
  produire un `CancellationToken` annulé à l'expiration de `limit`.
  `unlimited()` ne déclenche jamais l'annulation. Il sert à implémenter les
  timeouts de commande sans pénaliser les périodes de pause (ex. attente
  d'approbation).
- **`#[allow]` ciblés** : `large_enum_variant` sur `EscalationExecution`
  (variante `Permissions` volumineuse), `useless_conversion`/`expect_used` dans
  `extract_fds` (normalisation de `cmsg_len` non typé uniformément selon les
  cibles).
- **Code de sortie par défaut `127`** : si le child escaladé n'a pas de code de
  sortie (tué par signal), le serveur renvoie `127`.
- **TODO observés (dette)** : (1) `get_escalate_client` devrait défensivement
  refuser d'être appelé plus d'une fois (prise d'ownership du FD) ; (2) le
  transfert des signaux vers la commande escaladée n'est pas implémenté
  (`// TODO: also forward signals over the super-exec socket`).
