# coder-utils-pty

> Abstraction unifiée pour le spawn de processus interactifs sous PTY (pseudo-terminal)
> ou sous pipes ordinaires, avec gestion du cycle de vie (stdin, stdout/stderr splitté,
> code de sortie, redimensionnement, terminaison de groupe de processus) et un backend
> Windows ConPTY vendorisé depuis WezTerm.

| | |
|---|---|
| **Couche** | 0 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-pty` fournit une interface unique pour lancer un processus fils — soit
attaché à un pseudo-terminal (mode interactif, REPL, shell), soit relié à des pipes
ordinaires (mode non-interactif, scripts, commandes batch) — et interagir avec lui via
un ensemble de canaux Tokio normalisés :

- **`spawn_pty_process`** : ouvre un PTY (`portable-pty` sur Unix, ConPTY sur Windows),
  y attache le processus, démarre des tâches de lecture/écriture/attente et renvoie un
  `SpawnedProcess`.
- **`spawn_pipe_process` / `spawn_pipe_process_no_stdin`** : même contrat mais via les
  pipes standard de `tokio::process::Command`.
- **`spawn_from_driver`** : construit un `SpawnedProcess` depuis des canaux broadcast
  fournis par un backend externe (ex. connexion réseau), sans process local.
- **`ProcessHandle`** : handle unifié permettant d'écrire sur stdin, redimensionner le
  PTY, fermer stdin, interroger l'état d'exit ou tuer le processus.
- **`process_group`** : module de helpers OS pour isoler les processus fils (setsid,
  PGID, SIGKILL de groupe, parent-death signal Linux).

**Frontières** : la crate ne fait aucun parsing du flux terminal (ANSI, VT100 etc.), ne
gère ni sessions SSH ni protocoles réseau, et ne dépend d'aucune autre crate du
workspace.

Le module `win/` est intégralement issu de WezTerm (licence MIT, Wez Furlong), avec une
correction locale du bug Coder #13945 (inversion succès/échec de `TerminateProcess`).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `portable-pty` — abstraction PTY multiplateforme (Unix natif, base Windows).
  - `tokio` (features : `io-util`, `macros`, `process`, `rt-multi-thread`, `sync`,
    `time`) — runtime async, canaux mpsc/broadcast/oneshot/watch, tâches bloquantes.
  - `anyhow` — propagation d'erreurs.
  - `libc` (Unix) — appels système bas niveau : `openpty`, `setsid`, `setpgid`,
    `killpg`, `prctl`, `ioctl TIOCSWINSZ/TIOCSCTTY`, `fcntl`.
  - `winapi` (Windows) — `CreateProcessW`, `TerminateProcess`, `WaitForSingleObject`,
    `GetExitCodeProcess`, `GetProcessId`.
  - `filedescriptor`, `shared_library`, `lazy_static`, `log` (Windows uniquement) —
    chargement dynamique de `kernel32.dll`/`conpty.dll`.
  - `pretty_assertions` (dev) — assertions de test lisibles.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-app-server`, `coder-core`, `coder-exec-server`, `coder-rmcp-client`,
  `coder-tools`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique : déclare les modules, réexporte l'API, définit `DEFAULT_OUTPUT_BYTES_CAP` et les alias de compatibilité `ExecCommandSession` / `SpawnedPty`. |
