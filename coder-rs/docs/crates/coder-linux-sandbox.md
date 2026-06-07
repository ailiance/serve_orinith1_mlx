# coder-linux-sandbox

> Exécutable auxiliaire Linux qui construit l'environnement bac-à-sable
> (bubblewrap + seccomp/`no_new_privs`) puis `exec`ute la commande utilisateur
> dans la vue système-de-fichiers restreinte.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib + bin |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-linux-sandbox` est le **helper bas-niveau Linux** du système de
sandboxing de Coder. Il est invoké par `coder-core` (via `process_exec_tool_call`)
chaque fois qu'une commande shell doit être exécutée dans un environnement restreint.
Le binaire est également réexécuté en lui-même en tant que « stade interne » pour
appliquer seccomp après que bubblewrap a établi la vue système-de-fichiers.

Ses responsabilités sont :

- **Construction de l'espace de noms système-de-fichiers** : génération des
  arguments bubblewrap (`--ro-bind`, `--bind`, `--tmpfs`, `--dev`, etc.) à
  partir d'une `FileSystemSandboxPolicy`, résolution des chemins spéciaux
  (`:root`, `:minimal`, `:workspace_roots`, `:tmpdir`, `:slash_tmp`),
  et masquage des chemins non-lisibles.
- **Isolation réseau** : sélection du mode réseau bubblewrap
  (`FullAccess`, `Isolated`, `ProxyOnly`) ; en mode `ProxyOnly`,
  mise en place d'un pont TCP↔UDS entre le réseau hôte et le réseau isolé.
- **Restrictions en-processus** : `PR_SET_NO_NEW_PRIVS` + filtre seccomp réseau
  (syscalls interdits : `connect`, `bind`, `accept`, `socket` non-AF_UNIX, etc.)
  via `seccompiler`.
- **Fallback Landlock** : chemin de secours (opt-in via `--use-legacy-landlock`)
  qui applique les règles Landlock sur le thread courant.
- **Gestion du cycle de vie bwrap** : `fork`, redirections de signaux
  (`SIGHUP`, `SIGINT`, `SIGQUIT`, `SIGTERM`) vers le processus enfant, attente
  de terminaison et propagation du code de sortie / signal.
- **Nettoyage des montages synthétiques** : registre fichier partagé entre
  instances concurrentes pour ne supprimer les points de montage temporaires
  (fichiers vides, dossiers vides) que lorsque le dernier propriétaire a quitté.
- **Protection contre la création de chemins de métadonnées** : détection et
  suppression en temps-réel des tentatives de création de `.git`, `.agents`,
  `.ailiance_coder` dans les racines inscriptibles.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas le protocole agent/client (SQ/EQ).
- Elle n'effectue pas de décision d'approbation (celle-ci vient de `coder-protocol`
  / `coder-sandboxing`).
- Elle ne gère pas le macOS Seatbelt (autre crate).
- Elle ne lance pas bubblewrap en tant que setuid root ; elle s'appuie sur les
  espaces de noms utilisateur non-privilégiés.

---

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-install-context` — localisation du binaire `bwrap` bundlé via
    `InstallContext::bundled_resource("bwrap")`.
  - `coder-process-hardening` — `disable_process_dumping()` appelé sur les
    processus bridges proxy.
  - `coder-protocol` — `FileSystemSandboxPolicy`, `NetworkSandboxPolicy`,
    `PermissionProfile`, `FileSystemSandboxEntry`, `FileSystemAccessMode`,
    `WritableRoot`, `CoderErr`, `SandboxErr`.
  - `coder-sandboxing` — `find_system_bwrap_in_path()`,
    constante `AILIANCE_CODER_LINUX_SANDBOX_ARG0`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf` omniprésent pour les chemins.
- **Dépendances externes notables** :
  - `clap` (derive) — parsing de la CLI (`LandlockCommand`).
  - `globset` — fallback interne de correspondance glob quand `rg` est absent.
  - `landlock` — règles Landlock sur le thread (fallback).
  - `libc` — toutes les primitives POSIX bas-niveau (`fork`, `execv`,
    `waitpid`, `prctl`, `sigaction`, `inotify`, `ioctl`, etc.).
  - `seccompiler` — construction et installation du filtre BPF réseau.
  - `serde` / `serde_json` — sérialisation du `PermissionProfile` et de
    `ProxyRouteSpec` entre le processus parent et le stade interne.
  - `sha2` — vérification de l'intégrité du binaire `bwrap` bundlé.
  - `url` — parsing des URLs proxy (variables d'environnement).
- **Crates dépendantes** :
  - `coder-arg0` — dépend de `coder-linux-sandbox` pour exposer
    `run_main()` lorsque `argv[0]` vaut `coder-linux-sandbox`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` | — | Façade : déclare tous les modules Linux, exporte `run_main() -> !`. Sur non-Linux, `run_main()` panique. |
