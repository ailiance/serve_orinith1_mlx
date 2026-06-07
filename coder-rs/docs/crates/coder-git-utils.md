# coder-git-utils

> Couche d'abstraction Git du workspace : collecte d'informations de dépôt,
> application de patchs unifiés, gestion de snapshots de référence (baseline),
> calcul de merge-base et création de liens symboliques multi-plateforme.

| | |
|---|---|
| **Couche** | 5 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-git-utils` regroupe toutes les opérations Git nécessaires à l'agent et
au CLI, sans exposer `git2` ni `gix` directement aux crates de niveau supérieur.
Elle couvre trois axes distincts :

1. **Inspection de dépôt** (`info`) : localisation de la racine, branche
   courante et par défaut, hash HEAD, remotes, URL canoniques, log de commits,
   diff par rapport au dernier commit distant.
2. **Application de patchs** (`apply`) : invocation de `git apply --3way` via
   un processus enfant, avec mode preflight (`--check`), analyse structurée de
   la sortie (chemins appliqués / ignorés / en conflit), support du revert et
   gestion du staging préalable.
3. **Gestion de baseline** (`baseline`) : maintien d'un dépôt git interne
   (non destiné à l'utilisateur) utilisé comme snapshot de référence pour les
   mémoires de l'agent, avec diff structuré depuis la dernière réinitialisation.

En complément :
- `branch` : calcul du merge-base entre HEAD et une branche (local ou distant).
- `platform` : création de liens symboliques multiplateforme (Unix / Windows).

**Ce que la crate ne fait PAS** :
- Elle n'implémente pas de protocole de transport Git (pas de push/fetch).
- Elle n'effectue pas de résolution de conflits complexes (laissé à `git` natif).
- Elle n'expose pas l'API `gix` publiquement (usage interne à `baseline`).

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-file-system` — `ExecutorFileSystem` pour la résolution de la racine dans les environnements distants.
  - `coder-protocol` — réexporte `GitSha` depuis `coder_protocol::protocol`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf` pour les chemins validés.
- **Dépendances externes notables** :
  - `anyhow` — gestion d'erreurs dans `baseline` (contextes enchaînés).
  - `chrono` — timestamp dans la signature de commit baseline.
  - `futures` — `join_all` pour les diffs de fichiers non-suivis en parallèle.
  - `gix` — opérations Git bas niveau dans `baseline` (init, commit, tree, blob).
  - `once_cell` + `regex` — parsing de la sortie `git apply` (patterns compilés une fois).
  - `schemars` + `serde` + `ts-rs` — sérialisation / schéma JSON et TypeScript pour `GitInfo`, `CommitLogEntry`.
  - `similar` — génération du diff unifié dans `baseline`.
  - `tempfile` — fichier temporaire de patch dans `apply`.
  - `thiserror` — dérivation de `GitToolingError`.
  - `tokio` — commandes git asynchrones avec timeout dans `info`.
  - `walkdir` — variante `Walkdir` de `GitToolingError`.
- **Crates dépendantes** :
  `coder-analytics`, `coder-app-server`, `coder-cli`, `coder-cloud-tasks`,
  `coder-cloud-tasks-client`, `coder-config`, `coder-core`, `coder-core-plugins`,
  `coder-exec`, `coder-memories-write`, `coder-prompts`, `coder-rollout`,
  `coder-secrets`, `coder-state`, `coder-thread-store`, `coder-tui`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade `pub use` : déclare les modules privés et réexporte toute l'API publique. |
| `apply` | privé | Application de patchs via `git apply --3way`, mode preflight, parsing de sortie, staging. |
| `baseline` | privé | Snapshot git interne (baseline) : init, reset, diff structuré, rendu de diff unifié via `gix` + `similar`. |
| `branch` | privé | Calcul de `merge-base` HEAD ↔ branche avec préférence remote si en avance. |
| `errors` | privé | Enum `GitToolingError` (thiserror). |
| `info` | privé | Collecte asynchrone : racine dépôt, hash, branche, remotes, URL canoniques, diff vers remote, log. |
| `operations` | privé | Primitives de bas niveau : `run_git_for_stdout`, `run_git_for_status`, `ensure_git_repository`, `resolve_head`, `resolve_repository_root`. Injecte `core.hooksPath=/dev/null` systématiquement. |
| `platform` | privé | `create_symlink` : dispatch Unix (`std::os::unix::fs::symlink`) / Windows (`symlink_file` / `symlink_dir`). |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum GitToolingError` | **pub** | `errors` | Erreurs : `GitCommand { command, status, stderr }`, `GitOutputUtf8`, `NotAGitRepository`, `NonRelativePath`, `PathEscapesRepository`, `PathPrefix(StripPrefixError)`, `Walkdir(WalkdirError)`, `Io(io::Error)`. |
| `struct GitInfo` | **pub** | `info` | `commit_hash: Option<GitSha>`, `branch: Option<String>`, `repository_url: Option<String>`. Sérialisable JSON + schéma + TypeScript. |
| `struct GitDiffToRemote` | **pub** | `info` | `sha: GitSha`, `diff: String`. |
| `struct CommitLogEntry` | **pub** | `info` | `sha: String`, `timestamp: i64` (Unix), `subject: String`. |
| `struct ApplyGitRequest` | **pub** | `apply` | Paramètres : `cwd: PathBuf`, `diff: String`, `revert: bool`, `preflight: bool`. |
| `struct ApplyGitResult` | **pub** | `apply` | `exit_code: i32`, `applied_paths`, `skipped_paths`, `conflicted_paths: Vec<String>`, `stdout`, `stderr`, `cmd_for_log: String`. |
| `enum GitBaselineChangeStatus` | **pub** | `baseline` | `Added`, `Modified`, `Deleted`. Impl `label() -> &'static str`. |
| `struct GitBaselineChange` | **pub** | `baseline` | `status: GitBaselineChangeStatus`, `path: String`. |
| `struct GitBaselineDiff` | **pub** | `baseline` | `changes: Vec<GitBaselineChange>`, `unified_diff: String`. Impl `has_changes() -> bool`. |
| `struct GitBaselineFileEntry` | privé | `baseline` | `oid: ObjectId`, `mode: EntryMode`. Snapshot interne pour comparaison. |
| `struct GitRun` | privé | `operations` | `command: String`, `output: std::process::Output`. Résultat intermédiaire de `run_git`. |

