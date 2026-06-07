<!--
Documentation détaillée de la crate coder-sandboxing.
Rédaction en français ; identifiants Rust et extraits de code conservés.
Inventaire COMPLET (pub + privé) extrait du code réel, jamais deviné.
-->

# coder-sandboxing

> Abstraction multi-plateforme d'exécution en bac à sable. La crate transforme
> un profil de permissions (`PermissionProfile`) et une commande en une commande
> *sandboxée* concrète selon la plateforme hôte (Seatbelt sur macOS, helper
> `coder-linux-sandbox` bubblewrap/seccomp sur Linux, jeton restreint sur
> Windows) et intègre les contraintes réseau du proxy managé
> (`coder-network-proxy`).

| | |
|---|---|
| **Couche** | 4 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-sandboxing` est la **couche d'abstraction du bac à sable** de coder-rs.
Elle ne lance aucun processus elle-même : elle **calcule** et **assemble** la
ligne de commande sandboxée que la couche d'exécution (coder-core,
coder-exec-server) exécutera ensuite. Ses responsabilités :

- **Sélectionner le backend de sandbox** adapté à la plateforme et à la
  préférence appelante (`SandboxablePreference::{Auto, Require, Forbid}`) via
  `get_platform_sandbox` et `SandboxManager::select_initial`.
- **Transformer une commande brute** (`SandboxCommand`) en requête d'exécution
  sandboxée (`SandboxExecRequest`) via `SandboxManager::transform`, en
  préfixant la commande par l'invocation du backend :
  - **macOS** → `/usr/bin/sandbox-exec` avec une politique SBPL générée.
  - **Linux** → helper `coder-linux-sandbox` (argv `--permission-profile … --`).
  - **Windows** → jeton restreint, commande inchangée (la restriction est
    appliquée en aval par l'exécuteur).
- **Composer les politiques de permissions** : fusion (`merge_*`),
  intersection (`intersect_permission_profiles`), normalisation
  (`normalize_additional_permissions`) et calcul du profil effectif
  (`effective_permission_profile`) à partir d'un profil de base et de
  permissions additionnelles accordées dynamiquement.
- **Décider si un sandbox plateforme est requis**
  (`should_require_platform_sandbox`) en fonction des accès disque/réseau et
  des exigences réseau managées.
- **Intégrer le proxy réseau managé** : exposer la racine du bundle CA MITM en
  lecture (`with_managed_mitm_ca_readable_root`), ouvrir le réseau loopback
  vers le proxy dans la politique Seatbelt et passer `--allow-network-for-proxy`
  au helper Linux.
- **Diagnostiquer l'environnement Linux** : détecter l'absence de bubblewrap
  système, l'impossibilité de créer des *user namespaces*, ou WSL1
  (`system_bwrap_warning`, `find_system_bwrap_in_path`, `is_wsl1`).

**Frontières (ce qu'elle ne fait PAS)** : elle ne *fork/exec* pas, n'applique
pas elle-même seccomp/landlock (c'est le rôle du binaire `coder-linux-sandbox`),
ne gère pas le cycle de vie du proxy (rôle de `coder-network-proxy`), et ne
définit pas les types de permissions (rôle de `coder-protocol`). Elle est un
**traducteur de politiques** : entrée = profil + commande, sortie = argv
sandboxé + métadonnées.

## 2. Position architecturale

- **Couche** : 4.
- **Dépendances internes** (crates du workspace) :
  - `coder-network-proxy` — type `NetworkProxy`, clés d'env proxy
    (`PROXY_URL_ENV_KEYS`, `proxy_url_env_value`, `has_proxy_url_env_vars`),
    bundle CA MITM managé.
  - `coder-protocol` — types de permissions et de politique
    (`PermissionProfile`, `FileSystemSandboxPolicy`, `NetworkSandboxPolicy`,
    `SandboxPolicy`, `WritableRoot`, `AdditionalPermissionProfile`,
    `WindowsSandboxLevel`, `CoderErr`, …).
  - `coder-utils-absolute-path` — `AbsolutePathBuf`,
    `canonicalize_preserving_symlinks`.
- **Dépendances externes notables** :
  - `dunce` — normalisation de chemins (déclaré ; canonicalisation portable).
  - `libc` — `fcntl`/`O_NONBLOCK` pour lire le stderr de la sonde bwrap sans
    bloquer (Linux).
  - `serde_json` — sérialisation du `PermissionProfile` en argument JSON du
    helper Linux.
  - `regex-lite` — échappement (`regex_lite::escape`) pour traduire les globs
    en regex SBPL.
  - `tracing` — logs (`warn!`).
  - `url` — parsing des URL de proxy pour extraire les ports loopback (Seatbelt).
  - `which` — recherche de `bwrap` sur le `PATH` (`which_in_all`).
  - dev : `anyhow`, `async-trait`, `pretty_assertions`, `tempfile`, `tokio`.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-app-server`, `coder-arg0`, `coder-cli`, `coder-core`,
  `coder-exec-server`, `coder-linux-sandbox`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | cfg | Responsabilité |
