# coder-file-search

> Recherche floue de fichiers et de répertoires sous une ou plusieurs racines,
> propulsée par `nucleo` (algorithme Smith-Waterman) et le walker parallèle
> `ignore`, exposée à la fois comme bibliothèque (session streaming ou appel
> bloquant `run`) et comme binaire CLI (`coder-file-search`).

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib + bin |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-file-search` répond au besoin de retrouver rapidement des fichiers par
correspondance floue dans de grands arbres de fichiers :

- **Walker parallèle** : `ignore::WalkBuilder` traverse les racines en
  plusieurs threads, en respectant optionnellement les règles `.gitignore` (avec
  `require_git(true)` pour coller à la sémantique de git et éviter qu'un
  `.gitignore` parent ne masque tout un dépôt enfant).
- **Matching flou en streaming** : `nucleo` (moteur Smith-Waterman) reçoit les
  chemins via un `Injector` et produit des snapshots classés par score décroissant.
- **API session** : `create_session` lance deux threads background (walker +
  matcher) et notifie un `SessionReporter` à chaque changement de top-N et à
  la complétion. La requête peut être mise à jour à tout moment via
  `FileSearchSession::update_query`.
- **API one-shot** : `run` crée une session interne, attend la complétion et
  retourne `FileSearchResults`.
- **CLI** : le binaire `coder-file-search` expose les mêmes options via
  `clap`, avec sortie texte (optionnellement avec indices de correspondance en
  ANSI bold) ou JSON ligne-par-ligne.

**Frontières** : la crate ne lit pas le *contenu* des fichiers (pas de grep,
pas de diff). Elle ne surveille pas les changements du FS (pas de watcher, voir
`coder-file-watcher`). Elle ne maintient aucun état persistant entre sessions.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `nucleo` — moteur de matching flou avec `Injector`, `Nucleo<Arc<str>>`,
    `Matcher`, `Utf32String`, `pattern::Pattern`.
  - `ignore` — walker parallèle respectant `.gitignore` / `.ignore`, avec
    `WalkBuilder` et `OverrideBuilder`.
  - `crossbeam-channel` — canal MPSC multi-producteurs (`unbounded`, `after`,
    `never`, `select!`) pour coordonner les threads walker, matcher et
    l'appelant.
  - `tokio` (feature `full`) — runtime async pour `run_main` et le binaire CLI
    (appel `ls`/`cmd` en l'absence de pattern).
  - `clap` (feature `derive`) — parsing de la CLI.
  - `anyhow` — propagation d'erreurs dans les fonctions publiques.
  - `serde` + `serde_json` — sérialisation de `FileMatch` / `FileSearchSnapshot`
    en JSON pour la sortie CLI et les consommateurs library.
- **Dépendances de développement** :
  - `pretty_assertions` — assertions lisibles.
  - `tempfile` — arborescences temporaires pour les tests.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-app-server`, `coder-rollout`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Types publics, logique de session, worker threads, API `run` / `create_session` / `run_main`. |