### 4.2 Fonctions et méthodes

#### Module `info` (pub)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `get_git_repo_root(base_dir: &Path) -> Option<PathBuf>` | **pub** | Remonte l'arborescence à la recherche de `.git` sans invoquer le binaire git. |
| `get_git_repo_root_with_fs(fs: &dyn ExecutorFileSystem, cwd: &AbsolutePathBuf) -> Option<AbsolutePathBuf>` | **pub** async | Idem via `ExecutorFileSystem` (environnements distants). |
| `collect_git_info(cwd: &Path) -> Option<GitInfo>` | **pub** async | Collecte hash, branche, URL remote en parallèle avec timeout. |
| `get_git_remote_urls(cwd: &Path) -> Option<BTreeMap<String, String>>` | **pub** async | Remotes fetch `{nom → url}`, vérifie d'abord que c'est un dépôt git. |
| `get_git_remote_urls_assume_git_repo(cwd: &Path) -> Option<BTreeMap<String, String>>` | **pub** async | Idem sans vérification préalable. |
| `get_head_commit_hash(cwd: &Path) -> Option<GitSha>` | **pub** async | Hash HEAD via `rev-parse HEAD`. |
| `canonicalize_git_remote_url(url: &str) -> Option<String>` | **pub** | Normalise les variantes d'URL git (SSH SCP, HTTPS, git://, port par défaut supprimé, `.git` supprimé). GitHub → lowercase ; autres hôtes → casse préservée. |
| `get_has_changes(cwd: &Path) -> Option<bool>` | **pub** async | `git status --porcelain` → `true` si sortie non vide. |
| `recent_commits(cwd: &Path, limit: usize) -> Vec<CommitLogEntry>` | **pub** async | Derniers `limit` commits HEAD (sha, timestamp, sujet). |
| `git_diff_to_remote(cwd: &Path) -> Option<GitDiffToRemote>` | **pub** async | SHA distant le plus proche de HEAD + diff complet (tracked + untracked). |
| `default_branch_name(cwd: &Path) -> Option<String>` | **pub** async | Branche par défaut : symbolic-ref → `git remote show` → fallback `main`/`master`. |
| `local_git_branches(cwd: &Path) -> Vec<String>` | **pub** async | Liste des branches locales, branche par défaut en tête. |
| `current_branch_name(cwd: &Path) -> Option<String>` | **pub** async | Branche courante via `git branch --show-current`. |
| `resolve_root_git_project_for_trust(fs: &dyn ExecutorFileSystem, cwd: &AbsolutePathBuf) -> Option<AbsolutePathBuf>` | **pub** async | Résout la racine du dépôt principal (gère les worktrees via `gitdir:` dans `.git`). |