|--------|-----------|-----|----------------|
| `lib.rs` (racine) | crate | — | Façade : déclare les modules, réexporte l'API publique, fournit le `system_bwrap_warning` no-op hors Linux, et l'impl `From<SandboxTransformError> for CoderErr`. |
| `manager` | privé (`mod manager`) | — | Cœur de la crate : types `SandboxType`, `SandboxablePreference`, `SandboxCommand`, `SandboxExecRequest`, `SandboxTransformRequest`, `SandboxTransformError`, `SandboxManager` (`select_initial`, `transform`) et helpers de sélection/compatibilité. API réexportée à la racine. |
| `policy_transforms` | **pub** | — | Algèbre des permissions : normalisation, fusion, intersection, calcul des politiques FS/réseau effectives, décision `should_require_platform_sandbox`. |
| `landlock` | **pub** | — | Construction de l'argv du helper `coder-linux-sandbox` ; constante d'arg0 ; `allow_network_for_proxy`. (Nom historique « landlock » ; le helper utilise désormais bubblewrap + seccomp par défaut.) |
| `seatbelt` | **pub** | `target_os = "macos"` | Génération de la politique SBPL Seatbelt et de l'argv `sandbox-exec` (accès FS, réseau, sockets UNIX, globs non lisibles). |
| `bwrap` | privé (`mod bwrap`) | `target_os = "linux"` | Diagnostic bubblewrap système : recherche sur PATH, sonde *user namespace*, détection WSL1, messages d'avertissement. |
| `manager::tests` | privé | `cfg(test)` | Tests (`manager_tests.rs`). |
| `policy_transforms::tests` | privé | `cfg(test)` | Tests (`policy_transforms_tests.rs`). |
| `landlock::tests` | privé | `cfg(test)` | Tests (`landlock_tests.rs`). |
| `seatbelt::tests` | privé | `cfg(test)` | Tests (`seatbelt_tests.rs`). |
| `bwrap::tests` | privé | `cfg(test)` | Tests (`bwrap_tests.rs`). |

**Ressources SBPL incluses** (via `include_str!`, module `seatbelt`) :
`seatbelt_base_policy.sbpl`, `seatbelt_network_policy.sbpl`,
`restricted_read_only_platform_defaults.sbpl`.

> Les modules `seatbelt` et `landlock` sont `pub` ; `manager` et `bwrap` sont
> privés et exposés à plat à la racine via `pub use` (voir §4.4). La visibilité
> de plusieurs symboles est **conditionnée par la plateforme** (`#[cfg(...)]`) —
> détaillée dans les tables ci-dessous.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | cfg | Module | Rôle |
|---------|-----------|-----|--------|------|
| `enum SandboxType` | **pub** | — | `manager` | Backend de sandbox : `None`, `MacosSeatbelt`, `LinuxSeccomp`, `WindowsRestrictedToken`. `derive(Clone, Copy, Debug, PartialEq, Eq)`. |
| `enum SandboxablePreference` | **pub** | — | `manager` | Préférence appelante : `Auto`, `Require`, `Forbid`. `derive(Clone, Copy, Debug, PartialEq, Eq)`. |
| `struct SandboxCommand` | **pub** | — | `manager` | Commande brute à sandboxer : `program`, `args`, `cwd`, `env`, `additional_permissions`. |
| `struct SandboxExecRequest` | **pub** | — | `manager` | Requête d'exécution résolue : `command`, `cwd`, `env`, `network`, `sandbox`, `windows_sandbox_level`, `windows_sandbox_private_desktop`, `permission_profile`, `file_system_sandbox_policy`, `network_sandbox_policy`, `arg0`. |
| `struct SandboxTransformRequest<'a>` | **pub** | — | `manager` | Paramètres groupés de `transform` (commande, permissions, sandbox, réseau, cwd, exe helper, drapeaux). |
| `enum SandboxTransformError` | **pub** | — | `manager` | Erreurs de transformation : `MissingLinuxSandboxExecutable`, `Wsl1UnsupportedForBubblewrap` (`cfg(target_os = "linux")`), `SeatbeltUnavailable` (`cfg(not(target_os = "macos"))`). |
| `impl Display for SandboxTransformError` | privé (trait impl) | — | `manager` | Messages d'erreur ; bras `Wsl1…`/`Seatbelt…` sous `#[cfg]`. |
| `impl std::error::Error for SandboxTransformError` | privé (trait impl) | — | `manager` | Marqueur `Error`. |
| `struct SandboxManager` | **pub** | — | `manager` | Type unité (`derive(Default)`) portant `select_initial` et `transform`. |
| `impl SandboxManager` | — | — | `manager` | Méthodes `new`, `select_initial`, `transform`. |
| `impl SandboxType` | — | — | `manager` | Méthode `as_metric_tag`. |
| `impl From<SandboxTransformError> for CoderErr` | privé (trait impl) | — | `lib` | Conversion vers l'erreur protocole (mappe chaque variante). |
| `enum GlobScanDepth` | privé | — | `policy_transforms` | `Bounded(usize)` / `Unbounded` — profondeur de scan des globs. `derive(Debug, Clone, Copy, PartialEq, Eq)`. |
| `struct ProxyPolicyInputs` | privé | macos | `seatbelt` | Entrées de la politique réseau Seatbelt : `ports`, `has_proxy_config`, `allow_local_binding`, `unix_domain_socket_policy`. `derive(Debug, Default)`. |
| `enum UnixDomainSocketPolicy` | privé | macos | `seatbelt` | `AllowAll` / `Restricted { allowed }`. `derive(Debug, Clone)` + `impl Default` → `Restricted { allowed: vec![] }`. |
| `struct UnixSocketPathParam` | privé | macos | `seatbelt` | `index` + `path` d'un socket UNIX autorisé. `derive(Debug, Clone)`. |
| `struct SeatbeltAccessRoot` | privé | macos | `seatbelt` | Racine d'accès SBPL : `root`, `excluded_subpaths`, `protected_metadata_names`. `derive(Debug, Clone)`. |
| `struct CreateSeatbeltCommandArgsParams<'a>` | **pub** | macos | `seatbelt` | Paramètres groupés de `create_seatbelt_command_args` (commande, politiques FS/réseau, cwd, `enforce_managed_network`, `network`, `extra_allow_unix_sockets`). `derive(Debug)`. |