| `main.rs` | — | Point d'entrée binaire : appelle `coder_linux_sandbox::run_main()`. |
| `linux_run_main` | privé | Orchestration globale : parsing CLI (`LandlockCommand`), sélection bwrap / legacy Landlock / full-access, stade interne seccomp, fork + wait + nettoyage post-bwrap, registre des montages synthétiques, surveillance des créations protégées (`ProtectedCreateMonitor`). |
| `linux_run_main_tests` | privé `#[cfg(test)]` | Tests unitaires de `linux_run_main` (séparés par `#[path = "…"]`). |
| `bwrap` | privé | Génération des arguments bubblewrap : `create_bwrap_command_args`, `create_filesystem_args`, expansion des globs non-lisibles via `rg` / fallback `globset`, gestion des montages synthétiques (`SyntheticMountTarget`, `ProtectedCreateTarget`) et des chemins symlinks. |
| `launcher` | privé | Sélection du launcher bwrap (`SystemBwrapLauncher` vs `BundledBwrapLauncher` vs `Unavailable`), probe des capacités (`--argv0`, `--perms`), exécution via `libc::execv`. |
| `bundled_bwrap` | privé | Localisation du binaire `bwrap` bundlé (via `InstallContext` puis chemins legacy), vérification SHA-256 (`AILIANCE_CODER_BWRAP_SHA256`), exécution via `/proc/self/fd/<n>`. |
| `bazel_bwrap` | privé | Résolution du binaire `bwrap` dans l'environnement Bazel (runfiles), uniquement en `debug_assertions`. |
| `landlock` | privé | Primitives en-processus : `apply_permission_profile_to_current_thread`, `set_no_new_privs`, filtre seccomp réseau (`Restricted` / `ProxyRouted`), règles Landlock FS (fallback). |
| `exec_util` | privé | Utilitaires bas-niveau : `argv_to_cstrings`, `make_files_inheritable` (clear `FD_CLOEXEC` avant `exec`). |
| `proxy_routing` | privé | Pont proxy géré : planification (`plan_proxy_routes`), création des sockets UDS, bridges host (`TcpListener` ↔ UDS) et local (`TcpListener` ↔ UDS), réécriture des variables d'environnement proxy, montage de l'interface loopback dans le netns isolé. |
| `tests/suite/landlock` | intégration | Tests de bout-en-bout : lecture/écriture, réseau, `.git`/`.ailiance_coder`, symlinks, politiques split. |
| `tests/suite/managed_proxy` | intégration | Tests de bout-en-bout : mode proxy géré, bridges, isolation AF_UNIX. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums)

**`linux_run_main`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct LandlockCommand` | `pub` (Clap `Parser`) | Arguments CLI parsés : `sandbox_policy_cwd`, `command_cwd?`, `permission_profile?`, `use_legacy_landlock`, `apply_seccomp_then_exec`, `allow_network_for_proxy`, `proxy_route_spec?`, `no_proc`, `command`. |
| `struct EffectivePermissions` | privé | Agrégat des politiques résolues : `permission_profile`, `file_system_sandbox_policy`, `network_sandbox_policy`. |
| `enum ResolvePermissionProfileError` | privé | `MissingConfiguration` — profile absent. |
| `struct SyntheticMountTargetRegistration` | privé | Liaison entre `SyntheticMountTarget`, `marker_file` et `marker_dir` dans le registre. |
| `struct ProtectedCreateTargetRegistration` | privé | Liaison entre `ProtectedCreateTarget`, `marker_file` et `marker_dir`. |
| `struct ProtectedCreateMonitor` | privé | Thread de surveillance inotify des créations interdites : `stop: Arc<AtomicBool>`, `violation: Arc<AtomicBool>`, `handle`. |
| `struct ProtectedCreateWatcher` | privé | Wrapper inotify fd : surveille `IN_CREATE \| IN_MOVED_TO \| IN_DELETE_SELF \| IN_MOVE_SELF` sur les répertoires parents des cibles protégées. |
| `enum ProtectedCreateRemoval` | privé | `Directory`, `Other` — type de suppression d'une cible protégée créée. |
| `struct ForwardedSignalMask` | privé | RAII : bloque/restaure le masque sigprocmask pour `SIGHUP`, `SIGINT`, `SIGQUIT`, `SIGTERM`. |
| `struct ForwardedSignalHandlers` | privé | RAII : restaure les handlers `sigaction` précédents après le wait bwrap. |
| `struct InnerSeccompCommandArgs<'a>` | privé | Arguments pour `build_inner_seccomp_command`. |