#### Module `info` (privé)

| Signature | Rôle |
|-----------|------|
| `run_git_command_with_timeout(args: &[&str], cwd: &Path) -> Option<Output>` async | Exécute git avec `GIT_OPTIONAL_LOCKS=0`, hooks désactivés, timeout 5 s. |
| `get_git_remotes(cwd: &Path) -> Option<Vec<String>>` async | Liste des remotes avec `origin` en tête. |
| `get_default_branch(cwd: &Path) -> Option<String>` async | Stratégie complète : symbolic-ref, `git remote show`, fallback local. |
| `get_default_branch_local(cwd: &Path) -> Option<String>` async | Fallback `main`/`master` via `rev-parse --verify`. |
| `branch_ancestry(cwd: &Path) -> Option<Vec<String>>` async | Construit la liste ordonnée de branches [courant, défaut, remotes contenant HEAD]. |
| `branch_remote_and_distance(cwd, branch, remotes) -> Option<(Option<GitSha>, usize)>` async | Trouve le SHA distant d'une branche et le nombre de commits d'écart avec HEAD. |
| `find_closest_sha(cwd, branches, remotes) -> Option<GitSha>` async | SHA distant le plus proche de HEAD parmi toutes les branches candidates. |
| `diff_against_sha(cwd, sha) -> Option<String>` async | Diff HEAD..SHA + fichiers untracked (via `git diff --no-index /dev/null <file>`). |
| `parse_git_remote_urls(stdout: &str) -> Option<BTreeMap<String, String>>` | Parse la sortie de `git remote -v` (lignes `(fetch)`). |
| `find_ancestor_git_entry(base_dir: &Path) -> Option<(PathBuf, PathBuf)>` | Remonte l'arborescence pour trouver `.git` (synchro). |
| `find_ancestor_git_entry_with_fs(fs, base_dir) -> Option<(AbsolutePathBuf, AbsolutePathBuf)>` async | Idem via `ExecutorFileSystem`. |
| `canonicalize_git_url_like_remote`, `parse_scp_like_remote`, `canonicalize_git_remote_host_path`, `normalize_remote_host`, `trim_git_suffix` | Helpers de normalisation d'URL. |

#### Module `apply` (pub)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `apply_git_patch(req: &ApplyGitRequest) -> io::Result<ApplyGitResult>` | **pub** | Point d'entrée : résout la racine, écrit le patch dans un fichier temporaire, invoque `git apply --3way` (ou `--check` en preflight), parse la sortie. |
| `extract_paths_from_patch(diff_text: &str) -> Vec<String>` | **pub** | Extrait les chemins depuis les en-têtes `diff --git` (guillemets, C-strings, préfixes `a/`/`b/`). |
| `parse_git_apply_output(stdout: &str, stderr: &str) -> (Vec<String>, Vec<String>, Vec<String>)` | **pub** | Parse la sortie de `git apply` en `(appliqués, ignorés, conflictuels)` via ~20 patterns regex. |
| `stage_paths(git_root: &Path, diff: &str) -> io::Result<()>` | **pub** | Stage les fichiers présents sur disque extraits du patch (best-effort). |