### 4.2 Fonctions et méthodes

#### Module `manager` (privé, réexporté)

| Signature | Visibilité | cfg | Rôle |
|-----------|-----------|-----|------|
| `SandboxType::as_metric_tag(self) -> &'static str` | **pub** | — | Étiquette métrique (`"none"`, `"seatbelt"`, `"seccomp"`, `"windows_sandbox"`). |
| `get_platform_sandbox(windows_sandbox_enabled: bool) -> Option<SandboxType>` | **pub** | — | Backend par défaut de la plateforme courante (`cfg!`). `None` sur Windows si `windows_sandbox_enabled` faux ou plateforme inconnue. |
| `with_managed_mitm_ca_readable_root(permission_profile, managed_mitm_ca_trust_bundle_path: Option<&AbsolutePathBuf>, sandbox_policy_cwd: &Path) -> PermissionProfile` | **pub** | — | Ajoute la racine du bundle CA MITM aux racines lisibles du profil ; no-op si chemin absent. |
| `SandboxManager::new() -> Self` | **pub** | — | Constructeur trivial. |
| `SandboxManager::select_initial(&self, file_system_policy, network_policy, pref, windows_sandbox_level, has_managed_network_requirements) -> SandboxType` | **pub** | — | Choisit le backend selon `pref` ; en `Auto` délègue à `should_require_platform_sandbox`. |
| `SandboxManager::transform(&self, request: SandboxTransformRequest<'_>) -> Result<SandboxExecRequest, SandboxTransformError>` | **pub** | — | Cœur : calcule le profil effectif, préfixe la commande par le backend, renvoie la requête d'exécution. |
| `compatibility_sandbox_policy_for_permission_profile(permissions, cwd: &Path) -> SandboxPolicy` | **pub** | — | Convertit un profil en `SandboxPolicy` *legacy* (fallback `WorkspaceWrite`). |
| `compatibility_workspace_write_policy(file_system_policy, network_policy, cwd: &Path) -> SandboxPolicy` | privé | — | Construit la `SandboxPolicy::WorkspaceWrite` de compatibilité (racines inscriptibles, tmpdir, /tmp). |
| `ensure_linux_bubblewrap_is_supported(file_system_sandbox_policy, use_legacy_landlock, allow_network_for_proxy, is_wsl1) -> Result<(), SandboxTransformError>` | privé | linux | Rejette WSL1 quand bubblewrap est requis. |
| `os_argv_to_strings(argv: Vec<OsString>) -> Vec<String>` | privé | — | Mappe `OsString` → `String` (lossy). |
| `os_string_to_command_component(value: OsString) -> String` | privé | — | `into_string` avec repli `to_string_lossy`. |
| `linux_sandbox_arg0_override(exe: &Path) -> String` | privé | — | Calcule l'arg0 du helper Linux (alias `coder-linux-sandbox` ou chemin réel). |