**`bwrap`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct BwrapOptions` | `pub(crate)` | Options d'invocation : `mount_proc`, `network_mode: BwrapNetworkMode`, `glob_scan_max_depth?`. |
| `enum BwrapNetworkMode` | `pub(crate)` | `FullAccess` (défaut), `Isolated`, `ProxyOnly`. |
| `struct BwrapArgs` | `pub(crate)` | Résultat de la construction des args : `args: Vec<String>`, `preserved_files: Vec<File>`, `synthetic_mount_targets`, `protected_create_targets`. |
| `enum SyntheticMountTargetKind` | `pub(crate)` | `EmptyFile`, `EmptyDirectory`. |
| `struct SyntheticMountTarget` | `pub(crate)` | Cible de montage synthétique : `path`, `kind`, `pre_existing_path?: FileIdentity`. |
| `struct ProtectedCreateTarget` | `pub(crate)` | Chemin protégé contre la création : `path`. |
| `struct FileIdentity` | privé | `dev: u64`, `ino: u64` — identifie un fichier par inode pour distinguer les montages synthétiques des fichiers préexistants. |
| `enum EmptyProtectedMetadataPath` | privé | `File(Metadata)`, `Directory(Metadata)` — classification d'un chemin de métadonnées vide transient. |

**`launcher`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum BubblewrapLauncher` | privé | `System(SystemBwrapLauncher)`, `Bundled(BundledBwrapLauncher)`, `Unavailable`. |
| `struct SystemBwrapLauncher` | privé | `program: AbsolutePathBuf`, `supports_argv0: bool`. |
| `struct SystemBwrapCapabilities` | privé | `supports_argv0: bool`, `supports_perms: bool` — résultat de la probe `bwrap --help`. |

**`bundled_bwrap`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct BundledBwrapLauncher` | `pub(crate)` | `program: AbsolutePathBuf` — chemin du binaire bundlé vérifié. |

**`landlock`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum NetworkSeccompMode` | privé | `Restricted` (bloque tous les sockets réseau sauf AF_UNIX), `ProxyRouted` (autorise AF_INET/AF_INET6, bloque AF_UNIX). |

**`proxy_routing`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ProxyRouteSpec` | `pub(crate)` (serde) | Liste des routes proxy sérialisée : `routes: Vec<ProxyRouteEntry>`. |
| `struct ProxyRouteEntry` | privé (serde) | `env_key: String`, `uds_path: PathBuf` — association variable d'env ↔ socket UDS du bridge. |
| `struct PlannedProxyRoute` | privé | `env_key`, `endpoint: SocketAddr` — résultat du planning. |
| `struct ProxyRoutePlan` | privé | `routes: Vec<PlannedProxyRoute>`, `has_proxy_config: bool`. |

### 4.2 Fonctions et méthodes

**`lib.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fn run_main() -> !` | `pub` | Délègue à `linux_run_main::run_main()` (Linux) ou panique (non-Linux). |

**`linux_run_main`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fn run_main() -> !` | `pub(crate)` | Séquence principale : parse CLI → résout profil → choisit bwrap / legacy / full-access → stade interne seccomp → `exec`. |
| `fn resolve_permission_profile(…) -> Result<EffectivePermissions, …>` | privé | Dérive `FileSystemSandboxPolicy` et `NetworkSandboxPolicy` à partir du `PermissionProfile`. |
| `fn ensure_inner_stage_mode_is_valid(…)` | privé | Panique si `--apply-seccomp-then-exec` + `--use-legacy-landlock` sont combinés. |
| `fn ensure_legacy_landlock_mode_supports_policy(…)` | privé | Panique si la politique nécessite un enforcement direct incompatible avec Landlock. |
| `fn run_bwrap_with_proc_fallback(…) -> !` | privé | Lance bwrap avec `/proc` puis rédémarre sans `/proc` si le montage échoue. |
| `fn bwrap_network_mode(…) -> BwrapNetworkMode` | privé | Sélectionne `ProxyOnly`, `FullAccess` ou `Isolated` selon la politique. |
| `fn build_bwrap_argv(…) -> CoderResult<BwrapArgs>` | privé | Construit le vecteur d'args complet (`bwrap` + filesystem + stade interne). |
| `fn apply_inner_command_argv0(argv: &mut Vec<String>)` | privé | Insère `--argv0 coder-linux-sandbox` (ou remplace le premier arg du stade interne pour les vieux `bwrap`). |
| `fn apply_inner_command_argv0_for_launcher(…)` | privé | Variante testable de la précédente, prend `supports_argv0` en paramètre. |
| `fn preflight_proc_mount_support(…) -> CoderResult<bool>` | privé | Lance `/bin/true` sous bwrap pour tester si `--proc /proc` est supporté. |
| `fn run_or_exec_bwrap(bwrap_args: BwrapArgs) -> !` | privé | `exec_bwrap` direct (sans cibles synthétiques) ou `run_bwrap_in_child_with_synthetic_mount_cleanup`. |
| `fn run_bwrap_in_child_with_synthetic_mount_cleanup(…) -> !` | privé | Fork + exec bwrap enfant, installe forwarders signaux, attend, nettoie montages synthétiques et cibles protégées. |
| `fn run_bwrap_in_child_capture_stderr(…) -> String` | privé | Variante fork+exec qui capture stderr (pour le preflight proc). |
| `fn build_inner_seccomp_command(…) -> Vec<String>` | privé | Construit la commande `coder-linux-sandbox --apply-seccomp-then-exec …` passée à bwrap. |
| `fn exec_or_panic(command: Vec<String>) -> !` | privé | `libc::execvp` avec panic contextuel si échec. |
| `fn register_synthetic_mount_targets(…) -> Vec<…>` | privé | Crée les fichiers/dossiers vides hôtes et enregistre les marqueurs dans le registre partagé. |
| `fn cleanup_synthetic_mount_targets(…)` | privé | Supprime marqueurs + cibles synthétiques si le dernier propriétaire a quitté. |
| `fn register_protected_create_targets(…) -> Vec<…>` | privé | Enregistre les marqueurs pour les cibles protégées contre la création. |
| `fn cleanup_protected_create_targets(…) -> bool` | privé | Supprime marqueurs + cibles créées, retourne `true` si violation détectée. |
| `fn with_synthetic_mount_registry_lock<T>(f: …) -> T` | privé | Verrouillage exclusif `flock` du registre partagé dans `$TMPDIR/coder-bwrap-synthetic-mount-targets-<euid>/lock`. |
| `fn forward_signal_to_bwrap_child(signal: c_int)` | `extern "C"` privé | Handler de signal : stocke dans `PENDING_FORWARDED_SIGNAL` et envoie au groupe de process enfant. |
| `fn install_bwrap_signal_forwarders(pid) -> ForwardedSignalHandlers` | privé | Installe les handlers pour `FORWARDED_SIGNALS`, rejoue les signaux en attente. |
| `fn terminate_with_parent(parent_pid)` | privé | `prctl(PR_SET_PDEATHSIG, SIGTERM)` + vérification `getppid` dans le processus enfant bwrap. |
| `fn is_proc_mount_failure(stderr: &str) -> bool` | privé | Détecte `"Can't mount proc on /newroot/proc"` suivi d'une erreur de permission. |