#### Module `apply` (privé)

| Signature | Rôle |
|-----------|------|
| `resolve_git_root(cwd: &Path) -> io::Result<PathBuf>` | `git rev-parse --show-toplevel` synchrone. |
| `write_temp_patch(diff: &str) -> io::Result<(TempDir, PathBuf)>` | Écrit le diff dans un `tempfile::TempDir`. |
| `run_git(cwd, git_cfg, args) -> io::Result<(i32, String, String)>` | Exécute git synchrone, retourne `(code, stdout, stderr)`. |
| `quote_shell(s: &str) -> String` | Shell-quoting simple pour `cmd_for_log`. |
| `render_command_for_log(cwd, cfg, args) -> String` | Formate `(cd <dir> && git ...)` pour le log. |
| `parse_diff_git_paths`, `read_diff_git_token`, `normalize_diff_path`, `unescape_c_string` | Parseurs d'en-têtes diff (C-string, espaces, guillemets). |
| `regex_ci(pat: &str) -> Regex` | Compile un pattern case-insensitive (`(?i)…`). |

#### Module `baseline` (pub)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `reset_git_repository(root: &Path) -> anyhow::Result<()>` | **pub** async | Supprime `.git` existant, crée un dépôt frais avec un commit initial incluant tous les fichiers du répertoire. |
| `ensure_git_baseline_repository(root: &Path) -> anyhow::Result<()>` | **pub** async | Réutilise un `.git` existant valide ; sinon appelle `reset_git_repository`. |
| `diff_since_latest_init(root: &Path) -> anyhow::Result<GitBaselineDiff>` | **pub** async | Compare l'arbre HEAD avec le répertoire courant ; produit `GitBaselineDiff` avec diff unifié via `similar`. |
| `GitBaselineChangeStatus::label(self) -> &'static str` | **pub** | `"A"`, `"M"` ou `"D"`. |
| `GitBaselineDiff::has_changes(&self) -> bool` | **pub** | Vrai si `changes` non vide. |

#### Module `baseline` (privé)

| Signature | Rôle |
|-----------|------|
| `reset_git_repository_sync(root: &Path) -> anyhow::Result<()>` | Corps synchrone de `reset_git_repository` (exécuté dans `spawn_blocking`). |
| `commit_current_tree(repo, message)` | Crée un commit gix avec l'arbre courant. |
| `write_tree(repo, dir) -> anyhow::Result<ObjectId>` | Écrit récursivement l'arbre git (fichiers + symlinks, exclut `.git`). |
| `head_file_entries(repo) -> BTreeMap<String, GitBaselineFileEntry>` | Extrait les entrées de l'arbre HEAD. |
| `current_file_entries(repo, root) -> BTreeMap<String, GitBaselineFileEntry>` | Calcule les OIDs des fichiers courants par hachage sans écriture dans l'object store. |
| `diff_entries(head, current) -> Vec<GitBaselineChange>` | Comparaison ensembliste → Added / Modified / Deleted. |
| `render_unified_diff` / `render_change_diff` | Rendu du diff unifié via `similar::TextDiff`. |
| `write_index_from_head(root)` | `git read-tree --reset HEAD` (hooks désactivés). |
| `coder_signature()` | Construit la signature gix `Coder <noreply@openai.com>`. |
| `remove_git_metadata`, `blob_oid`, `read_head_blob`, `read_current_file_bytes` | Helpers I/O baseline. |
| `file_mode` (unix / non-unix) | Détecte le bit exécutable (Unix uniquement). |
| `os_str_to_bstring`, `path_to_bytes`, `bstr_to_path`, `relative_slash_path`, `path_to_slash_string` | Conversions de chemins spécifiques à la plateforme. |