#### Module `policy_transforms` (pub)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `normalize_additional_permissions(additional_permissions: AdditionalPermissionProfile) -> Result<AdditionalPermissionProfile, String>` | **pub** | Canonicalise les chemins, rejette les globs non-deny, déduplique ; `Err` si entrée glob ≠ deny-read. |
| `merge_permission_profiles(base, permissions: Option<&AdditionalPermissionProfile>) -> Option<AdditionalPermissionProfile>` | **pub** | Union des permissions (réseau OR, FS fusionné). |
| `intersect_permission_profiles(requested, granted, cwd: &Path) -> AdditionalPermissionProfile` | **pub** | Intersection : ne garde que ce qui est à la fois demandé et accordé, conserve les deny contraignants. |
| `effective_file_system_sandbox_policy(file_system_policy, additional_permissions) -> FileSystemSandboxPolicy` | **pub** | Politique FS effective = base + permissions additionnelles (si `Restricted`). |
| `effective_network_sandbox_policy(network_policy, additional_permissions) -> NetworkSandboxPolicy` | **pub** | Politique réseau effective (Enabled/Restricted selon merge). |
| `effective_permission_profile(permission_profile, additional_permissions) -> PermissionProfile` | **pub** | Recompose un `PermissionProfile` à partir des politiques FS/réseau effectives. |
| `should_require_platform_sandbox(file_system_policy, network_policy, has_managed_network_requirements: bool) -> bool` | **pub** | Décide si un sandbox plateforme est nécessaire (accès disque/réseau/managé). |
| `merge_glob_scan_max_depth(left_entries, left_depth, right_entries, right_depth) -> Option<usize>` | privé | Fusionne les profondeurs de scan glob (Unbounded gagne). |
| `effective_glob_scan_depth(entries, depth) -> Option<GlobScanDepth>` | privé | Profondeur effective si au moins une entrée glob-deny existe. |
| `granted_file_system_entry_within_request(requested, requested_policy, requested_read_deny_matcher, granted_entry, cwd) -> bool` | privé | Une entrée accordée tombe-t-elle dans le périmètre demandé ? |
| `retain_constraining_deny_entries(source_entries, accepted_entries, cwd, output_entries) -> Vec<FileSystemSandboxEntry>` | privé | Conserve les deny qui restreignent réellement un grant accepté. |
| `deny_entry_constrains_accepted_grant(deny_entry, accepted_entries, cwd) -> bool` | privé | Un deny chevauche-t-il un grant accepté ? |
| `glob_static_prefix_path(pattern: &str, cwd: &Path) -> Option<AbsolutePathBuf>` | privé | Préfixe statique d'un glob (avant le 1ᵉʳ métacaractère). |
| `paths_overlap(left: &Path, right: &Path) -> bool` | privé | `left.starts_with(right) || right.starts_with(left)`. |
| `access_covers(requested: FileSystemAccessMode, granted: FileSystemAccessMode) -> bool` | privé | Le mode demandé couvre-t-il le mode accordé ? |
| `materialize_cwd_dependent_entry(entry, cwd) -> FileSystemSandboxEntry` | privé | Résout les chemins dépendants du cwd (ProjectRoots, glob relatif). |
| `resolve_permission_path(path: &FileSystemPath, cwd: &Path) -> Option<AbsolutePathBuf>` | privé | Résout un `FileSystemPath` (Path/Special) en chemin absolu. |
| `merge_permission_entries(base, permissions) -> Vec<FileSystemSandboxEntry>` | privé | Union dédupliquée d'entrées FS. |
| `merge_file_system_policy_with_additional_permissions(file_system_policy, additional_permissions) -> FileSystemSandboxPolicy` | privé | Ajoute les entrées additionnelles à une politique `Restricted`. |
| `merge_network_access(base_network_access: bool, additional_permissions) -> bool` | privé | OR du flag réseau de base et additionnel. |

#### Module `landlock` (pub)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `allow_network_for_proxy(enforce_managed_network: bool) -> bool` | **pub** | Retourne `enforce_managed_network` (réseau proxy-only si managé). |
| `create_linux_sandbox_command_args_for_permission_profile(command, command_cwd, permission_profile, sandbox_policy_cwd, use_legacy_landlock, allow_network_for_proxy) -> Vec<String>` | **pub** | Construit l'argv du helper Linux à partir d'un `PermissionProfile` (JSON sérialisé + drapeaux + `--`). |
| `create_linux_sandbox_command_args(command, command_cwd, sandbox_policy_cwd, use_legacy_landlock, allow_network_for_proxy) -> Vec<String>` | privé (`#[cfg_attr(not(test), allow(dead_code))]`) | Variante sans profil (cwd + drapeaux seuls) ; utilisée par les tests. |