**`bwrap`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fn create_bwrap_command_args(command, policy, sandbox_cwd, command_cwd, options) -> Result<BwrapArgs>` | `pub(crate)` | Point d'entrée principal : construit l'intégralité des args bwrap ou retourne la commande inchangée pour `DangerFullAccess` + `FullAccess`. |
| `fn create_filesystem_args(policy, cwd, glob_scan_max_depth) -> Result<BwrapArgs>` | privé | Construit les flags de montage filesystem (racine ro, dev, racines inscriptibles, carve-outs protégés, globs non-lisibles). |
| `fn expand_unreadable_globs_with_ripgrep(patterns, cwd, max_depth) -> Result<Vec<AbsolutePathBuf>>` | privé | Développe les patterns glob non-lisibles via `rg --files` (fallback `glob_files`). |
| `fn ripgrep_files(search_root, globs, max_depth) -> Result<Vec<AbsolutePathBuf>>` | privé | Exécute `rg --files --hidden --no-ignore --null` et parse la sortie `\0`-séparée. |
| `fn glob_files(search_root, globs, max_depth) -> Result<Vec<AbsolutePathBuf>>` | privé | Fallback `GlobSetBuilder` + walker récursif quand `rg` est absent. |
| `fn append_protected_create_targets_for_writable_root(…)` | privé | Ajoute des `ProtectedCreateTarget` pour les noms de métadonnées protégés absents sous une racine inscriptible. |
| `fn append_metadata_path_masks_for_writable_root(…)` | privé | Ajoute les sous-chemins en lecture seule pour `.git`, `.agents`, `.ailiance_coder`. |
| `fn should_leave_missing_git_for_parent_repo_discovery(…) -> bool` | privé | Ne masque pas `.git` absent si un dépôt parent existe (pour que `git rev-parse --show-toplevel` fonctionne dans le sandbox). |
| `fn append_unreadable_root_args(…) -> Result<()>` | privé | Émet `--perms 000/111 --tmpfs --remount-ro` (répertoire) ou `--perms 000 --ro-bind-data` (fichier). |
| `fn append_read_only_subpath_args(…) -> Result<()>` | privé | Émet `--ro-bind` pour les sous-chemins existants ; monte `/dev/null` pour les absents. |
| `fn canonical_target_if_symlinked_path(path) -> Option<PathBuf>` | privé | Retourne la cible canonique uniquement si un composant du chemin est un lien symbolique. |
| `fn first_writable_symlink_component_in_path(…) -> Option<PathBuf>` | privé | Détecte les symlinks inscriptibles qui rendraient un masque TOCTOU non fiable. |
| `fn SyntheticMountTarget::missing(path) -> Self` | `pub(crate)` | Crée un target synthétique pour un fichier absent. |
| `fn SyntheticMountTarget::missing_empty_directory(path) -> Self` | `pub(crate)` | Crée un target synthétique pour un répertoire absent. |
| `fn SyntheticMountTarget::existing_empty_file(path, metadata) -> Self` | `pub(crate)` | Crée un target synthétique pour un fichier vide préexistant (avec inode). |
| `fn SyntheticMountTarget::should_remove_after_bwrap(&self, metadata) -> bool` | `pub(crate)` | Vérifie si la cible doit être supprimée après bwrap (fichier vide ou répertoire non modifié). |
| `fn ProtectedCreateTarget::missing(path) -> Self` | `pub(crate)` | Crée une cible protégée contre la création. |

**`launcher`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fn exec_bwrap(argv: Vec<String>, preserved_files: Vec<File>) -> !` | `pub(crate)` | Sélectionne le launcher préféré et `exec`ute bwrap. |
| `fn preferred_bwrap_supports_argv0() -> bool` | `pub(crate)` | Indique si le launcher actif supporte `--argv0`. |
| `fn preferred_bwrap_launcher() -> BubblewrapLauncher` | privé | `OnceLock` : system > bundled > unavailable. |
| `fn system_bwrap_capabilities(path) -> Option<SystemBwrapCapabilities>` | privé | Probe `bwrap --help` pour détecter `--argv0` et `--perms`. |
| `fn exec_system_bwrap(program, argv, preserved_files) -> !` | privé | `make_files_inheritable` + `libc::execv`. |