| `cli` (`mod cli` → `src/cli.rs`) | privé dans lib ; `pub use cli::Cli` | Définition de la struct `Cli` avec `clap::Parser`. |
| `main.rs` (binaire) | — | Point d'entrée CLI : parse `Cli`, instancie `StdioReporter`, appelle `run_main`. |
| `tests` (inline `mod tests` dans lib.rs) | privé (`cfg(test)`) | 13 tests couvrant matching, sessions streaming, annulation, `.gitignore` et multi-root. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct FileMatch` | **pub** | `lib` | Résultat d'une correspondance : `score: u32`, `path: PathBuf` (relatif), `match_type: MatchType`, `root: PathBuf`, `indices: Option<Vec<u32>>`. `#[derive(Debug, Clone, Serialize, PartialEq, Eq)]`. |
| `enum MatchType` | **pub** | `lib` | Discriminant `File` / `Directory`. `#[serde(rename_all = "lowercase")]`. |
| `impl FileMatch` | **pub** | `lib` | Méthode `full_path`. |
| `struct FileSearchResults` | **pub** | `lib` | Résultat d'un `run` bloquant : `matches: Vec<FileMatch>`, `total_match_count: usize`. |
| `struct FileSearchSnapshot` | **pub** | `lib` | Instantané streaming : `query`, `matches`, `total_match_count`, `scanned_file_count`, `walk_complete`. `#[derive(Debug, Clone, Serialize, PartialEq, Eq, Default)]`. |
| `struct FileSearchOptions` | **pub** | `lib` | Options de recherche : `limit: NonZero<usize>`, `exclude: Vec<String>`, `threads: NonZero<usize>`, `compute_indices: bool`, `respect_gitignore: bool`. `#[derive(Debug, Clone)]`. |
| `impl Default for FileSearchOptions` | **pub** | `lib` | `limit=20`, `threads=2`, `compute_indices=false`, `respect_gitignore=true`. Utilise `#[expect(clippy::unwrap_used)]` pour les `NonZero::new(...).unwrap()` sur des littéraux infaillibles. |
| `trait SessionReporter` | **pub** | `lib` | Interface de callback : `on_update(&self, snapshot: &FileSearchSnapshot)`, `on_complete(&self)`. `Send + Sync + 'static`. |
| `struct FileSearchSession` | **pub** | `lib` | Handle de session : contient `Arc<SessionInner>`. |
| `impl FileSearchSession` | **pub** | `lib` | `update_query`, `Drop`. |
| `impl Drop for FileSearchSession` | privé | `lib` | Positionne `shutdown`, envoie `WorkSignal::Shutdown`. |
| `trait Reporter` | **pub** | `lib` | Interface CLI : `report_match`, `warn_matches_truncated`, `warn_no_search_pattern`. |
| `struct SessionInner` | privé | `lib` | État partagé entre walker et matcher : `search_directories`, `limit`, `threads`, `compute_indices`, `respect_gitignore`, `cancelled`, `shutdown`, `reporter`, `work_tx`. |
| `enum WorkSignal` | privé | `lib` | Messages inter-threads : `QueryUpdated(String)`, `NucleoNotify`, `WalkComplete`, `Shutdown`. |
| `struct RunReporter` | privé | `lib` | Implémentation de `SessionReporter` pour `run` bloquant ; utilise `RwLock<FileSearchSnapshot>` + `Condvar` pour la synchronisation. `#[derive(Default)]`. |
| `impl SessionReporter for RunReporter` | privé | `lib` | `on_update` : écrit le snapshot ; `on_complete` : notifie la `Condvar`. |
| `impl RunReporter` | privé | `lib` | `wait_for_complete` : attend la `Condvar` et retourne le snapshot final. |
| `struct Cli` | **pub** | `cli` | Arguments CLI : `json`, `limit`, `cwd`, `compute_indices`, `threads`, `exclude`, `pattern`. `#[derive(Parser)]`. |
| `struct StdioReporter` | privé | `main` | Implémente `Reporter` pour la sortie standard ; gère JSON, ANSI bold et texte brut. |
| `impl Reporter for StdioReporter` | privé | `main` | `report_match` (3 modes), `warn_matches_truncated`, `warn_no_search_pattern`. |
| `struct RecordingReporter` | privé (`tests`) | `lib` | Reporter de test : accumule les snapshots et les timestamps de complétion dans des `Mutex`/`Condvar`. |
| `impl SessionReporter for RecordingReporter` | privé (`tests`) | `lib` | `on_update` : push snapshot ; `on_complete` : push timestamp + notify. |
| `impl RecordingReporter` | privé (`tests`) | `lib` | `wait_for_complete`, `wait_for_updates_at_least`, `wait_until`, `updates`, `snapshot`, `clear`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `FileMatch::full_path(&self) -> PathBuf` | **pub** | `lib` | Retourne `root.join(&self.path)`. |
| `file_name_from_path(path: &str) -> String` | **pub** | `lib` | Dernière composante du chemin, avec repli sur le chemin complet. |
| `FileSearchSession::update_query(&self, pattern_text: &str)` | **pub** | `lib` | Envoie `WorkSignal::QueryUpdated` au matcher worker. |
| `create_session(search_directories: Vec<PathBuf>, options: FileSearchOptions, reporter: Arc<dyn SessionReporter>, cancel_flag: Option<Arc<AtomicBool>>) -> anyhow::Result<FileSearchSession>` | **pub** | `lib` | Instancie `Nucleo`, construit `SessionInner`, lance les threads walker et matcher, retourne la session. |
| `run_main<T: Reporter>(cli: Cli, reporter: T) -> anyhow::Result<()>` | **pub** `async` | `lib` | Point d'entrée async pour le binaire : résout le répertoire, gère l'absence de pattern (liste `ls`/`cmd`), appelle `run` et délègue à `reporter`. |
| `run(pattern_text: &str, roots: Vec<PathBuf>, options: FileSearchOptions, cancel_flag: Option<Arc<AtomicBool>>) -> anyhow::Result<FileSearchResults>` | **pub** | `lib` | API bloquante one-shot : crée une session avec `RunReporter`, met à jour la requête, attend `on_complete`, retourne les résultats. |
| `cmp_by_score_desc_then_path_asc<T, FScore, FPath>(score_of: FScore, path_of: FPath) -> impl FnMut(&T, &T) -> Ordering` | **pub** | `lib` | Factory de comparateur : score décroissant, puis chemin croissant en cas d'égalité. |
| `sort_matches(matches: &mut [(u32, String)])` | privé (`cfg(test)`) | `lib` | Trie un vecteur de tuples `(score, path)` via `cmp_by_score_desc_then_path_asc`. |
| `create_pattern(pattern: &str) -> Pattern` | privé (`cfg(test)`) | `lib` | Construit un `nucleo::pattern::Pattern` Fuzzy/CaseIgnore pour les tests. |
| `build_override_matcher(search_directory: &Path, exclude: &[String]) -> anyhow::Result<Option<ignore::overrides::Override>>` | privé | `lib` | Construit un `OverrideBuilder` avec des patterns `!{exclude}` ; retourne `None` si `exclude` est vide. |
| `get_file_path<'a>(path: &'a Path, search_directories: &[PathBuf]) -> Option<(usize, &'a str)>` | privé | `lib` | Trouve le préfixe le plus profond dans `search_directories` et retourne `(root_idx, relative_path_str)`. |
| `walker_worker(inner: Arc<SessionInner>, override_matcher: Option<ignore::overrides::Override>, injector: Injector<Arc<str>>)` | privé | `lib` | Thread walker : configure `WalkBuilder`, marche l'arborescence en parallèle, pousse les chemins dans `injector`, vérifie `cancelled`/`shutdown` tous les 1024 entrées, envoie `WalkComplete` à la fin. |
| `matcher_worker(inner: Arc<SessionInner>, work_rx: Receiver<WorkSignal>, nucleo: Nucleo<Arc<str>>) -> anyhow::Result<()>` | privé | `lib` | Thread matcher : boucle `crossbeam::select!` sur `work_rx` et `next_notify` ; appelle `nucleo.tick`, construit les `FileMatch` (avec indices si demandé), publie `FileSearchSnapshot` via `reporter.on_update`. |
| `RunReporter::wait_for_complete(&self) -> FileSearchSnapshot` | privé | `lib` | Attend la `Condvar` et retourne le snapshot final. |
| `RecordingReporter::wait_until<T, F>(&self, mutex, cv, timeout, predicate) -> bool` | privé (`tests`) | `lib` | Attente générique avec `Condvar::wait_timeout`. |
| `RecordingReporter::wait_for_complete(&self, timeout: Duration) -> bool` | privé (`tests`) | `lib` | Attend au moins une complétion. |
| `RecordingReporter::wait_for_updates_at_least(&self, min_len: usize, timeout: Duration) -> bool` | privé (`tests`) | `lib` | Attend au moins `min_len` snapshots. |
| `RecordingReporter::updates(&self) -> Vec<FileSearchSnapshot>` | privé (`tests`) | `lib` | Clone la liste des snapshots reçus. |
| `RecordingReporter::snapshot(&self) -> FileSearchSnapshot` | privé (`tests`) | `lib` | Retourne le dernier snapshot ou `Default`. |
| `RecordingReporter::clear(&self)` | privé (`tests`) | `lib` | Vide les listes `updates` et `complete_times`. |
| `create_temp_tree(file_count: usize) -> TempDir` | privé (`tests`) | `lib` | Crée `file_count` fichiers `file-NNNN.txt` dans un répertoire temporaire. |
| `main() -> anyhow::Result<()>` | — (bin) | `main` | Parse `Cli`, instancie `StdioReporter`, appelle `run_main`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `CHECK_INTERVAL` (local à la closure du walker) | privé `const usize` | `lib` | `1024` — nombre d'entrées entre deux vérifications de `cancelled`/`shutdown` dans le walker. |
| `TICK_TIMEOUT_MS` (local à `matcher_worker`) | privé `const u64` | `lib` | `10` — délai en millisecondes passé à `nucleo.tick()` et utilisé comme timeout de notification debounce. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `Cli` | `cli::Cli` (via `pub use cli::Cli` dans `lib.rs`) |