#### Module `branch` (pub)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `merge_base_with_head(repo_path: &Path, branch: &str) -> Result<Option<String>, GitToolingError>` | **pub** | Calcule le merge-base HEAD / branche ; préfère le remote si en avance sur le local. |

#### Module `branch` (privé)

| Signature | Rôle |
|-----------|------|
| `resolve_branch_ref(repo_root, branch) -> Result<Option<String>, GitToolingError>` | `rev-parse --verify <branch>`. |
| `resolve_upstream_if_remote_ahead(repo_root, branch) -> Result<Option<String>, GitToolingError>` | Retourne le nom de l'upstream si le remote est en avance sur le local. |

#### Module `operations` (pub(crate))

| Signature | Rôle |
|-----------|------|
| `ensure_git_repository(path: &Path) -> Result<(), GitToolingError>` | Vérifie `rev-parse --is-inside-work-tree`. |
| `resolve_head(path: &Path) -> Result<Option<String>, GitToolingError>` | `rev-parse --verify HEAD` ; `None` si dépôt non initialisé. |
| `resolve_repository_root(path: &Path) -> Result<PathBuf, GitToolingError>` | `rev-parse --show-toplevel`. |
| `run_git_for_status<I,S>(dir, args, env) -> Result<(), GitToolingError>` | Exécute git, ignore stdout. |
| `run_git_for_stdout<I,S>(dir, args, env) -> Result<String, GitToolingError>` | Exécute git, retourne stdout trimmé. |

