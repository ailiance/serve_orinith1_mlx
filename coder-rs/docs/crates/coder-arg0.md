# coder-arg0

> Multiplexeur argv[0] (style busybox) : détecte le nom sous lequel le binaire
> est invoqué et dispatche vers le bon sous-programme (linux-sandbox, apply-patch,
> fs-helper, execve-wrapper) avant de démarrer le runtime Tokio principal.

| | |
|---|---|
| **Couche** | 16 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-arg0` permet de déployer le CLI Coder comme **un seul binaire** qui se
comporte différemment selon `argv[0]` ou `argv[1]`. Au démarrage :

1. Inspecte `argv[0]` (basename) et `argv[1]` pour détecter un alias connu.
2. Si un alias est reconnu, dispatche immédiatement (les fonctions cibles
   terminent ou sortent avec `process::exit` — elles ne retournent pas).
3. Sinon, charge le fichier `.env` depuis `~/.ailiance_coder/.env`
   (**avant** tout thread), installe les alias dans un répertoire temporaire
   de session, le place en tête de `PATH`, puis démarre le runtime Tokio
   multi-thread sur un thread dédié avec une stack de 16 Mio.

Ce que la crate ne fait **pas** : elle ne contient aucune logique applicative
métier, ne gère pas les commandes CLI de haut niveau, et ne lit aucun fichier
de configuration Coder autre que `.env`.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-apply-patch` — fournit `main()` et `apply_patch()`, constantes ARG1.
  - `coder-exec-server` — fournit `run_fs_helper_main()`, `LOCAL_FS`, constante ARG1.
  - `coder-linux-sandbox` (`coder-sandboxing`) — fournit `run_main()`, constante ARG0.
  - `coder-shell-escalation` — fournit `run_shell_escalation_execve_wrapper()`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf::current_dir()`.
  - `coder-utils-home-dir` — `find_coder_home()`.
- **Dépendances externes notables** :
  - `tokio` (`rt-multi-thread`, `enable_all`) — runtime async.
  - `dotenvy` — chargement du `.env`.
  - `tempfile` — répertoire temporaire de session pour les alias.
  - `anyhow` — propagation d'erreurs dans l'API publique.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-app-server`, `coder-app-server-client`, `coder-cli`,
  `coder-core-api`, `coder-exec`, `coder-mcp-server`,
  `coder-test-binary-support`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier source. Contient la totalité de la logique : dispatch, setup PATH, chargement `.env`, janitor, runtime Tokio, tests. |