> Tous les autres symboles publics sont définis directement dans `lib.rs`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph bin["Binaire coder-file-search (main.rs)"]
        MAIN["main()"]
        STDIO["StdioReporter\nimpl Reporter"]
    end

    subgraph lib["Bibliothèque coder_file_search (lib.rs)"]
        subgraph pubapi["API publique"]
            RUN["run()\none-shot bloquant"]
            CS["create_session()\nstreaming"]
            RM["run_main()"]
            FMS["FileSearchSession\nupdate_query() / Drop"]
            REP["trait SessionReporter\non_update / on_complete"]
            REPRT["trait Reporter\nreport_match / warn_*"]
            FM["FileMatch / MatchType\nFileSearchSnapshot\nFileSearchResults\nFileSearchOptions"]
            CLI["struct Cli\n(clap::Parser)"]
        end

        subgraph internals["Internaux privés"]
            SI["SessionInner\n(Arc, partagé)"]
            WW["walker_worker\n(thread OS)"]
            MW["matcher_worker\n(thread OS)"]
            WS["enum WorkSignal\n(crossbeam channel)"]
            RR["RunReporter\n(Condvar)"]
            BOM["build_override_matcher"]
            GFP["get_file_path"]
        end
    end

    subgraph ext["Dépendances externes"]
        NUCLEO["nucleo\nNucleo / Injector / Matcher"]
        IGNORE["ignore\nWalkBuilder / OverrideBuilder"]
        CROSSBEAM["crossbeam-channel\nunbounded / after / never / select!"]
        TOKIO["tokio\nasync runtime"]
        CLAP["clap"]
        SERDE["serde / serde_json"]
    end

    MAIN --> STDIO
    MAIN --> RM
    RM --> RUN
    RUN --> CS
    CS --> SI
    SI --> WW
    SI --> MW
    WW --> IGNORE
    WW --> NUCLEO
    MW --> NUCLEO
    MW --> CROSSBEAM
    WW --> CROSSBEAM
    CS --> RR
    RR --> REP
    FMS --> SI
    CLI -.-> CLAP
    FM -.-> SERDE
    RM -.-> TOKIO