#### Module `seatbelt` (pub, `cfg(target_os = "macos")`)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `create_seatbelt_command_args(args: CreateSeatbeltCommandArgsParams<'_>) -> Vec<String>` | **pub** | Génère l'argv `sandbox-exec` (`-p <SBPL>` + `-D<param>=<chemin>` + `--` + commande). |
| `is_loopback_host(host: &str) -> bool` | privé | `localhost`/`127.0.0.1`/`::1`. |
| `proxy_scheme_default_port(scheme: &str) -> u16` | privé | Port par défaut (443 https, 1080 socks, 80 sinon). |
| `proxy_loopback_ports_from_env(env) -> Vec<u16>` | privé | Ports loopback extraits des URL de proxy dans l'env. |
| `proxy_policy_inputs(network, extra_allow_unix_sockets) -> ProxyPolicyInputs` | privé | Agrège ports, config proxy, binding local, politique sockets UNIX. |
| `normalize_path_for_sandbox(path: &Path) -> Option<AbsolutePathBuf>` | privé | Rejette les chemins relatifs, canonicalise si possible. |
| `unix_socket_path_params(proxy) -> Vec<UnixSocketPathParam>` | privé | Sockets UNIX autorisés dédupliqués + index. |
| `unix_socket_path_param_key(index: usize) -> String` | privé | `format!("UNIX_SOCKET_PATH_{index}")`. |
| `unix_socket_dir_params(proxy) -> Vec<(String, PathBuf)>` | privé | Paires `(clé -D, chemin)` des sockets. |
| `unix_socket_policy(proxy) -> String` | privé | Lignes SBPL pour les sockets UNIX (AllowAll ou subpath par socket). |
| `dynamic_network_policy(sandbox_policy, enforce_managed_network, proxy) -> String` | privé (`#[cfg_attr(not(test), allow(dead_code))]`) | Wrapper test : convertit `SandboxPolicy` → `NetworkSandboxPolicy` puis délègue. |
| `dynamic_network_policy_for_network(network_policy, enforce_managed_network, proxy) -> String` | privé | Génère la section réseau SBPL (fail-closed si proxy configuré sans endpoint). |
| `root_absolute_path() -> AbsolutePathBuf` | privé | `AbsolutePathBuf` de `/` (panic si non absolu). |
| `build_seatbelt_access_policy(action, param_prefix, roots) -> (String, Vec<(String, PathBuf)>)` | privé | Construit une règle `(allow <action> …)` avec exclusions et regex de métadonnées protégées. |
| `seatbelt_protected_metadata_name_regex(root, name) -> String` | privé | Regex ancrée pour un nom de métadonnée protégé sous une racine. |
| `protected_metadata_names_for_writable_root(file_system_sandbox_policy, writable_root, cwd) -> Vec<String>` | privé | Noms de métadonnées à protéger pour une racine inscriptible. |
| `build_seatbelt_unreadable_glob_policy(file_system_sandbox_policy, cwd) -> String` | privé | Convertit les globs non lisibles en `(deny file-read*/file-write-unlink (regex …))`. |
| `canonicalize_glob_static_prefix_for_sandbox(pattern: &str) -> Option<String>` | privé | Canonicalise le préfixe statique d'un glob. |
| `seatbelt_regex_for_unreadable_glob(pattern: &str) -> Option<String>` | privé | Traduit un glob git-style en regex SBPL ancrée. |
| `create_seatbelt_command_args_for_legacy_policy(command, sandbox_policy, sandbox_policy_cwd, enforce_managed_network, network) -> Vec<String>` | privé (`#[cfg_attr(not(test), allow(dead_code))]`) | Variante depuis un `SandboxPolicy` legacy ; utilisée par les tests. |

#### Module `bwrap` (privé, `cfg(target_os = "linux")`)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `system_bwrap_warning(permission_profile: &PermissionProfile) -> Option<String>` | **pub** (réexporté) | Avertissement si bubblewrap système manquant/inutilisable (ou WSL1), sinon `None`. |
| `find_system_bwrap_in_path() -> Option<PathBuf>` | **pub** (réexporté) | Localise `bwrap` sur le `PATH` (hors cwd). |
| `is_wsl1() -> bool` | `pub(crate)` | Détecte WSL1 via `/proc/version`. |
| `should_warn_about_system_bwrap(permission_profile) -> bool` | privé | Délègue à `should_require_platform_sandbox`. |
| `system_bwrap_warning_for_path(system_bwrap_path: Option<&Path>) -> Option<String>` | privé | Choisit le message (WSL1 / manquant / user-namespace / aucun). |
| `system_bwrap_has_user_namespace_access(system_bwrap_path, timeout) -> bool` | privé | Sonde `bwrap --unshare-user … /bin/true` avec timeout + lecture stderr non-bloquante. |
| `proc_version_indicates_wsl1(proc_version: &str) -> bool` | privé | Parse `/proc/version` (motif `wsl<N>`, repli `microsoft`). |
| `is_user_namespace_failure(output: &Output) -> bool` | privé | Stderr contient-il un des `USER_NAMESPACE_FAILURES` ? |
| `find_system_bwrap_in_search_paths(search_paths, cwd) -> Option<PathBuf>` | privé | `which_in_all` filtrant les binaires sous le cwd. |