#### Module `platform` (pub)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `create_symlink(source: &Path, link_target: &Path, destination: &Path) -> Result<(), GitToolingError>` | **pub** | Crée un lien symbolique ; sur Windows utilise `source` pour distinguer fichier/répertoire. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `GIT_COMMAND_TIMEOUT` | privé `const TokioDuration` | `info` | `5 s` — timeout de toutes les commandes git async. |
| `DISABLED_HOOKS_PATH` | privé `const &str` | `info`, `operations` | `"/dev/null"` (Unix) / `"NUL"` (Windows) — désactive les hooks configurés. |
| `BASELINE_COMMIT_MESSAGE` | privé `const &str` | `baseline` | Message du commit de baseline initial. |
| Patterns regex (`APPLIED_CLEAN`, `APPLIED_CONFLICTS`, `APPLYING_WITH_REJECTS`, `CHECKING_PATCH`, `UNMERGED_LINE`, `PATCH_FAILED`, `DOES_NOT_APPLY`, `THREE_WAY_START`, `THREE_WAY_FAILED`, `FALLBACK_DIRECT`, `LACKS_BLOB`, `INDEX_MISMATCH`, `NOT_IN_INDEX`, `ALREADY_EXISTS_WT`, `FILE_EXISTS`, `RENAMED_DELETED`, `CANNOT_APPLY_BINARY`, `BINARY_DOES_NOT_APPLY`, `BINARY_INCORRECT_RESULT`, `CANNOT_READ_CURRENT`, `SKIPPED_PATCH`, `CANNOT_MERGE_BINARY_WARN`) | privé `static Lazy<Regex>` | `apply` | 22 patterns case-insensitive pour parser la sortie `git apply`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `ApplyGitRequest` | `apply::ApplyGitRequest` |
| `ApplyGitResult` | `apply::ApplyGitResult` |
| `apply_git_patch` | `apply::apply_git_patch` |
| `extract_paths_from_patch` | `apply::extract_paths_from_patch` |
| `parse_git_apply_output` | `apply::parse_git_apply_output` |
| `stage_paths` | `apply::stage_paths` |
| `GitBaselineChange` | `baseline::GitBaselineChange` |
| `GitBaselineChangeStatus` | `baseline::GitBaselineChangeStatus` |
| `GitBaselineDiff` | `baseline::GitBaselineDiff` |
| `diff_since_latest_init` | `baseline::diff_since_latest_init` |
| `ensure_git_baseline_repository` | `baseline::ensure_git_baseline_repository` |
| `reset_git_repository` | `baseline::reset_git_repository` |
| `merge_base_with_head` | `branch::merge_base_with_head` |
| `GitSha` | `coder_protocol::protocol::GitSha` |
| `GitToolingError` | `errors::GitToolingError` |
| `CommitLogEntry` | `info::CommitLogEntry` |
| `GitDiffToRemote` | `info::GitDiffToRemote` |
| `GitInfo` | `info::GitInfo` |
| `canonicalize_git_remote_url` | `info::canonicalize_git_remote_url` |
| `collect_git_info` | `info::collect_git_info` |
| `current_branch_name` | `info::current_branch_name` |
| `default_branch_name` | `info::default_branch_name` |
| `get_git_remote_urls` | `info::get_git_remote_urls` |
| `get_git_remote_urls_assume_git_repo` | `info::get_git_remote_urls_assume_git_repo` |
| `get_git_repo_root` | `info::get_git_repo_root` |
| `get_git_repo_root_with_fs` | `info::get_git_repo_root_with_fs` |
| `get_has_changes` | `info::get_has_changes` |
| `get_head_commit_hash` | `info::get_head_commit_hash` |
| `git_diff_to_remote` | `info::git_diff_to_remote` |
| `local_git_branches` | `info::local_git_branches` |
| `recent_commits` | `info::recent_commits` |
| `resolve_root_git_project_for_trust` | `info::resolve_root_git_project_for_trust` |
| `create_symlink` | `platform::create_symlink` |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_git_utils (lib.rs — pub use)"]
        INFO["info\ncollect_git_info · get_git_repo_root\nget_head_commit_hash · git_diff_to_remote\nrecent_commits · canonicalize_git_remote_url\ndefault_branch_name · local_git_branches\nresolve_root_git_project_for_trust"]
        APPLY["apply\napply_git_patch · parse_git_apply_output\nextract_paths_from_patch · stage_paths"]
        BASELINE["baseline\nreset_git_repository · ensure_git_baseline_repository\ndiff_since_latest_init"]
        BRANCH["branch\nmerge_base_with_head"]
        ERRORS["errors\nGitToolingError"]
        OPS["operations (pub crate)\nrun_git_for_stdout · run_git_for_status\nensure_git_repository · resolve_head\nresolve_repository_root"]
        PLATFORM["platform\ncreate_symlink"]
    end

    BRANCH --> OPS
    BASELINE --> OPS
    INFO -.->|"async timeout"| TOKIO["tokio::process::Command"]
    APPLY -.->|"sync process"| GITBIN["git binary"]
    OPS -.->|"sync process"| GITBIN
    BASELINE -.->|"git objects"| GIX["gix"]
    BASELINE -.->|"diff texte"| SIMILAR["similar"]

    crate -.->|"GitSha"| PROTO["coder-protocol"]
    crate -.->|"ExecutorFileSystem"| FS["coder-file-system"]
    crate -.->|"AbsolutePathBuf"| ABS["coder-utils-absolute-path"]
```

---

## 6. Diagramme de flux (application d'un patch)

```mermaid
flowchart TD
    A["apply_git_patch(req)"] --> B["resolve_git_root(req.cwd)"]
    B --> C["write_temp_patch(req.diff)\n→ TempDir + patch_path"]
    C --> D{"req.revert AND NOT preflight ?"}
    D -->|oui| E["stage_paths(git_root, diff)\n(best-effort)"]
    D -->|non| F

    E --> F{"req.preflight ?"}
    F -->|oui| G["run_git: apply --check [-R] patch\nparse_git_apply_output"]
    F -->|non| H["run_git: apply --3way [-R] patch\nparse_git_apply_output"]

    G --> I["Trier + dédupliquer applied/skipped/conflicted"]
    H --> I
    I --> J["Retourner ApplyGitResult"]