**`bundled_bwrap`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fn launcher() -> Option<BundledBwrapLauncher>` | `pub(crate)` | Cherche le binaire bundlé via `InstallContext` puis chemins legacy. |
| `fn BundledBwrapLauncher::exec(self, argv, preserved_files) -> !` | `pub(crate)` | Vérifie le SHA-256 (`AILIANCE_CODER_BWRAP_SHA256`), `make_files_inheritable`, `libc::execv` via `/proc/self/fd/<n>`. |
| `fn verify_digest(file, expected, path) -> Result<(), String>` | privé | Compare SHA-256 calculé vs `expected`. |
| `fn parse_sha256_hex(raw: &str) -> Result<[u8; 32], String>` | privé | Parse une chaîne de 64 caractères hexadécimaux. |

**`landlock`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fn apply_permission_profile_to_current_thread(profile, cwd, apply_landlock_fs, allow_network_for_proxy, proxy_routed_network) -> Result<()>` | `pub(crate)` | Applique `no_new_privs` + filtre seccomp + règles Landlock FS (si fallback) sur le thread courant. |
| `fn set_no_new_privs() -> Result<()>` | privé | `prctl(PR_SET_NO_NEW_PRIVS, 1)`. |
| `fn install_network_seccomp_filter_on_current_thread(mode) -> Result<(), SandboxErr>` | privé | Construit et installe le filtre BPF : deny `connect`, `bind`, `accept`, `socket`/`socketpair` non-AF_UNIX (mode `Restricted`) ou non-AF_INET/INET6 (mode `ProxyRouted`), plus `ptrace`, `io_uring_*`, `process_vm_*`. |
| `fn install_filesystem_landlock_rules_on_current_thread(writable_roots) -> Result<()>` | privé | Fallback Landlock : lecture sur `/`, écriture sur `/dev/null` et `writable_roots`, `ABI::V5`, `BestEffort`. |