#### Module `lib` (racine)

| Signature | Visibilité | cfg | Rôle |
|-----------|-----------|-----|------|
| `system_bwrap_warning(_permission_profile: &PermissionProfile) -> Option<String>` | **pub** | `not(target_os = "linux")` | No-op retournant `None` (stub multi-plateforme). |

### 4.3 Constantes / statiques

| Symbole | Visibilité | cfg | Module | Valeur / Rôle |
|---------|-----------|-----|--------|---------------|
| `AILIANCE_CODER_LINUX_SANDBOX_ARG0` | **pub** `const &str` | — | `landlock` | `"coder-linux-sandbox"` — basename d'auto-invocation du helper Linux. |
| `MACOS_PATH_TO_SEATBELT_EXECUTABLE` | **pub** `const &str` | macos | `seatbelt` | `"/usr/bin/sandbox-exec"` — chemin durci de `sandbox-exec`. |
| `MACOS_SEATBELT_BASE_POLICY` | privé `const &str` | macos | `seatbelt` | `include_str!("seatbelt_base_policy.sbpl")`. |
| `MACOS_SEATBELT_NETWORK_POLICY` | privé `const &str` | macos | `seatbelt` | `include_str!("seatbelt_network_policy.sbpl")`. |
| `MACOS_RESTRICTED_READ_ONLY_PLATFORM_DEFAULTS` | privé `const &str` | macos | `seatbelt` | `include_str!("restricted_read_only_platform_defaults.sbpl")`. |
| `SYSTEM_BWRAP_PROGRAM` | privé `const &str` | linux | `bwrap` | `"bwrap"`. |
| `MISSING_BWRAP_WARNING` | privé `const &str` | linux | `bwrap` | Message « bubblewrap introuvable sur PATH ». |
| `USER_NAMESPACE_WARNING` | privé `const &str` | linux | `bwrap` | Message « besoin de créer des user namespaces ». |
| `WSL1_BWRAP_WARNING` | `pub(crate)` `const &str` | linux | `bwrap` | Message « WSL1 non supporté ». |
| `USER_NAMESPACE_FAILURES` | privé `const [&str; 4]` | linux | `bwrap` | Signatures stderr d'échec user-namespace. |
| `SYSTEM_BWRAP_PROBE_TIMEOUT` | privé `const Duration` | linux | `bwrap` | `500 ms`. |
| `SYSTEM_BWRAP_PROBE_POLL_INTERVAL` | privé `const Duration` | linux | `bwrap` | `50 ms`. |
| `SYSTEM_BWRAP_PROBE_STDERR_LIMIT_BYTES` | privé `const u64` | linux | `bwrap` | `64 * 1024`. |

### 4.4 API publique exportée (`pub use` dans `lib.rs`)

| Réexport | Source | cfg |
|----------|--------|-----|
| `find_system_bwrap_in_path` | `bwrap::find_system_bwrap_in_path` | linux |
| `system_bwrap_warning` | `bwrap::system_bwrap_warning` | linux |
| `SandboxCommand` | `manager::SandboxCommand` | — |
| `SandboxExecRequest` | `manager::SandboxExecRequest` | — |
| `SandboxManager` | `manager::SandboxManager` | — |
| `SandboxTransformError` | `manager::SandboxTransformError` | — |
| `SandboxTransformRequest` | `manager::SandboxTransformRequest` | — |
| `SandboxType` | `manager::SandboxType` | — |
| `SandboxablePreference` | `manager::SandboxablePreference` | — |
| `compatibility_sandbox_policy_for_permission_profile` | `manager::…` | — |
| `get_platform_sandbox` | `manager::get_platform_sandbox` | — |
| `with_managed_mitm_ca_readable_root` | `manager::with_managed_mitm_ca_readable_root` | — |