| `process` | privé (`mod process`) | Types centraux : `ProcessHandle`, `SpawnedProcess`, `ProcessDriver`, `TerminalSize`, `PtyHandles`, `PtyMasterHandle`, `ChildTerminator` (trait), `ClosureTerminator`. Fonction `combine_output_receivers` et `spawn_from_driver`. |
| `pty` | **pub** (`pub mod pty`) | Backend PTY : `spawn_process`, `spawn_process_with_inherited_fds`, `spawn_process_portable` (portable-pty), `spawn_process_preserving_fds` (Unix, `std::process::Command` + `pre_exec`). Helpers Unix : `open_unix_pty`, `set_cloexec`, `close_inherited_fds_except`. Helpers disponibilité : `conpty_supported`. |
| `pipe` | **pub** (`pub mod pipe`) | Backend pipe : `spawn_process`, `spawn_process_no_stdin`, `spawn_process_no_stdin_with_inherited_fds`, `spawn_process_with_stdin_mode` (générique). Windows : `kill_process`. Enum interne `PipeStdinMode`. |
| `process_group` | **pub** (`pub mod process_group`) | Helpers groupe de processus Unix : `set_process_group`, `detach_from_tty`, `kill_process_group`, `kill_process_group_by_pid`, `terminate_process_group`, `kill_child_process_group`, `set_parent_death_signal` (Linux). Tous no-op sur non-Unix. |
| `win` | privé (`#[cfg(windows)] mod win`) | Backend Windows ConPTY : `WinChild`, `WinChildKiller`, `ConPtySystem`, `ConPtyMasterPty`, `ConPtySlavePty`, `PsuedoCon`, `RawConPty`, `ProcThreadAttributeList`, `Inner`. Chargement dynamique de la DLL ConPTY. |
| `tests` | privé (`#[cfg(test)] mod tests`) | Tests d'intégration multiplateforme : PTY Python REPL, pipe stdin roundtrip, détachement de session, draining stderr, split stdout/stderr, driver-backed, redimensionnement, FDs hérités. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `trait ChildTerminator` | `pub(crate)` | `process` | Contrat de terminaison d'un processus fils : `fn kill(&mut self) -> io::Result<()>`. |
| `struct TerminalSize` | **pub** | `process` | Taille du terminal en cellules (`rows: u16`, `cols: u16`). |
| `impl Default for TerminalSize` | **pub** | `process` | Valeur par défaut : 24 lignes × 80 colonnes. |
| `impl From<TerminalSize> for PtySize` | **pub** | `process` | Conversion vers `portable_pty::PtySize` (pixel à 0). |
| `trait PtyHandleKeepAlive` | `pub(crate)` (Unix) | `process` | Marqueur `Send` pour garder un handle opaque en vie. |
| `enum PtyMasterHandle` | `pub(crate)` | `process` | Variante `Resizable(Box<dyn MasterPty + Send>)` (portable-pty) ou `Opaque { raw_fd, _handle }` (Unix raw). |
| `struct PtyHandles` | **pub** | `process` | Conteneur des handles master/slave PTY conservés pour éviter la fermeture du slave. |
| `impl fmt::Debug for PtyHandles` | **pub** | `process` | Implémentation de débogage minimale. |
| `type ResizeFn` | privé | `process` | `Box<dyn FnMut(TerminalSize) -> anyhow::Result<()> + Send>` — hook de redimensionnement pour les sessions driver-backed. |
| `struct ProcessHandle` | **pub** | `process` | Handle principal d'un processus (PTY ou pipe) : canaux, killer, handles de tâches Tokio, état de sortie. |
| `impl fmt::Debug for ProcessHandle` | **pub** | `process` | Implémentation de débogage minimale. |
| `impl Drop for ProcessHandle` | **pub** | `process` | Appelle `terminate()` à la libération. |
| `struct ClosureTerminator` | privé | `process` | Adapte une closure `FnMut()` en `ChildTerminator`. |
| `impl ChildTerminator for ClosureTerminator` | privé | `process` | Exécute la closure interne lors du kill. |
| `struct SpawnedProcess` | **pub** | `process` | Résultat d'un spawn : `session`, `stdout_rx`, `stderr_rx`, `exit_rx`. |
| `struct ProcessDriver` | **pub** | `process` | Descripteur pour un backend externe : canaux broadcast stdin/stdout/stderr/exit, closure de terminaison, handle d'écriture, hook resize. |
| `struct PtyChildTerminator` | privé | `pty` | `ChildTerminator` pour un PTY portable-pty : délègue au `killer` de `portable-pty` + kill du groupe de processus Unix. |
| `impl ChildTerminator for PtyChildTerminator` | privé | `pty` | Sur Unix : `kill_process_group(pgid)` puis `killer.kill()`. Sur Windows : `killer.kill()`. |
| `struct RawPidTerminator` | privé (Unix) | `pty` | `ChildTerminator` basé sur un PGID brut (`process_group_id: u32`). |
| `impl ChildTerminator for RawPidTerminator` | privé (Unix) | `pty` | Délègue à `kill_process_group(process_group_id)`. |
| `enum PipeStdinMode` | privé | `pipe` | `Piped` (stdin connecté) ou `Null` (stdin fermé). |
| `struct PipeChildTerminator` | privé | `pipe` | `ChildTerminator` pour un processus pipe : PGID sur Unix, PID sur Windows. |
| `impl ChildTerminator for PipeChildTerminator` | privé | `pipe` | Unix : `kill_process_group(pgid)`. Windows : `kill_process(pid)`. |
| `struct WinChild` | **pub** (Windows) | `win` | Processus fils Windows (handle Win32 protégé par `Mutex`). Implémente `Child`, `ChildKiller`, `Future`. |
| `impl Child for WinChild` | **pub** (Windows) | `win` | `try_wait`, `wait`, `process_id`, `as_raw_handle`. |
| `impl ChildKiller for WinChild` | **pub** (Windows) | `win` | `kill` (délègue à `do_kill`), `clone_killer`. |
| `impl Future for WinChild` | **pub** (Windows) | `win` | Polling async sur `WaitForSingleObject` dans un thread dédié. |
| `struct WinChildKiller` | **pub** (Windows) | `win` | Handle de kill détaché du `WinChild` (permet de cloner le killer). |
| `impl ChildKiller for WinChildKiller` | **pub** (Windows) | `win` | `TerminateProcess` direct. |
| `struct ConPtySystem` | **pub** (Windows) | `win/conpty` | Implémentation de `PtySystem` utilisant ConPTY. |
| `impl PtySystem for ConPtySystem` | **pub** (Windows) | `win/conpty` | `openpty` : crée pipes + `PsuedoCon`, retourne `ConPtyMasterPty`/`ConPtySlavePty`. |
| `struct RawConPty` | **pub** (Windows) | `win/conpty` | Handle brut ConPTY exposant `pseudoconsole_handle()` et `into_handles()` pour les intégrateurs. |
| `struct ConPtyMasterPty` | **pub** (Windows) | `win/conpty` | Implémente `MasterPty` : `resize`, `get_size`, `try_clone_reader`, `take_writer`. |
| `struct ConPtySlavePty` | privé (Windows) | `win/conpty` | Implémente `SlavePty` : `spawn_command` via `PsuedoCon::spawn_command`. |
| `struct Inner` | privé (Windows) | `win/conpty` | État interne partagé (Arc/Mutex) entre master et slave : `PsuedoCon`, descripteurs R/W, `PtySize`. |
| `struct PsuedoCon` | **pub** (Windows) | `win/psuedocon` | Wrapper RAII autour de `HPCON` (handle ConPTY). `unsafe impl Send + Sync`. |
| `impl Drop for PsuedoCon` | **pub** (Windows) | `win/psuedocon` | Appelle `ClosePseudoConsole`. |
| `struct ProcThreadAttributeList` | **pub** (Windows) | `win/procthreadattr` | Buffer RAII pour `PROC_THREAD_ATTRIBUTE_LIST` Win32. |
| `impl Drop for ProcThreadAttributeList` | **pub** (Windows) | `win/procthreadattr` | Appelle `DeleteProcThreadAttributeList`. |
| `type HPCON` | **pub** (Windows) | `win/psuedocon` | Alias `HANDLE` — handle opaque ConPTY. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `ProcessHandle::new(writer_tx, killer, reader_handle, reader_abort_handles, writer_handle, wait_handle, exit_status, exit_code, pty_handles, resizer) -> Self` | `pub(crate)` | `process` | Constructeur complet, wrappant chaque champ dans un `StdMutex`. |
| `ProcessHandle::writer_sender(&self) -> mpsc::Sender<Vec<u8>>` | **pub** | `process` | Retourne le sender stdin ; crée un canal mort si déjà fermé. |
| `ProcessHandle::has_exited(&self) -> bool` | **pub** | `process` | Lit `exit_status` (`AtomicBool`, `SeqCst`). |
| `ProcessHandle::exit_code(&self) -> Option<i32>` | **pub** | `process` | Retourne le code de sortie si disponible. |
| `ProcessHandle::resize(&self, size: TerminalSize) -> anyhow::Result<()>` | **pub** | `process` | Tente le resize via `PtyMasterHandle` puis via le hook `resizer`. |
| `ProcessHandle::close_stdin(&self)` | **pub** | `process` | Drop le sender stdin (envoie EOF au processus). |
| `ProcessHandle::request_terminate(&self)` | **pub** | `process` | Kill le processus fils sans aborter les tâches I/O (drain possible). |
| `ProcessHandle::terminate(&self)` | **pub** | `process` | Kill + abort de toutes les tâches (reader, writer, wait). |
| `combine_output_receivers(stdout_rx: mpsc::Receiver<Vec<u8>>, stderr_rx: mpsc::Receiver<Vec<u8>>) -> broadcast::Receiver<Vec<u8>>` | **pub** | `process` | Fusionne stdout et stderr en un seul `broadcast::Receiver`. |
| `spawn_from_driver(driver: ProcessDriver) -> SpawnedProcess` | **pub** | `process` | Adapte un driver externe en `SpawnedProcess` standard, avec tâche de drain post-exit. |
| `resize_raw_pty(raw_fd: RawFd, size: TerminalSize) -> anyhow::Result<()>` | privé (Unix) | `process` | `ioctl TIOCSWINSZ` sur un fd brut. |
| `conpty_supported() -> bool` | **pub** | `pty` | Windows : délègue à `win::conpty_supported()`. Non-Windows : `true`. |
| `spawn_process(program, args, cwd, env, arg0, size) -> Result<SpawnedProcess>` | **pub** | `pty` | Raccourci vers `spawn_process_with_inherited_fds` avec `inherited_fds = &[]`. |
| `spawn_process_with_inherited_fds(program, args, cwd, env, arg0, size, inherited_fds) -> Result<SpawnedProcess>` | **pub** | `pty` | Dispatch : si Unix et `inherited_fds` non vide → `spawn_process_preserving_fds`, sinon → `spawn_process_portable`. |
| `spawn_process_portable(program, args, cwd, env, arg0, size) -> Result<SpawnedProcess>` | privé async | `pty` | Spawn via `portable_pty::PtySystem` ; tâches `spawn_blocking` pour lecture et attente. |
| `spawn_process_preserving_fds(program, args, cwd, env, arg0, size, inherited_fds) -> Result<SpawnedProcess>` | privé async (Unix) | `pty` | Spawn via `std::process::Command` + `pre_exec` : réinitialise les signaux, appelle `setsid`, `TIOCSCTTY`, ferme les FDs non listés. |
| `open_unix_pty(size: TerminalSize) -> Result<(File, File)>` | privé (Unix) | `pty` | `libc::openpty` + `set_cloexec` sur master et slave. |
| `set_cloexec(fd: RawFd) -> io::Result<()>` | privé (Unix) | `pty` | `fcntl F_GETFD` / `F_SETFD FD_CLOEXEC`. |
| `close_inherited_fds_except(preserved_fds: &[RawFd])` | `pub(crate)` (Unix) | `pty` | Dans `pre_exec` : ferme tous les FDs > 2 non listés et sans `FD_CLOEXEC`. |
| `platform_native_pty_system() -> Box<dyn PtySystem + Send>` | privé | `pty` | Windows : `ConPtySystem`. Autres : `native_pty_system()`. |
| `spawn_process(program, args, cwd, env, arg0) -> Result<SpawnedProcess>` | **pub** | `pipe` | Spawn avec stdin pipe (raccourci). |
| `spawn_process_no_stdin(program, args, cwd, env, arg0) -> Result<SpawnedProcess>` | **pub** | `pipe` | Spawn avec stdin fermé (raccourci). |
| `spawn_process_no_stdin_with_inherited_fds(program, args, cwd, env, arg0, inherited_fds) -> Result<SpawnedProcess>` | **pub** | `pipe` | Spawn stdin null + FDs hérités préservés. |
| `spawn_process_with_stdin_mode(program, args, cwd, env, arg0, stdin_mode, inherited_fds) -> Result<SpawnedProcess>` | privé async | `pipe` | Cœur du backend pipe : `tokio::process::Command`, tâches async stdout/stderr, tâche wait. |
| `read_output_stream<R: AsyncRead>(reader, output_tx)` | privé async | `pipe` | Lit en boucle depuis un `AsyncRead` et envoie dans un canal mpsc. |
| `kill_process(pid: u32) -> io::Result<()>` | privé (Windows) | `pipe` | `OpenProcess` + `TerminateProcess` via winapi. |
| `set_parent_death_signal(parent_pid) -> io::Result<()>` | **pub** | `process_group` | Linux : `prctl PR_SET_PDEATHSIG SIGTERM` + re-check du PPID. No-op ailleurs. |
| `detach_from_tty() -> io::Result<()>` | **pub** | `process_group` | Unix : `setsid()` ; si EPERM → `set_process_group()`. No-op non-Unix. |
| `set_process_group() -> io::Result<()>` | **pub** | `process_group` | Unix : `setpgid(0, 0)`. No-op non-Unix. |
| `kill_process_group_by_pid(pid: u32) -> io::Result<()>` | **pub** | `process_group` | Unix : `getpgid(pid)` puis `killpg(pgid, SIGKILL)`. No-op non-Unix. |
| `terminate_process_group(process_group_id: u32) -> io::Result<bool>` | **pub** | `process_group` | Unix : `killpg(pgid, SIGTERM)` ; retourne `Ok(false)` si le groupe n'existe plus. No-op non-Unix. |
| `kill_process_group(process_group_id: u32) -> io::Result<()>` | **pub** | `process_group` | Unix : `killpg(pgid, SIGKILL)`. No-op non-Unix. |
| `kill_child_process_group(child: &mut Child) -> io::Result<()>` | **pub** | `process_group` | Unix : `kill_process_group_by_pid(child.id())`. No-op non-Unix. |
| `PsuedoCon::new(size: COORD, input: FileDescriptor, output: FileDescriptor) -> Result<Self>` | **pub** (Windows) | `win/psuedocon` | `CreatePseudoConsole` avec flag `PSEUDOCONSOLE_RESIZE_QUIRK`. |
| `PsuedoCon::raw_handle(&self) -> HPCON` | **pub** (Windows) | `win/psuedocon` | Retourne le handle brut `HPCON`. |
| `PsuedoCon::resize(&self, size: COORD) -> Result<()>` | **pub** (Windows) | `win/psuedocon` | `ResizePseudoConsole`. |
| `PsuedoCon::spawn_command(&self, cmd: CommandBuilder) -> anyhow::Result<WinChild>` | **pub** (Windows) | `win/psuedocon` | `CreateProcessW` avec `EXTENDED_STARTUPINFO_PRESENT` et attribut `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE`. |
| `RawConPty::new(cols: i16, rows: i16) -> anyhow::Result<Self>` | **pub** (Windows) | `win/conpty` | Crée pipes + `PsuedoCon` et retourne `RawConPty`. |
| `RawConPty::pseudoconsole_handle(&self) -> RawHandle` | **pub** (Windows) | `win/conpty` | Expose le handle Win32 brut. |
| `RawConPty::into_handles(self) -> (PsuedoCon, FileDescriptor, FileDescriptor)` | **pub** (Windows) | `win/conpty` | Décompose sans drop via `ManuallyDrop` + `ptr::read`. |
| `ProcThreadAttributeList::with_capacity(num_attributes: DWORD) -> Result<Self>` | **pub** (Windows) | `win/procthreadattr` | Alloue le buffer via `InitializeProcThreadAttributeList` (double appel : taille puis init). |
| `ProcThreadAttributeList::as_mut_ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST` | **pub** (Windows) | `win/procthreadattr` | Cast du buffer en pointeur Win32. |
| `ProcThreadAttributeList::set_pty(&mut self, con: HPCON) -> Result<()>` | **pub** (Windows) | `win/procthreadattr` | `UpdateProcThreadAttribute` avec `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE`. |
| `WinChild::is_complete(&mut self) -> IoResult<Option<ExitStatus>>` | privé (Windows) | `win` | `GetExitCodeProcess` ; retourne `None` si `STILL_ACTIVE`. |
| `WinChild::do_kill(&mut self) -> IoResult<()>` | privé (Windows) | `win` | `TerminateProcess(proc, 1)` — retour 0 == erreur (bug #13945 corrigé). |
| `conpty_supported() -> bool` | **pub** (Windows) | `win/psuedocon` | Build Windows ≥ 17763 via `RtlGetVersion` de `ntdll.dll`. |
| `windows_build_number() -> Option<u32>` | privé (Windows) | `win/psuedocon` | Charge `ntdll.dll` dynamiquement et appelle `RtlGetVersion`. |
| `load_conpty() -> ConPtyFuncs` | privé (Windows) | `win/psuedocon` | Tente `conpty.dll` (sideloaded), sinon `kernel32.dll`. |
| `create_conpty_handles(size) -> anyhow::Result<(PsuedoCon, FileDescriptor, FileDescriptor)>` | privé (Windows) | `win/conpty` | Crée deux pipes (`Pipe::new()`) + `PsuedoCon`. |
| `resolve_current_directory(cmd) -> Option<Vec<u16>>` | privé (Windows) | `win/psuedocon` | Résout le cwd depuis `USERPROFILE` ou le cwd du `CommandBuilder`. |
| `build_environment_block(cmd) -> Vec<u16>` | privé (Windows) | `win/psuedocon` | Sérialise l'environnement en bloc UTF-16 double-null-terminé. |
| `build_cmdline(cmd) -> anyhow::Result<(Vec<u16>, Vec<u16>)>` | privé (Windows) | `win/psuedocon` | Construit `(exe, cmdline)` en UTF-16 avec quoting Windows. |
| `search_path(cmd, exe) -> OsString` | privé (Windows) | `win/psuedocon` | Résout un exécutable via `PATH`/`PATHEXT`. |
| `append_quoted(arg, cmdline)` | privé (Windows) | `win/psuedocon` | Quoting Windows : échappe backslashes + guillemets. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DEFAULT_OUTPUT_BYTES_CAP` | **pub** `const usize` | `lib.rs` | `1_048_576` (1 MiB) — plafond de sortie recommandé pour les consommateurs. |
| `PSEUDOCONSOLE_RESIZE_QUIRK` | **pub** `const DWORD` (Windows) | `win/psuedocon` | `0x2` — flag passé à `CreatePseudoConsole` pour corriger le quirk de redimensionnement. |
| `PSEUDOCONSOLE_PASSTHROUGH_MODE` | `#[allow(dead_code)]` `const DWORD` (Windows) | `win/psuedocon` | `0x8` — flag passé à `CreatePseudoConsole` pour le mode passthrough (non utilisé actuellement). |
| `MIN_CONPTY_BUILD` | privé `const u32` (Windows) | `win/psuedocon` | `17_763` — build Windows minimal requis pour ConPTY (October 2018 Update). |
| `PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE` | privé `const usize` (Windows) | `win/procthreadattr` | `0x00020016` — identifiant d'attribut Win32 pour associer un ConPTY à un processus. |
| `CONPTY` | privé `static` (Windows, `lazy_static`) | `win/psuedocon` | Instance chargée une fois de `ConPtyFuncs` (`CreatePseudoConsole`, `ResizePseudoConsole`, `ClosePseudoConsole`). |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `spawn_pipe_process` | `pipe::spawn_process` |
| `spawn_pipe_process_no_stdin` | `pipe::spawn_process_no_stdin` |
| `ProcessDriver` | `process::ProcessDriver` |
| `ProcessHandle` | `process::ProcessHandle` |
| `SpawnedProcess` | `process::SpawnedProcess` |
| `TerminalSize` | `process::TerminalSize` |
| `combine_output_receivers` | `process::combine_output_receivers` |
| `spawn_from_driver` | `process::spawn_from_driver` |
| `conpty_supported` | `pty::conpty_supported` |
| `spawn_pty_process` (alias de `pty::spawn_process`) | `pty::spawn_process` |
| `PsuedoCon` | `win::PsuedoCon` (Windows uniquement) |
| `RawConPty` | `win::conpty::RawConPty` (Windows uniquement) |

> Alias de rétro-compatibilité définis dans `lib.rs` :
> - `type ExecCommandSession = ProcessHandle`
> - `type SpawnedPty = SpawnedProcess`

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder-utils-pty (lib.rs)"]
        PUB["Façade publique<br/>spawn_pty_process / spawn_pipe_process(+no_stdin)<br/>ProcessHandle / SpawnedProcess / TerminalSize<br/>combine_output_receivers / spawn_from_driver<br/>conpty_supported<br/>DEFAULT_OUTPUT_BYTES_CAP"]
        ALIASES["Alias rétro-compat<br/>ExecCommandSession / SpawnedPty"]
    end

    subgraph modprocess["mod process (privé)"]
        PH["ProcessHandle"]
        SP["SpawnedProcess"]
        PD["ProcessDriver"]
        TS["TerminalSize"]
        CT["trait ChildTerminator"]
        CLOT["ClosureTerminator"]
        PYHAN["PtyHandles / PtyMasterHandle"]
        COR["combine_output_receivers"]
        SFD["spawn_from_driver"]
        PH --> CT
        PH --> PYHAN
        SFD --> PD
        SFD --> PH
        SFD --> CLOT
        CLOT --> CT
    end

    subgraph modpty["pub mod pty"]
        SP_PORT["spawn_process_portable<br/>(portable-pty)"]
        SP_PFDS["spawn_process_preserving_fds<br/>(Unix: std::process + pre_exec)"]
        SP_FDS["spawn_process_with_inherited_fds"]
        SP_P["spawn_process"]
        CLOSE_FDS["close_inherited_fds_except"]
        OPEN_PTY["open_unix_pty / set_cloexec"]
        PTYKILL["PtyChildTerminator / RawPidTerminator"]
        SP_P --> SP_FDS
        SP_FDS --> SP_PORT
        SP_FDS --> SP_PFDS
        SP_PFDS --> OPEN_PTY
        SP_PFDS --> CLOSE_FDS
        SP_PORT --> PTYKILL
        SP_PFDS --> PTYKILL
    end

    subgraph modpipe["pub mod pipe"]
        SP_PIPE["spawn_process / spawn_process_no_stdin"]
        SP_PIPE_FDS["spawn_process_no_stdin_with_inherited_fds"]
        SP_MODE["spawn_process_with_stdin_mode (générique)"]
        PKILL["PipeChildTerminator"]
        SP_PIPE --> SP_MODE
        SP_PIPE_FDS --> SP_MODE
        SP_MODE --> PKILL
    end

    subgraph modpg["pub mod process_group"]
        PG_FN["set_process_group / detach_from_tty<br/>kill_process_group / kill_process_group_by_pid<br/>terminate_process_group / kill_child_process_group<br/>set_parent_death_signal (Linux)"]
    end

    subgraph modwin["mod win (cfg windows)"]
        WCHILD["WinChild / WinChildKiller"]
        CONPTYSYS["ConPtySystem (impl PtySystem)"]
        PSUEDO["PsuedoCon (RAII HPCON)"]
        RAWCON["RawConPty"]
        PROCATTR["ProcThreadAttributeList"]
        CONPTYSYS --> PSUEDO
        CONPTYSYS --> WCHILD
        PSUEDO --> PROCATTR
    end

    SP_PORT -.->|portable-pty| CONPTYSYS
    PTYKILL --> PG_FN
    PKILL --> PG_FN
    SP_PFDS --> PG_FN
    SP_MODE --> PG_FN
    PUB --> modprocess
    PUB --> modpty
    PUB --> modpipe
    modpty -.->|Windows| modwin
```

## 6. Diagramme de flux (spawn PTY avec FDs hérités, Unix)

```mermaid
flowchart TD
    A["spawn_process_with_inherited_fds(program, args, …, inherited_fds)"]
    A --> B{"inherited_fds vide ?"}
    B -->|oui| C["spawn_process_portable(…)"]
    B -->|non et Unix| D["spawn_process_preserving_fds(…)"]

    C --> C1["platform_native_pty_system()"]
    C1 --> C2["pty_system.openpty(size)"]
    C2 --> C3["pair.slave.spawn_command(cmd)"]
    C3 --> C4["Tâches Tokio : reader + writer + wait"]
    C4 --> C5["ProcessHandle::new(PtyChildTerminator)"]
    C5 --> C6["SpawnedProcess { session, stdout_rx, stderr_rx, exit_rx }"]

    D --> D1["open_unix_pty(size) → (master_fd, slave_fd)"]
    D1 --> D2["std::process::Command::new(program)"]
    D2 --> D3["unsafe pre_exec :<br/>- reset signaux (SIGCHLD, SIGHUP, …)<br/>- sigprocmask(SIG_SETMASK, empty)<br/>- setsid()<br/>- ioctl TIOCSCTTY(stdin=slave)<br/>- close_inherited_fds_except(inherited_fds)"]
    D3 --> D4["command.spawn()"]
    D4 --> D5["drop(slave) — fermeture du côté enfant"]
    D5 --> D6["Tâches Tokio : reader(master) + writer(master) + wait"]
    D6 --> D7["ProcessHandle::new(RawPidTerminator { pgid=child.id() })"]
    D7 --> D8["SpawnedProcess { session, stdout_rx, stderr_rx, exit_rx }"]
```

## 7. Diagramme de séquence (terminaison propre d'un processus pipe)

```mermaid
sequenceDiagram
    participant Caller as Crate appelante
    participant PH as ProcessHandle
    participant CT as PipeChildTerminator
    participant PG as process_group
    participant TK as Tâches Tokio (reader/writer/wait)

    Caller->>PH: terminate()
    PH->>PH: request_terminate()
    PH->>CT: killer.kill()
    CT->>PG: kill_process_group(pgid) [Unix]
    PG-->>CT: SIGKILL envoyé au groupe
    CT-->>PH: Ok(())
    PH->>TK: reader_handle.abort()
    PH->>TK: reader_abort_handles[*].abort()
    PH->>TK: writer_handle.abort()
    PH->>TK: wait_handle.abort()
    TK-->>PH: tâches terminées
    PH-->>Caller: ()

    Note over PH,TK: Drop de ProcessHandle appelle terminate() automatiquement
```

## 8. Points d'attention

### Code vendorisé — module `win/`

Les fichiers `win/mod.rs`, `win/conpty.rs`, `win/psuedocon.rs` et
`win/procthreadattr.rs` sont copiés depuis **WezTerm** (MIT, Wez Furlong). Ils portent
`#![allow(clippy::unwrap_used)]` et d'autres suppressions de lints. Toute mise à jour
depuis l'upstream doit réappliquer le correctif **bug Coder #13945** : `TerminateProcess`
renvoie une valeur **non nulle en cas de succès** (comportement Win32 standard), à
l'inverse du code original de WezTerm qui inversait la condition. Ce correctif se trouve
dans `WinChild::do_kill` et `WinChildKiller::kill`.

### `unsafe` — périmètre et justifications

- `pty.rs` : `libc::openpty`, `libc::fcntl` (FD_CLOEXEC), `libc::ioctl TIOCSCTTY/TIOCSWINSZ`, `libc::close` dans `close_inherited_fds_except`. Les invariants sont garantis par le contrôle du fd avant l'appel (`F_GETFD` vérifié, fd issu de `openpty`).
- `pty.rs` : bloc `unsafe { command.pre_exec(…) }` — s'exécute après `fork()` dans le processus fils avant `exec()`, seule zone autorisée pour les appels async-signal-safe (`libc::signal`, `libc::sigprocmask`, `libc::setsid`, `libc::ioctl`).
- `pipe.rs` : `command.pre_exec` appelant `detach_from_tty` et `set_parent_death_signal` — même contrainte fork/exec.
- `win/psuedocon.rs` : `RawConPty::into_handles` utilise `ManuallyDrop` + `ptr::read` pour décomposer la struct sans appeler les destructeurs — pattern explicitement documenté, valide car chaque champ est `Move`-able.
- `win/mod.rs` : `WinChild::poll` lance un thread `WaitForSingleObject` pour simuler un `Future` — le `Waker` est cloné avant le spawn du thread, ce qui est la seule façon portable avec `winapi` de notifier Tokio.

### Gestion des FDs hérités et risque de deadlock exec

`close_inherited_fds_except` lit `/dev/fd` depuis le processus fils (entre fork et exec).
L'accès à `/dev/fd` est sûr dans ce contexte car aucun thread ne tourne dans le fils
(post-fork single-thread). Les FDs à `FD_CLOEXEC` sont délibérément conservés : la
pipe interne utilisée par `std::process` pour reporter les erreurs d'exec est elle-même
`CLOEXEC` et doit rester ouverte jusqu'à l'exec.

### `spawn_process_preserving_fds` vs `spawn_process_portable`

Les deux chemins PTY Unix sont maintenus en parallèle car `portable-pty` ne supporte pas
la préservation de FDs arbitraires à travers le exec. La variante `preserving_fds` bypass
complètement portable-pty et réimplémente la séquence PTY (openpty, setsid, TIOCSCTTY)
via `libc` directement. Cette duplication est inévitable : **ne pas tenter de les
fusionner** sans valider que portable-pty expose un hook `pre_exec`.

### Drain post-exit dans `spawn_from_driver`

Le `spawn_stream_reader` interne de `spawn_from_driver` utilise un canal `watch::Sender`
(signal `exit_seen`) pour basculer de mode : avant exit, il utilise `tokio::select!`
(prêt à réagir au signal exit) ; après exit, il attend **indéfiniment** la fermeture du
`broadcast::Sender`. Ce design garantit que les derniers octets envoyés après le code de
sortie ne sont pas perdus. Le contrat est que le backend ferme son sender quand tout le
flux a été transmis.

### Comportement de `terminate()` vs `request_terminate()`

`request_terminate()` ne fait que killer le processus (SIGKILL groupe ou
`TerminateProcess`) sans aborter les tâches Tokio, permettant de continuer à drainer la
sortie. `terminate()` abort également les tâches I/O — à utiliser seulement quand on ne
souhaite plus lire la sortie. `Drop` appelle `terminate()` automatiquement.

### Pas de doctests

`doctest = false` dans `Cargo.toml`. La couverture est assurée par les tests d'intégration
de `src/tests.rs`, nécessitant un runtime Tokio multi-thread et, pour certains tests, un
interpréteur Python disponible sur le PATH. Les tests Unix-only sont marqués `#[cfg(unix)]`.

### Dette et TODOs observés

- `_stderr_tx` (pty.rs ligne 171 et 331) : le canal stderr est créé mais jamais alimenté
  côté PTY (un PTY mux stdout et stderr sur le même fd maître). La variable est préfixée
  `_` pour éviter le warning. Un futur refactor pourrait supprimer ce canal côté PTY.
- `PSEUDOCONSOLE_PASSTHROUGH_MODE` est déclaré `#[allow(dead_code)]` — prévu pour un
  usage futur.
- Le `unwrap()` sur `lock()` dans `win/` est hérité du code WezTerm et couvert par le
  `#![allow(clippy::unwrap_used)]` ciblé sur ces fichiers.