```

## 6. Diagramme de flux (cycle de vie d'une session de recherche)

```mermaid
flowchart TD
    A["create_session(roots, options, reporter, cancel)"] --> B["build_override_matcher(exclude)"]
    B --> C["Nucleo::new(config, notify_fn, threads, 1 colonne)"]
    C --> D["nucleo.injector()"]
    D --> E["thread::spawn → walker_worker"]
    D --> F["thread::spawn → matcher_worker"]
    E -->|"entrées FS"| INJECTEUR["Injector::push\n(full_path → Utf32String relatif)"]
    INJECTEUR --> NUCLEO_POOL["Pool interne Nucleo"]
    E -->|"fin de walk"| G["WorkSignal::WalkComplete → work_tx"]
    NUCLEO_POOL -->|"notify_fn"| H["WorkSignal::NucleoNotify → work_tx"]

    F --> SEL["crossbeam select!\nwork_rx / next_notify"]
    SEL -->|"QueryUpdated"| REPARSE["nucleo.pattern.reparse\n(append si suffixe)"]
    SEL -->|"NucleoNotify / WalkComplete"| SCHEDULE["planifier next_notify\n(after 10ms)"]
    SCHEDULE --> TICK["nucleo.tick(10ms)"]
    TICK -->|"status.changed"| BUILD["construire Vec<FileMatch>\n(score / path / indices)"]
    BUILD --> SNAP["FileSearchSnapshot\n→ reporter.on_update"]
    TICK -->|"!running && walk_complete"| DONE["reporter.on_complete()"]

    SEL -->|"Shutdown"| EXIT["break → reporter.on_complete()"]
    A --> SESSION["FileSearchSession { inner }"]
    SESSION -->|"update_query"| REPARSE
    SESSION -->|"drop"| EXIT