```

---

## 7. Diagramme de séquence (reset + diff baseline)

```mermaid
sequenceDiagram
    participant Agent as "coder-memories-write (Agent)"
    participant API as "coder_git_utils"
    participant Blocking as "tokio::task::spawn_blocking"
    participant Gix as "gix (libgit2-free)"
    participant FS as "Filesystem"

    Agent->>API: reset_git_repository(root)
    API->>Blocking: spawn_blocking(reset_git_repository_sync)
    Blocking->>FS: remove_dir_all(root/.git)
    Blocking->>Gix: gix::init(root)
    Blocking->>Gix: write_tree(repo, root)
    note right of Gix: parcours récursif, exclut .git
    Gix->>Blocking: ObjectId (tree)
    Blocking->>Gix: repo.commit_as(signature, "HEAD", tree)
    Blocking->>API: run_git_for_status(root, ["read-tree", "--reset", "HEAD"])
    note right of API: hooks désactivés (core.hooksPath=NUL)
    Blocking-->>Agent: Ok(())

    Agent->>API: diff_since_latest_init(root)
    API->>Blocking: spawn_blocking(...)
    Blocking->>Gix: gix::open(root)
    Blocking->>Gix: head_file_entries(repo)
    Blocking->>FS: current_file_entries(repo, root)
    note right of FS: hachage sans écriture d'objets loose
    Blocking->>Blocking: diff_entries(head, current)
    Blocking->>Blocking: render_unified_diff via similar::TextDiff
    Blocking-->>Agent: Ok(GitBaselineDiff)
```

---

## 8. Points d'attention

- **Double moteur git** : `info` et `branch`/`operations` utilisent le **binaire
  `git` système** (via `tokio::process::Command` ou `std::process::Command`),
  tandis que `baseline` utilise la bibliothèque **`gix`** en pur Rust. Les deux
  désactivent les hooks via `core.hooksPath=/dev/null` pour l'isolation.

- **`baseline` n'écrit pas d'objets loose lors du diff** : `current_file_entries`
  calcule les OIDs des fichiers courants avec `gix::objs::compute_hash` sans
  appeler `repo.write_blob`. C'est intentionnel pour éviter toute pollution de
  l'objet store du snapshot interne lors d'un simple statut. Le test
  `status_scan_does_not_write_added_file_blobs` vérifie cet invariant.

- **`apply` : 22 patterns regex case-insensitive** compilés une seule fois via
  `once_cell::sync::Lazy`. Portés depuis TypeScript (VS Code). La variable
  d'environnement `AILIANCE_CODER_APPLY_GIT_CFG` permet d'injecter des options
  `git -c key=value` supplémentaires à l'exécution.

- **`canonicalize_git_remote_url` normalise GitHub en lowercase** mais préserve
  la casse pour tous les autres hôtes (GHE, GitLab self-hosted, etc.). Cette
  asymétrie est intentionnelle pour les analyses de correspondance de dépôts.

- **Timeout universel de 5 s** sur toutes les commandes git async de `info` :
  `GIT_OPTIONAL_LOCKS=0` est également injecté pour éviter les blocages sur les
  depôts volumineux ou verrouillés.

- **`merge_base_with_head`** préfère l'upstream distant si le remote est en avance
  sur le local (`right > 0` dans `rev-list --left-right --count`). Cela couvre
  le cas où la branche locale a été réécrite mais que l'upstream n'a pas encore
  été mis à jour.

- **`platform::create_symlink` sur Windows** nécessite le flag
  `SeCreateSymbolicLinkPrivilege` ou le mode développeur. L'échec est propagé
  comme `GitToolingError::Io`. Les plateformes autres qu'Unix/Windows
  déclenchent un `compile_error!` explicite.

- **Pas de doctests** (`doctest = false`). La couverture repose sur des tests
  d'intégration dans chaque module (`#[cfg(test)]`) qui créent de vrais dépôts
  git via `tempfile::tempdir()`.