**`exec_util`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fn argv_to_cstrings(argv: &[String]) -> Vec<CString>` | `pub(crate)` | Convertit `Vec<String>` → `Vec<CString>`, panique si un arg contient un octet nul. |
| `fn make_files_inheritable(files: &[File])` | `pub(crate)` | Efface `FD_CLOEXEC` sur chaque fd pour qu'ils survivent à `exec`. |
| `fn clear_cloexec(fd: c_int)` | privé | `fcntl(F_GETFD)` + `fcntl(F_SETFD, flags & !FD_CLOEXEC)`. |

**`proxy_routing`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `fn prepare_host_proxy_route_spec() -> io::Result<String>` | `pub(crate)` | Planifie les routes depuis l'environnement, crée le répertoire UDS, démarre les bridges hôtes, sérialise `ProxyRouteSpec` en JSON. |
| `fn activate_proxy_routes_in_netns(serialized_spec: &str) -> io::Result<()>` | `pub(crate)` | Dans le netns isolé : démarre les bridges locaux, réécrit les variables proxy, lève l'interface loopback si besoin. |
| `fn plan_proxy_routes(env: &HashMap<…>) -> ProxyRoutePlan` | privé | Filtre les variables proxy et extrait les endpoints loopback parsables. |
| `fn parse_loopback_proxy_endpoint(proxy_url: &str) -> Option<SocketAddr>` | privé | Parse une URL proxy et retourne l'endpoint uniquement s'il est loopback. |
| `fn rewrite_proxy_env_value(proxy_url: &str, local_port: u16) -> Option<String>` | privé | Réécrit l'URL proxy avec `127.0.0.1:<local_port>`. |
| `fn spawn_host_bridge(endpoint, uds_path) -> io::Result<pid_t>` | privé | Fork + `run_host_bridge` : écoute UDS, connecte TCP→endpoint hôte. |
| `fn spawn_local_bridge(uds_path) -> io::Result<u16>` | privé | Fork + `run_local_bridge` : écoute TCP loopback, connecte UDS bridge. |
| `fn bind_local_loopback_listener() -> io::Result<TcpListener>` | privé | Bind sur `127.0.0.1:0`, relève l'interface `lo` si `EADDRNOTAVAIL`. |
| `fn ensure_loopback_interface_up() -> io::Result<()>` | privé | `SIOCGIFFLAGS` + `SIOCSIFFLAGS(IFF_UP)` + `SIOCSIFADDR` sur `lo` via ioctl. |
| `fn harden_bridge_process() -> io::Result<()>` | privé | `PR_SET_PDEATHSIG(SIGTERM)` + `disable_process_dumping()`. |
| `fn proxy_bidirectional(tcp, unix) -> io::Result<()>` | privé | Copie bidirectionnelle TCP ↔ Unix stream en deux threads. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `BWRAP_CHILD_PID` | privé `static AtomicI32` | `linux_run_main` | PID du processus bwrap enfant, utilisé par le handler de signal. |
| `PENDING_FORWARDED_SIGNAL` | privé `static AtomicI32` | `linux_run_main` | Signal reçu avant l'installation du forwarder, rejoué ensuite. |
| `FORWARDED_SIGNALS` | privé `const &[c_int]` | `linux_run_main` | `[SIGHUP, SIGINT, SIGQUIT, SIGTERM]`. |
| `SYNTHETIC_MOUNT_MARKER_SYNTHETIC` | privé `const &[u8]` | `linux_run_main` | `b"synthetic\n"` — marqueur d'un montage entièrement synthétique. |
| `SYNTHETIC_MOUNT_MARKER_EXISTING` | privé `const &[u8]` | `linux_run_main` | `b"existing\n"` — marqueur d'un montage sur fichier/dossier préexistant. |
| `PROTECTED_CREATE_MARKER` | privé `const &[u8]` | `linux_run_main` | `b"protected-create\n"` — marqueur de cible protégée contre la création. |
| `LINUX_PLATFORM_DEFAULT_READ_ROOTS` | privé `const &[&str]` | `bwrap` | `/bin`, `/sbin`, `/usr`, `/etc`, `/lib`, `/lib64`, `/nix/store`, `/run/current-system/sw` — chemins système inclus avec `:minimal`. |
| `MAX_UNREADABLE_GLOB_MATCHES` | privé `const usize` | `bwrap` | `8192` — limite de correspondances pour l'expansion des globs non-lisibles. |
| `SHA256_HEX_LEN` | privé `const usize` | `bundled_bwrap` | `64`. |
| `NULL_SHA256_DIGEST` | privé `const [u8; 32]` | `bundled_bwrap` | `[0; 32]` — digest nul = vérification désactivée. |
| `BAZEL_BWRAP_ENV_VAR` | privé `const &str` | `bazel_bwrap` | `"CARGO_BIN_EXE_bwrap"` (debug seulement). |
| `PROXY_ENV_KEYS` | privé `const &[&str]` | `proxy_routing` | 14 clés proxy reconnues (`HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, `YARN_*`, `NPM_CONFIG_*`, `BUNDLE_*`, `PIP_PROXY`, `DOCKER_*`). |
| `PROXY_SOCKET_DIR_PREFIX` | privé `const &str` | `proxy_routing` | `"coder-linux-sandbox-proxy-"`. |
| `HOST_BRIDGE_READY` | privé `const u8` | `proxy_routing` | `1` — octet de synchronisation de readiness du bridge hôte. |
| `LOOPBACK_INTERFACE_NAME` | privé `const &[u8]` | `proxy_routing` | `b"lo"`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `run_main() -> !` | `linux_run_main::run_main` (via `lib.rs`) |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_linux_sandbox"]
        LIB["lib.rs\nrun_main()"]
        MAIN["main.rs\nbinaire coder-linux-sandbox"]

        subgraph orchestration["Orchestration"]
            RUN["linux_run_main\nLandlockCommand · run_main\nRegistre montages synthétiques\nProtectedCreateMonitor\nForwardedSignalMask"]
        end

        subgraph fs["Filesystem sandbox"]
            BWRAP["bwrap\ncreate_bwrap_command_args\ncreate_filesystem_args\nSyntheticMountTarget\nProtectedCreateTarget\nBwrapNetworkMode"]
        end

        subgraph launch["Lancement bwrap"]
            LAUNCHER["launcher\nexec_bwrap\nBubblewrapLauncher\nSystemBwrapLauncher"]
            BUNDLED["bundled_bwrap\nBundledBwrapLauncher\nverify_digest SHA-256"]
            BAZEL["bazel_bwrap\ncandidate (debug)"]
        end

        subgraph inproc["Restrictions en-processus"]
            LAND["landlock\napply_permission_profile_to_current_thread\nno_new_privs · seccomp BPF\nNetworkSeccompMode"]
        end

        subgraph proxy["Proxy réseau géré"]
            PROXY["proxy_routing\nprepare_host_proxy_route_spec\nactivate_proxy_routes_in_netns\nProxyRouteSpec · bridges TCP-UDS"]
        end

        UTIL["exec_util\nargv_to_cstrings\nmake_files_inheritable"]
    end

    MAIN -->|"appelle"| LIB
    LIB -->|"délègue"| RUN
    RUN -->|"construit args"| BWRAP
    RUN -->|"exec"| LAUNCHER
    RUN -->|"applique profil"| LAND
    RUN -->|"prépare spec"| PROXY
    RUN -->|"stage interne"| PROXY
    LAUNCHER -->|"système"| UTIL
    LAUNCHER -->|"bundlé"| BUNDLED
    BUNDLED -->|"Bazel dev"| BAZEL
    BUNDLED -->|"exec via fd"| UTIL

    crate -.->|"FileSystemSandboxPolicy\nPermissionProfile"| PROTO["coder-protocol"]
    crate -.->|"find_system_bwrap_in_path\nAILIANCE_CODER_LINUX_SANDBOX_ARG0"| SANDBOX["coder-sandboxing"]
    crate -.->|"InstallContext\nbundled_resource"| INSTALL["coder-install-context"]
    crate -.->|"disable_process_dumping"| HARD["coder-process-hardening"]
    crate -.->|"AbsolutePathBuf"| APB["coder-utils-absolute-path"]