```

## 7. Diagramme de séquence (appel `run` bloquant)

```mermaid
sequenceDiagram
    participant Caller as "Appelant (ex. coder-app-server)"
    participant Run as "run()"
    participant CS as "create_session()"
    participant Walker as "walker_worker (thread)"
    participant Matcher as "matcher_worker (thread)"
    participant RR as "RunReporter"

    Caller->>Run: run("query", roots, options, cancel)
    Run->>CS: create_session(roots, options, Arc<RunReporter>, cancel)
    CS->>Walker: thread::spawn(walker_worker)
    CS->>Matcher: thread::spawn(matcher_worker)
    CS-->>Run: FileSearchSession
    Run->>Run: session.update_query("query")
    Run->>RR: wait_for_complete() [bloque sur Condvar]

    Walker->>Matcher: WorkSignal::NucleoNotify (via Nucleo notify_fn)
    Walker->>Matcher: WorkSignal::WalkComplete
    Matcher->>Matcher: nucleo.tick(10ms) → status.changed
    Matcher->>RR: on_update(snapshot)
    Matcher->>RR: on_complete()
    RR->>RR: Condvar::notify_all()

    RR-->>Run: FileSearchSnapshot (snapshot final)
    Run->>Run: drop(session) → Shutdown
    Run-->>Caller: Ok(FileSearchResults { matches, total_match_count })
```

## 8. Points d'attention

- **`require_git(true)` — régression #3493** : sans ce flag, le crate `ignore`
  lit les `.gitignore` de *tous* les répertoires ancêtres, permettant à un
  `~/.gitignore: *` d'effacer silencieusement tous les résultats d'un dépôt
  enfant. Avec `require_git(true)`, les règles gitignore ne s'appliquent que si
  un `.git` existe dans l'arborescence scannée. Le test
  `parent_gitignore_outside_repo_does_not_hide_repo_files` couvre cette
  régression.

- **`append` dans `nucleo.pattern.reparse`** : si la nouvelle requête est un
  suffixe de la précédente (extension de chaîne), `reparse` est appelé avec
  `append = true`. Cela permet à Nucleo de restreindre le jeu de résultats
  plutôt que de repartir de zéro — optimisation importante pour la saisie
  interactive lettre par lettre.

- **Canal `cancel_flag` partagé vs `shutdown`** : `cancel_flag` est optionnel
  et peut être partagé entre plusieurs sessions (cas de `coder-app-server`
  gérant N sessions simultanées avec un seul bouton d'annulation). `shutdown`
  est interne à la session et n'est déclenché qu'au `drop` de
  `FileSearchSession`. Le test
  `dropping_session_does_not_cancel_siblings_with_shared_cancel_flag` valide
  cette isolation.

- **`#[allow(clippy::unwrap_used)]` dans `RunReporter`** : les `unwrap` sur les
  `Mutex` et `Condvar` de `RunReporter` sont délibérément autorisés car un
  empoisonnement de lock dans ce contexte indique un bug irrécouvrable (panique
  dans un thread worker). Le module de test `#![allow(clippy::unwrap_used)]`
  applique la même exemption pour réduire le bruit.

- **`#[expect(clippy::unwrap_used)]` dans `FileSearchOptions::default`** :
  `NonZero::new(20).unwrap()` et `NonZero::new(2).unwrap()` portent
  `#[expect(...)]` (Rust 1.81+) plutôt que `#[allow(...)]` : le compilateur
  émet un avertissement si l'`unwrap` venait à ne plus être nécessaire.

- **Threads OS, pas de Tokio** : `walker_worker` et `matcher_worker` sont des
  threads standards (`std::thread::spawn`), pas des tâches Tokio. Le runtime
  Tokio n'est utilisé que par `run_main` (pour l'appel `ls`/`cmd` en mode
  sans pattern). Cela évite de bloquer l'executor async avec le walk CPU-bound.

- **`crossbeam-channel::after` pour le debounce interne** : le matcher utilise
  `after(Duration::from_millis(0))` pour une notification immédiate après
  `QueryUpdated`, et `after(Duration::from_millis(TICK_TIMEOUT_MS))` pour les
  notifications Nucleo — sans `sleep` explicite. `never()` est utilisé comme
  canal inerte quand aucune notification n'est planifiée.

- **`get_file_path` : sélection du préfixe le plus profond** : quand plusieurs
  racines de recherche sont imbriquées, la fonction retient la racine avec le
  plus grand nombre de composantes de chemin, garantissant le chemin relatif le
  plus court et le plus précis.

- **Pas de doctests** (`doctest = false`) : la couverture vient des 13 tests
  dans `mod tests` (lib.rs), couvrant scoring, tri, sessions streaming,
  annulation, `.gitignore` hiérarchique et correspondance de répertoires.