> Les modules `policy_transforms`, `landlock` et `seatbelt` sont `pub mod` :
> leurs items `pub` (et la constante `AILIANCE_CODER_LINUX_SANDBOX_ARG0`,
> `MACOS_PATH_TO_SEATBELT_EXECUTABLE`, `CreateSeatbeltCommandArgsParams`,
> `create_seatbelt_command_args`, etc.) sont accessibles via leur chemin de
> module (`coder_sandboxing::policy_transforms::…`), sans `pub use` racine.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_sandboxing (lib.rs)"]
        FACADE["Façade (pub use)<br/>+ From SandboxTransformError pour CoderErr<br/>+ system_bwrap_warning (stub non-linux)"]
    end

    subgraph mgr["mod manager (privé, réexporté)"]
        MGR["SandboxManager<br/>select_initial / transform"]
        TYPES["SandboxType / SandboxablePreference<br/>SandboxCommand / SandboxExecRequest<br/>SandboxTransformRequest / SandboxTransformError"]
        COMPAT["compatibility_sandbox_policy_*<br/>get_platform_sandbox<br/>with_managed_mitm_ca_readable_root"]
    end

    subgraph pt["mod policy_transforms (pub)"]
        EFF["effective_permission_profile<br/>effective_file_system / network_sandbox_policy"]
        ALG["normalize / merge / intersect<br/>should_require_platform_sandbox"]
    end

    subgraph ll["mod landlock (pub)"]
        LLARGS["create_linux_sandbox_command_args_*<br/>allow_network_for_proxy<br/>AILIANCE_CODER_LINUX_SANDBOX_ARG0"]
    end

    subgraph sb["mod seatbelt (pub, cfg macos)"]
        SBARGS["create_seatbelt_command_args<br/>build_seatbelt_access_policy<br/>dynamic_network_policy_for_network"]
        SBPL["*.sbpl (include_str!)"]
    end

    subgraph bw["mod bwrap (privé, cfg linux)"]
        BWDIAG["system_bwrap_warning<br/>find_system_bwrap_in_path / is_wsl1"]
    end

    FACADE --> MGR
    FACADE --> TYPES
    FACADE --> COMPAT
    FACADE -.->|cfg linux| BWDIAG

    MGR -->|"profil effectif"| EFF
    MGR -->|"sélection (Auto)"| ALG
    MGR -->|"cfg linux"| LLARGS
    MGR -->|"cfg macos"| SBARGS
    MGR -->|"cfg linux (WSL1 check)"| BWDIAG
    EFF --> ALG
    SBARGS --> SBPL

    EFF -.->|"PermissionProfile, *SandboxPolicy"| PROTO["coder-protocol"]
    SBARGS -.->|"NetworkProxy, env proxy"| NPROXY["coder-network-proxy"]
    LLARGS -.->|"NetworkProxy (managed CA)"| NPROXY
    ALG -.->|"AbsolutePathBuf"| ABS["coder-utils-absolute-path"]
```

## 6. Diagramme de flux (politique → backend → commande sandboxée)

```mermaid
flowchart TD
    A["select_initial(fs, net, pref, win_level, managed?)"] --> B{"pref ?"}
    B -->|"Forbid"| N0["SandboxType::None"]
    B -->|"Require"| P0["get_platform_sandbox(win_enabled)"]
    B -->|"Auto"| C{"should_require_platform_sandbox(...) ?"}
    C -->|"non"| N0
    C -->|"oui"| P0
    P0 --> T["transform(SandboxTransformRequest)"]
    N0 --> T

    T --> D["effective_permission_profile(permissions, additional)"]
    D --> E["with_managed_mitm_ca_readable_root(profil, bundle CA?, cwd)"]
    E --> F{"sandbox sélectionné ?"}

    F -->|"None"| G0["argv brut (program + args)"]
    F -->|"MacosSeatbelt (cfg macos)"| G1["create_seatbelt_command_args(...)<br/>= sandbox-exec -p (SBPL) -D... -- (cmd)"]
    F -->|"LinuxSeccomp"| G2["ensure_linux_bubblewrap_is_supported(...)<br/>create_linux_sandbox_command_args_for_permission_profile(...)<br/>= coder-linux-sandbox --permission-profile ... -- (cmd)"]
    F -->|"WindowsRestrictedToken"| G3["argv brut (restriction appliquée en aval)"]

    G0 --> H["SandboxExecRequest { command, env, network, sandbox, arg0, ... }"]
    G1 --> H
    G2 --> H
    G3 --> H