```

---

## 6. Diagramme de flux (pipeline d'exécution d'une commande)

```mermaid
flowchart TD
    A["coder-core\nprocess_exec_tool_call"] -->|"spawn coder-linux-sandbox\n--permission-profile JSON\n--sandbox-policy-cwd PATH\n-- commande..."| OUTER["Stade externe\nrun_main()"]

    OUTER --> B{"full_disk_write_access\nAND full network ?"}
    B -->|"oui"| SECONLY["apply_permission_profile\napply_landlock_fs=false\ninstall seccomp reseau"]
    SECONLY --> EXECDIR["execvp commande"]

    B -->|"non"| C{"--use-legacy-landlock ?"}
    C -->|"oui"| LEGACY["apply_permission_profile\napply_landlock_fs=true\nLandlock FS + seccomp"]
    LEGACY --> EXECDIR

    C -->|"non (défaut)"| PROXY_PREP{"allow_network_for_proxy ?"}
    PROXY_PREP -->|"oui"| PREPSPEC["prepare_host_proxy_route_spec\nsockets UDS + bridges hôtes"]
    PROXY_PREP -->|"non"| BWRAP_BUILD

    PREPSPEC --> BWRAP_BUILD["build_inner_seccomp_command\ncoder-linux-sandbox --apply-seccomp-then-exec\n--permission-profile\n--proxy-route-spec"]
    BWRAP_BUILD --> BWRAP_ARGS["create_bwrap_command_args\n--ro-bind / / --dev /dev\n--bind racines inscriptibles\n--ro-bind sous-chemins\n--tmpfs non-lisibles\n--unshare-user/pid/net"]
    BWRAP_ARGS --> PREFLIGHT{"mount_proc preflight OK ?"}
    PREFLIGHT -->|"non"| RETRY["relance sans --proc"]
    PREFLIGHT -->|"oui"| EXEC_BWRAP["exec_bwrap\nSystemBwrapLauncher\nou BundledBwrapLauncher"]

    RETRY --> EXEC_BWRAP

    EXEC_BWRAP --> INNER["Stade interne\n--apply-seccomp-then-exec\ndans le netns/pidns/userns bwrap"]
    INNER --> PROXYACT{"--allow-network-for-proxy ?"}
    PROXYACT -->|"oui"| BRIDGE["activate_proxy_routes_in_netns\nbridges TCP locaux + loopback up\nrewrite HTTP_PROXY env"]
    PROXYACT -->|"non"| APPLY_SECCOMP
    BRIDGE --> APPLY_SECCOMP["apply_permission_profile\nno_new_privs + seccomp BPF reseau"]
    APPLY_SECCOMP --> EXECFINAL["execvp commande utilisateur"]
```

---

## 7. Diagramme de séquence (cycle de vie bwrap avec montages synthétiques)

```mermaid
sequenceDiagram
    participant Core as "coder-core"
    participant Helper as "coder-linux-sandbox (externe)"
    participant Registry as "Registre FS partagé (flock)"
    participant Bwrap as "bwrap (enfant)"
    participant Inner as "coder-linux-sandbox (interne)"
    participant Cmd as "commande utilisateur"

    Core->>Helper: spawn --sandbox-policy-cwd --permission-profile -- cmd

    Helper->>Helper: create_bwrap_command_args\n→ SyntheticMountTarget[], ProtectedCreateTarget[]
    Helper->>Registry: with_synthetic_mount_registry_lock\ncrée fichiers/dossiers hôtes vides\nécrit marqueurs PID

    Helper->>Helper: fork()
    Helper->>Bwrap: exec_bwrap (argv, preserved_files)
    note over Bwrap: --ro-bind / / --bind workspace\n--tmpfs .git --remount-ro\n--unshare-user/pid/net

    Helper->>Helper: install_bwrap_signal_forwarders(bwrap_pid)
    Helper->>Helper: ProtectedCreateMonitor::start\ninotify sur répertoires parents
    Bwrap->>Inner: exec coder-linux-sandbox --apply-seccomp-then-exec
    Inner->>Inner: activate_proxy_routes_in_netns (si proxy)\napply_permission_profile\nno_new_privs + seccomp BPF
    Inner->>Cmd: execvp commande utilisateur
    Cmd-->>Bwrap: exit
    Bwrap-->>Helper: waitpid → status
    Helper->>Helper: ProtectedCreateMonitor::stop\n→ violation?
    Helper->>Registry: with_synthetic_mount_registry_lock\nsupprime marqueurs\nsupprime montages synthétiques\nsi dernier propriétaire
    alt "violation protected_create ET exit_code == 0"
        Helper-->>Core: exit(1)
    else "normal"
        Helper-->>Core: exit(WEXITSTATUS) ou kill(WTERMSIG)
    end