| `mod tests` | privé (`cfg(test)`) | Tests unitaires du janitor, de la préférence d'alias sandbox, et de la durée de vie du guard async. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct Arg0DispatchPaths` | **pub** | racine | Chemins stables vers les exécutables auxiliaires (`coder_self_exe`, `coder_linux_sandbox_exe`, `main_execve_wrapper_exe`). Transmis à `main_fn` après setup. |
| `struct Arg0PathEntryGuard` | **pub** | racine | Garde-vie du répertoire temporaire de session et du fichier de verrou. Détruit (supprime le tempdir) à la fin de `main_fn`. |
| `impl Arg0PathEntryGuard` | **pub** | racine | Constructeur privé `new`, accesseur public `paths()`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `arg0_dispatch() -> Option<Arg0PathEntryGuard>` | **pub** | racine | Inspecte `argv[0]`/`argv[1]`, dispatche si alias connu (ne retourne pas), sinon charge `.env` et installe les alias PATH. Retourne `None` si l'installation PATH échoue (continue quand même). |
| `arg0_dispatch_or_else<F, Fut>(main_fn: F) -> anyhow::Result<()>` | **pub** | racine | Point d'entrée principal pour les binaires du workspace. Appelle `arg0_dispatch`, spawn un thread `coder-main` (stack 16 Mio), construit un runtime Tokio multi-thread, exécute `main_fn(Arg0DispatchPaths)`. |
| `prepend_path_entry_for_coder_aliases() -> std::io::Result<Arg0PathEntryGuard>` | **pub** | racine | Crée le répertoire temporaire de session sous `~/.ailiance_coder/tmp/arg0/`, y installe les symlinks (Unix) ou scripts `.bat` (Windows), puis place ce répertoire en tête de `PATH`. |
| `Arg0PathEntryGuard::paths(&self) -> &Arg0DispatchPaths` | **pub** | racine | Accesseur aux chemins compilés lors du setup. |
| `Arg0PathEntryGuard::new(temp_dir, lock_file, paths) -> Self` | privé | racine | Constructeur interne. |
| `run_main_with_arg0_guard<F, Fut>(guard, exe, main_fn) -> anyhow::Result<()>` | privé `async` | racine | Reconstruit `Arg0DispatchPaths` (choisit le bon chemin sandbox), appelle `main_fn`, puis drop le guard. |
| `linux_sandbox_exe_path(guard, exe) -> Option<PathBuf>` | privé | racine | Préfère l'alias `coder-linux-sandbox` du guard si disponible, sinon `current_exe`. |
| `build_runtime() -> anyhow::Result<tokio::runtime::Runtime>` | privé | racine | Construit un runtime Tokio multi-thread avec stack workers 16 Mio. |
| `load_dotenv()` | privé | racine | Charge `~/.ailiance_coder/.env` via `dotenvy`, en filtrant les clés `AILIANCE_CODER_*`. |
| `set_filtered<I>(iter: I)` | privé | racine | Itère sur les entrées dotenvy et appelle `set_var` en filtrant le préfixe interdit. |
| `janitor_cleanup(temp_root: &Path) -> std::io::Result<()>` | privé | racine | Supprime les sous-répertoires temporaires de sessions précédentes dont le verrou n'est plus tenu. |
| `try_lock_dir(dir: &Path) -> std::io::Result<Option<File>>` | privé | racine | Tente de verrouiller le `.lock` d'un répertoire de session. Retourne `None` si déjà tenu ou absent. |
| `tests::create_lock(dir: &Path) -> std::io::Result<File>` | privé (`test`) | `tests` | Crée un fichier `.lock` pour les tests. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `APPLY_PATCH_ARG0` | privé `const &str` | racine | `"apply_patch"` — basename de l'alias apply-patch. |
| `MISSPELLED_APPLY_PATCH_ARG0` | privé `const &str` | racine | `"applypatch"` — variante sans underscore tolérée. |
| `EXECVE_WRAPPER_ARG0` | privé `const &str` (Unix uniquement) | racine | `"coder-execve-wrapper"` — basename de l'alias execve-wrapper. |
| `LOCK_FILENAME` | privé `const &str` | racine | `".lock"` — nom du fichier de verrou de session. |
| `TOKIO_WORKER_STACK_SIZE_BYTES` | privé `const usize` | racine | `16 * 1024 * 1024` (16 Mio) — taille de stack Tokio et thread principal. |
| `ILLEGAL_ENV_VAR_PREFIX` | privé `const &str` | racine | `"AILIANCE_CODER_"` — préfixe protégé que `.env` ne peut pas définir. |

### 4.4 API publique exportée (`pub use`)

Aucun réexport : les symboles publics sont définis directement dans `lib.rs`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_arg0 (lib.rs)"]
        DISPATCH["arg0_dispatch()"]
        DISPATCH_OR_ELSE["arg0_dispatch_or_else()"]
        PREPEND["prepend_path_entry_for_coder_aliases()"]
        GUARD["Arg0PathEntryGuard\n+ paths()"]
        PATHS["Arg0DispatchPaths\ncoder_self_exe\ncoder_linux_sandbox_exe\nmain_execve_wrapper_exe"]
        RUN_MAIN["run_main_with_arg0_guard() (privé)"]
        BUILD_RT["build_runtime() (privé)"]
        DOTENV["load_dotenv() (privé)"]
        JANITOR["janitor_cleanup() (privé)"]

        DISPATCH_OR_ELSE --> DISPATCH
        DISPATCH --> PREPEND
        DISPATCH --> DOTENV
        PREPEND --> GUARD
        GUARD --> PATHS
        DISPATCH_OR_ELSE --> BUILD_RT
        DISPATCH_OR_ELSE --> RUN_MAIN
        PREPEND --> JANITOR
    end

    DISPATCH -->|"argv[0] == sandbox"| SANDBOX["coder_linux_sandbox::run_main()"]
    DISPATCH -->|"argv[0] == apply_patch"| APPLY["coder_apply_patch::main()"]
    DISPATCH -->|"argv[1] == fs_helper"| EXEC["coder_exec_server::run_fs_helper_main()"]
    DISPATCH -->|"argv[0] == execve_wrapper (Unix)"| ESC["coder_shell_escalation::run_shell_escalation_execve_wrapper()"]
    DISPATCH -->|"argv[1] == apply_patch arg1"| APPLY2["coder_apply_patch::apply_patch()"]
    DOTENV -->|"dotenvy"| ENV["~/.ailiance_coder/.env"]
    PREPEND -->|"symlinks / .bat"| TMPDIR["tempdir de session\n~/.ailiance_coder/tmp/arg0/coder-arg0XXXXX/"]