```

## 7. Diagramme de séquence (exécution sous contrainte réseau/FS)

```mermaid
sequenceDiagram
    participant Core as "coder-core (appelant)"
    participant Mgr as SandboxManager
    participant PT as policy_transforms
    participant SB as "seatbelt / landlock (backend)"
    participant NP as coder-network-proxy
    participant OS as Processus sandboxé (sandbox-exec / coder-linux-sandbox)

    Core->>Mgr: select_initial(fs, net, pref, win_level, managed?)
    Mgr->>PT: should_require_platform_sandbox(fs, net, managed?)
    PT-->>Mgr: bool
    Mgr-->>Core: SandboxType (ex. LinuxSeccomp)

    Core->>Mgr: transform(SandboxTransformRequest { command, permissions, network, ... })
    Mgr->>PT: effective_permission_profile(permissions, additional)
    PT-->>Mgr: PermissionProfile effectif
    Mgr->>NP: managed_mitm_ca_trust_bundle_path()
    NP-->>Mgr: Option(bundle CA)
    Mgr->>Mgr: with_managed_mitm_ca_readable_root(profil, bundle, cwd)
    Mgr->>SB: construit argv backend (allow_network_for_proxy / ports loopback)
    SB-->>Mgr: argv préfixé (+ arg0 helper)
    Mgr-->>Core: SandboxExecRequest

    Core->>OS: spawn(SandboxExecRequest.command, env, arg0)
    OS->>NP: trafic réseau routé vers le proxy (loopback only)
    OS-->>Core: stdout / stderr / code de sortie
```

## 8. Points d'attention

- **Visibilité conditionnelle par plateforme** : `seatbelt` n'existe que sous
  `target_os = "macos"`, `bwrap` que sous `target_os = "linux"`. Les réexports
  `find_system_bwrap_in_path`/`system_bwrap_warning` sont donc *Linux only* dans
  `lib.rs`, avec un **stub `system_bwrap_warning`** retournant `None` ailleurs.
  L'enum `SandboxTransformError` a des variantes sous `#[cfg]` :
  `Wsl1UnsupportedForBubblewrap` (linux) et `SeatbeltUnavailable`
  (`not(target_os = "macos")`). Le bras `MacosSeatbelt` de `transform` renvoie
  `SeatbeltUnavailable` hors macOS.
- **« landlock » est un nom historique** : malgré le nom du module et du flag
  `use_legacy_landlock`, le helper `coder-linux-sandbox` utilise par défaut
  **bubblewrap + seccomp**. `--use-legacy-landlock` réactive l'ancien chemin
  landlock. Ne pas confondre le module (constructeur d'argv) avec
  l'implémentation réelle du sandbox (binaire séparé).
- **Fail-closed réseau (Seatbelt)** : si une config proxy est présente mais
  qu'aucun endpoint loopback valide n'est inférable, `dynamic_network_policy_for_network`
  retourne une politique **vide** (pas d'accès réseau) plutôt que d'élargir
  silencieusement. Idem quand `enforce_managed_network` est actif sans endpoint.
- **`panic!` tolérés ici** : `landlock.rs` et `seatbelt.rs` utilisent `panic!`
  (cwd non-UTF-8, sérialisation du profil, racine non absolue) malgré
  l'interdiction projet de `panic`. Ce sont des invariants jugés impossibles à
  l'exécution ; à surveiller si la politique clippy du workspace se durcit.
- **Sonde bubblewrap non-bloquante** : `system_bwrap_has_user_namespace_access`
  passe le fd stderr en `O_NONBLOCK` (via `libc::fcntl`) et plafonne la lecture
  à 64 KiB pour ne pas se bloquer sur un descendant qui garderait stderr ouvert
  (cf. test `system_bwrap_probe_does_not_wait_for_descendants…`). Timeout 500 ms,
  poll 50 ms ; en cas de doute (timeout, erreur de spawn), elle **n'émet pas**
  d'avertissement (`return true`).
- **Sécurité des chemins durcis** : `MACOS_PATH_TO_SEATBELT_EXECUTABLE` est figé
  à `/usr/bin/sandbox-exec` (anti-injection PATH) ; `find_system_bwrap_in_path`
  exclut tout `bwrap` situé sous le cwd (anti-exécution depuis le répertoire de
  travail).
- **Algèbre de permissions à trois opérations** : `merge` (union),
  `intersect` (restriction au demandé ∩ accordé), `effective_*` (application au
  profil). L'intersection **conserve les entrées deny contraignantes** des deux
  côtés (`retain_constraining_deny_entries`) pour ne jamais relâcher une
  interdiction. Les globs ne supportent que `deny-read`
  (`normalize_additional_permissions` rejette le reste).
- **Traduction glob → regex SBPL** (`seatbelt_regex_for_unreadable_glob`) gère
  un sous-ensemble git-style : `*`/`?` restent dans un composant, `**/` traverse
  les répertoires, classes `[...]` préservées ; un motif sans métacaractère est
  traité comme chemin exact + sous-arbre.
- **TODO observé** : `SandboxTransformRequest::network` (commentaire `TODO(viyatb)`)
  envisage de passer à `Option<Arc<NetworkProxy>>` pour expliciter l'ownership
  partagé entre runtime et sandbox.
- **Pas de doctests** (`doctest = false`) : la couverture vient des cinq
  `mod tests` (manager, policy_transforms, landlock, seatbelt, bwrap),
  ~3 000 lignes de tests pour ~2 000 lignes de production.