```

---

## 8. Points d'attention

### Sécurité — `unsafe` et invariants FFI

Ce module contient du code `unsafe` intensif pour les appels POSIX bas-niveau.
Les invariants sont les suivants :

- **`libc::execv` / `libc::execvp`** : `program` et toutes les entrées de
  `argv_ptrs` sont des `CString` valides et null-terminées dont la durée de vie
  couvre l'appel. En cas de succès, `execv` ne retourne pas ; la gestion
  d'erreur lit `errno` immédiatement après.
- **`libc::fork`** : après un `fork`, le processus enfant ne doit pas utiliser
  le runtime Tokio ni acquérir de locks Rust. Les processus enfants utilisent
  uniquement des primitives async-signal-safe (libc directe, `_exit`).
- **`libc::inotify_add_watch` / `libc::poll` / `libc::read`** (dans
  `ProtectedCreateWatcher`) : le fd inotify est ouvert avec `IN_NONBLOCK |
  IN_CLOEXEC`, drainé par le thread de surveillance et fermé dans `Drop`.
- **`libc::ioctl(SIOCGIFFLAGS / SIOCSIFFLAGS / SIOCSIFADDR)`** : les champs
  `ifreq` sont initialisés à zéro via `std::mem::zeroed()` puis remplis octet
  par octet. L'accès à `ifr_ifru.ifru_flags` / `ifru_addr` est valide car ces
  unions sont utilisées exclusivement dans le contexte SIOC correspondant.
- **`File::from_raw_fd`** (proxy_routing) : les fd sont créés par `libc::pipe2`
  ou passés depuis le parent. Le `File` prend ownership du fd et le fermera
  à la fin de sa portée.
- **`std::env::set_var`** (proxy_routing) : appelé uniquement dans le processus
  interne avant `exec`, à un point où le processus est encore mono-thread
  (le commentaire in-code le signale explicitement).

### Architecture en deux stades

La crate s'exécute deux fois dans des rôles distincts :
1. **Stade externe** : construit les args bwrap, fork/exec bwrap, surveille et
   nettoie.
2. **Stade interne** (détecté via `--apply-seccomp-then-exec`) : s'exécute
   *dans* le namespace bwrap, applique `no_new_privs` + seccomp, puis `exec`ute
   la commande utilisateur.

Le profil de permission est sérialisé en JSON et passé via `--permission-profile`
pour traverser la frontière exec entre les deux stades.

### Registre de montages synthétiques et concurrence

Plusieurs instances concurrentes de `coder-linux-sandbox` peuvent tourner
simultanément (par exemple dans les sous-agents). Le registre fichier dans
`$TMPDIR/coder-bwrap-synthetic-mount-targets-<euid>/` coordonne l'accès via
`flock(LOCK_EX)` et des marqueurs par PID. Un marqueur stale d'un processus
mort est automatiquement nettoyé. Le `ProtectedCreateMonitor` utilise inotify
pour détecter les créations quasi-instantanément sans polling actif continu.

### Détection `.git` parent

`should_leave_missing_git_for_parent_repo_discovery` évite de masquer `.git`
absent dans une sous-répertoire lorsqu'un dépôt parent existe. Ceci préserve
la résolution `git rev-parse --show-toplevel` depuis le workspace sandboxé.
La condition vérifie la présence d'un fichier `HEAD` dans le `.git` parent
pour filtrer les faux positifs.

### Fallback `rg` → `globset`

L'expansion des globs non-lisibles préfère `rg` (rapide, respecte les dotfiles,
ignore les ignore-files) mais tombe en fallback sur le walker `globset` interne
si `rg` n'est pas installé. Toute autre erreur `rg` est fatale afin que
`deny-read` ne soit pas silencieusement affaibli.

### Vieilles versions de bwrap sans `--argv0`

Ubuntu 20.04/22.04 livrent un `bwrap` < 0.9.0 sans `--argv0`. Dans ce cas,
le chemin du binaire `coder-linux-sandbox` est réécrit comme premier argument
après `--` dans le vecteur bwrap, ce qui préserve l'identification du processus
interne par son `argv[0]`.

### Sécurité proxy géré

En mode `ProxyOnly`, le filtre seccomp `ProxyRouted` autorise `AF_INET` /
`AF_INET6` (pour atteindre le bridge TCP local) mais interdit `AF_UNIX` +
`socketpair` AF_UNIX, empêchant ainsi la création de nouveaux sockets Unix
qui pourraient court-circuiter le bridge. Les bridges héritent de
`harden_bridge_process()` (`PR_SET_PDEATHSIG` + pas de core dump).

### Build script

`build.rs` n'émet qu'une instruction `cargo:rerun-if-env-changed=AILIANCE_CODER_BWRAP_SHA256`,
permettant l'invalidation du cache lorsque le hash du binaire bundlé change.