```

## 6. Diagramme de flux (démarrage du binaire)

```mermaid
flowchart TD
    START["main() binaire (ex. coder-cli)"] --> A["arg0_dispatch_or_else(main_fn)"]
    A --> B["arg0_dispatch()"]
    B --> C{"argv[0] == execve-wrapper ? (Unix)"}
    C -->|oui| D["run_shell_escalation_execve_wrapper → exit"]
    C -->|non| E{"argv[0] == linux-sandbox ?"}
    E -->|oui| F["coder_linux_sandbox::run_main() → exit"]
    E -->|non| G{"argv[0] == apply_patch ?"}
    G -->|oui| H["coder_apply_patch::main() → exit"]
    G -->|non| I{"argv[1] == fs_helper ARG1 ?"}
    I -->|oui| J["run_fs_helper_main() → exit"]
    I -->|non| K{"argv[1] == apply_patch ARG1 ?"}
    K -->|oui| L["apply_patch(...) → exit"]
    K -->|non| M["load_dotenv()"]
    M --> N["prepend_path_entry_for_coder_aliases()"]
    N --> O{"succès ?"}
    O -->|non| P["eprintln WARNING, guard = None"]
    O -->|oui| Q["guard = Some(Arg0PathEntryGuard)"]
    P --> R["spawn thread 'coder-main' (stack 16 Mio)"]
    Q --> R
    R --> S["build_runtime() Tokio multi-thread"]
    S --> T["run_main_with_arg0_guard(guard, exe, main_fn)"]
    T --> U["reconstruit Arg0DispatchPaths"]
    U --> V["main_fn(paths).await"]
    V --> W["drop(guard) → supprime tempdir"]
    W --> X["fin / anyhow::Result"]
```

## 7. Diagramme de séquence (installation des alias PATH)

```mermaid
sequenceDiagram
    participant Bin as "Binaire appelant"
    participant Dispatch as "arg0_dispatch()"
    participant Prepend as "prepend_path_entry_for_coder_aliases()"
    participant FS as "Système de fichiers"
    participant Env as "Variables d'environnement"

    Bin->>Dispatch: appel
    Dispatch->>Dispatch: inspect argv[0] et argv[1] — aucun alias
    Dispatch->>Dispatch: load_dotenv()
    Dispatch->>Prepend: appel
    Prepend->>FS: create_dir_all(~/.ailiance_coder/tmp/arg0/)
    Prepend->>Prepend: janitor_cleanup() — supprime sessions mortes
    Prepend->>FS: tempdir_in(temp_root) → coder-arg0XXXXX/
    Prepend->>FS: crée .lock et try_lock()
    loop pour chaque alias (apply_patch, linux-sandbox, execve-wrapper…)
        Prepend->>FS: symlink(current_exe, alias) [Unix] / write .bat [Windows]
    end
    Prepend->>Env: set_var("PATH", tempdir + ":" + ancien PATH)
    Prepend-->>Dispatch: Ok(Arg0PathEntryGuard)
    Dispatch-->>Bin: Some(guard)
```

## 8. Points d'attention

- **`unsafe { set_var }` intentionnel** : les deux appels à `set_var` (PATH et
  chargement `.env`) sont protégés par la documentation et le commentaire
  inline qui garantissent qu'ils ont lieu **avant** toute création de thread.
  Le non-respect de cette invariante (ex. appel dans un contexte multi-threadé)
  serait un UB silencieux sur certains systèmes.
- **Builds debug** : en mode `debug_assertions`, la garde sur `coder_home` hors
  du répertoire temp est désactivée, ce qui simplifie les tests locaux sans
  risque en production.
- **Alias Windows via `.bat`** : sous Windows, les symlinks ne sont pas
  disponibles sans élévation, d'où l'utilisation de scripts batch qui
  réinvoquent le binaire avec la constante `AILIANCE_CODER_CORE_APPLY_PATCH_ARG1`.
  La logique Linux/macOS (symlinks + argv[0]) est plus transparente.
- **Janitor TOCTOU** : `janitor_cleanup` gère explicitement la race
  `NotFound` après `read_dir` (un autre processus peut supprimer entre la
  lecture et la suppression). Les erreurs sont tolérées pour ne pas bloquer
  le démarrage.
- **Stack 16 Mio** : le thread principal et les workers Tokio partagent la
  même taille de stack, choisie pour éviter les débordements sur des
  récursions profondes (parsing d'arbres, sérialisation imbriquée).
- **`arg0_dispatch` utilise `unwrap_or_default`** sur argv[0]/argv[1] : si
  les arguments OS ne sont pas UTF-8, le basename est traité comme chaîne
  vide et aucun alias n'est déclenché — comportement safe par défaut.
- **Préfixe `AILIANCE_CODER_` protégé** : la comparaison est faite après
  `to_ascii_uppercase()`, ce qui protège contre les variantes de casse
  mais pas contre les encodages exotiques (limitation documentée).
