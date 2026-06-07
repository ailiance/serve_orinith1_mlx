# coder-file-watcher

> Observateur de système de fichiers multi-abonnés avec coalescence des
> notifications : routage par chemin, gestion des cibles manquantes via ancêtre
> de repli, et wrappers de debounce/throttle sur la boucle asynchrone Tokio.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-file-watcher` wrappe le crate `notify` pour offrir un modèle
multi-abonnés sur une seule instance de watcher OS :

- **Abonnés indépendants** : chaque consommateur obtient son propre
  `FileWatcherSubscriber` + `Receiver`, isolé des autres.
- **Déduplication de chemins** : les inscriptions redondantes (même chemin,
  même mode récursif) sont comptabilisées par ref-count ; un seul watch OS est
  maintenu par chemin.
- **Cibles manquantes** : si le chemin demandé n'existe pas encore, la crate
  enregistre automatiquement l'ancêtre existant le plus proche en mode
  non-récursif, puis migre le watch vers la cible réelle dès qu'elle apparaît.
- **Coalescence** : les événements bruts sont fusionnés dans un `BTreeSet` par
  abonné et délivrés sous forme de `FileWatcherEvent { paths }` (sans doublons,
  triés).
- **Throttle & debounce** : deux wrappers (`ThrottledWatchReceiver`,
  `DebouncedWatchReceiver`) permettent de limiter le débit ou de regrouper une
  rafale avant notification.

**Frontières** : la crate ne surveille pas elle-même les contenus des fichiers
(pas de diff, pas de parsing). Elle ne fait aucune I/O autre que les appels
`notify::Watcher`. Elle n'expose pas de persistance ni de configuration
externe.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `notify` — backend OS de surveillance (inotify / FSEvents / kqueue /
    ReadDirectoryChangesW selon la plateforme).
  - `tokio` (features `macros`, `rt`, `sync`, `time`) — runtime async,
    `Notify`, `Mutex` async, `sleep_until`, `Instant`.
  - `tracing` (feature `log`) — avertissements non-fatals (`warn!`).
- **Dépendances de développement** :
  - `pretty_assertions` — assertions de test lisibles.
  - `tempfile` — répertoires temporaires pour les tests d'intégration.
- **Crates dépendantes** (qui l'utilisent) : `coder-app-server`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Unique fichier de bibliothèque : définit tous les types, la logique de routage, la boucle d'événements et les wrappers. |
| `tests` (inline `#[path = "file_watcher_tests.rs"]`) | privé (`cfg(test)`) | Suite de tests couvrant throttle, debounce, ref-counting, chemins manquants, migration de watch et filtrage d'événements. |

> Il n'y a pas de sous-modules séparés : toute la logique réside dans `lib.rs`.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct FileWatcherEvent` | **pub** | racine | Notification coalescée délivrée aux abonnés : `paths: Vec<PathBuf>` triés, sans doublons. `#[derive(Debug, Clone, PartialEq, Eq)]`. |
| `struct WatchPath` | **pub** | racine | Chemin d'inscription avec flag `recursive: bool`. `#[derive(Clone, Debug, Eq, Hash, PartialEq)]`. |
| `type SubscriberId = u64` | privé | racine | Alias d'identificateur opaque pour les abonnés. |
| `struct WatchState` | privé | racine | État mutable global du watcher : compteur d'ID, ref-counts par chemin, état par abonné. `#[derive(Default)]`. |
| `struct SubscriberState` | privé | racine | État par abonné : map de ses `SubscriberWatchKey → SubscriberWatchState` + émetteur. |
| `struct SubscriberWatchKey` | privé | racine | Identité immuable d'une inscription : chemin demandé (`requested`) + chemin canonique (`matched`). `#[derive(Clone, Debug, Eq, Hash, PartialEq)]`. |
| `struct SubscriberWatchState` | privé | racine | État mutable d'une inscription : `actual`, `count`, `last_exists`, `fallback`. |
| `struct SubscriberWatchRegistration` | privé | racine | Données de registration avant fusion dans l'état : `key`, `actual`, `fallback`. `#[derive(Clone)]`. |
| `struct Receiver` | **pub** | racine | Récepteur d'événements pour un abonné. Enveloppe `Arc<ReceiverInner>`. |
| `struct WatchSender` | privé | racine | Moitié d'envoi du canal interne ; clone-able (incrémente `sender_count`). |
| `struct ReceiverInner` | privé | racine | Noyau partagé : `changed_paths: AsyncMutex<BTreeSet<PathBuf>>`, `notify: Notify`, `sender_count: AtomicUsize`. |
| `impl Receiver` | **pub** | racine | Méthode `recv`. |
| `impl WatchSender` | privé | racine | Méthode `add_changed_paths`. |
| `impl Clone for WatchSender` | privé | racine | Incrémente `sender_count`. |
| `impl Drop for WatchSender` | privé | racine | Décrémente `sender_count` ; réveille les waiters si dernier sender. |
| `struct PathWatchCounts` | privé | racine | Compteurs `non_recursive` / `recursive` pour un chemin OS. `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]`. |
| `impl PathWatchCounts` | privé | racine | `increment`, `decrement`, `effective_mode`, `is_empty`. |
| `struct FileWatcherInner` | privé | racine | Noyau synchrone : `watcher: RecommendedWatcher`, `watched_paths: HashMap<PathBuf, RecursiveMode>`. |
| `struct ThrottledWatchReceiver` | **pub** | racine | Wrapper imposant un délai minimum entre deux émissions consécutives. |
| `impl ThrottledWatchReceiver` | **pub** | racine | `new`, `recv`. |
| `struct DebouncedWatchReceiver` | **pub** | racine | Wrapper regroupant les événements arrivant dans une fenêtre temporelle fixe. |
| `impl DebouncedWatchReceiver` | **pub** | racine | `new`, `recv`. |
| `struct FileWatcherSubscriber` | **pub** | racine | Handle d'inscription pour un consommateur logique ; supprime l'abonné au drop. |
| `impl FileWatcherSubscriber` | **pub** | racine | `register_paths`, `register_path` (test only). |
| `impl Drop for FileWatcherSubscriber` | privé | racine | Appelle `remove_subscriber`. |
| `struct WatchRegistration` | **pub** | racine | Garde RAII d'un ensemble d'inscriptions actives ; dés-inscrit au drop. `#[derive(Default)]`. |
| `impl Drop for WatchRegistration` | privé | racine | Appelle `unregister_paths` si le `FileWatcher` est encore vivant. |
| `struct FileWatcher` | **pub** | racine | Watcher multi-abonnés principal. |
| `impl FileWatcher` | **pub** | racine | `new`, `noop`, `add_subscriber`, + méthodes privées de gestion. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `Receiver::recv(&mut self) -> Option<FileWatcherEvent>` | **pub** `async` | racine | Attend le prochain lot de chemins modifiés ; `None` quand le dernier sender est dropped. |
| `WatchSender::add_changed_paths(&self, paths: &[PathBuf])` | privé `async` | racine | Fusionne `paths` dans `changed_paths` et réveille le `Notify` si au moins un nouveau chemin a été ajouté. |
| `watch_channel() -> (WatchSender, Receiver)` | privé | racine | Crée la paire d'extrémités du canal interne. |
| `PathWatchCounts::increment(&mut self, recursive: bool, amount: usize)` | privé | racine | Incrémente le compteur récursif ou non-récursif. |
| `PathWatchCounts::decrement(&mut self, recursive: bool, amount: usize)` | privé | racine | Décrémente avec saturation à zéro. |
| `PathWatchCounts::effective_mode(self) -> Option<RecursiveMode>` | privé | racine | Retourne `Recursive` si `recursive > 0`, `NonRecursive` si `non_recursive > 0`, `None` si vide. |
| `PathWatchCounts::is_empty(self) -> bool` | privé | racine | Vrai si les deux compteurs sont à zéro. |
| `ThrottledWatchReceiver::new(rx: Receiver, interval: Duration) -> Self` | **pub** | racine | Crée le wrapper throttle. |
| `ThrottledWatchReceiver::recv(&mut self) -> Option<FileWatcherEvent>` | **pub** `async` | racine | Attend `next_allowed` si présent, puis délègue à `rx.recv()`. |
| `DebouncedWatchReceiver::new(rx: Receiver, interval: Duration) -> Self` | **pub** | racine | Crée le wrapper debounce. |
| `DebouncedWatchReceiver::recv(&mut self) -> Option<FileWatcherEvent>` | **pub** `async` | racine | Accumule les événements dans `changed_paths` jusqu'à expiration de `deadline`, puis émet le lot. |
| `FileWatcherSubscriber::register_paths(&self, watched_paths: Vec<WatchPath>) -> WatchRegistration` | **pub** | racine | Déduplique, calcule `actual`/`matched`/`fallback`, puis appelle `FileWatcher::register_paths`. |
| `FileWatcherSubscriber::register_path(&self, path: PathBuf, recursive: bool) -> WatchRegistration` | `pub(crate)` (test) | racine | Raccourci de test vers `register_paths`. |
| `FileWatcher::new() -> notify::Result<Self>` | **pub** | racine | Crée le watcher réel et lance la boucle d'événements sur le runtime Tokio courant. |
| `FileWatcher::noop() -> Self` | **pub** | racine | Crée un watcher inerte (sans OS watcher) pour les tests. |
| `FileWatcher::add_subscriber(self: &Arc<Self>) -> (FileWatcherSubscriber, Receiver)` | **pub** | racine | Alloue un nouvel ID abonné, insère l'entrée dans `state`, retourne handle + receiver. |
| `FileWatcher::register_paths(&self, subscriber_id: SubscriberId, watched_paths: &[SubscriberWatchRegistration])` | privé | racine | Met à jour `WatchState` et ref-counts ; appelle `reconfigure_watch` si le mode effectif change. |
| `FileWatcher::unregister_paths(&self, subscriber_id: SubscriberId, watched_paths: &[SubscriberWatchKey])` | privé | racine | Décrémente les ref-counts et reconfigure si nécessaire. |
| `FileWatcher::remove_subscriber(&self, subscriber_id: SubscriberId)` | privé | racine | Retire toutes les inscriptions de l'abonné et décrémente les ref-counts globaux. |
| `FileWatcher::reconfigure_watch<'a>(&'a self, path: &Path, next_mode: Option<RecursiveMode>, inner_guard: &mut Option<MutexGuard<'a, FileWatcherInner>>)` | privé | racine | Proxy vers `reconfigure_watch_inner` en passant `self.inner`. |
| `FileWatcher::reconfigure_watch_inner<'a>(inner: Option<&'a Arc<Mutex<FileWatcherInner>>>, path: &Path, next_mode: Option<RecursiveMode>, inner_guard: &mut Option<MutexGuard<'a, FileWatcherInner>>)` | privé `static` | racine | Applique la reconfiguration OS (unwatch + watch) en différant le verrouillage de `inner` si déjà pris. |
| `FileWatcher::apply_actual_watch_move<'a>(path_ref_counts: &mut HashMap<PathBuf, PathWatchCounts>, old_actual: WatchPath, new_actual: WatchPath, count: usize, inner: Option<&'a Arc<Mutex<FileWatcherInner>>>, inner_guard: &mut Option<MutexGuard<'a, FileWatcherInner>>)` | privé `static` | racine | Migre les ref-counts d'un watch effectif vers un nouveau chemin effectif (après apparition d'un composant manquant). |
| `FileWatcher::spawn_event_loop(&self, raw_rx: mpsc::UnboundedReceiver<notify::Result<Event>>)` | privé | racine | Lance la tâche Tokio qui consomme le canal `notify` et dispatche aux abonnés. |
| `FileWatcher::notify_subscribers(state: &RwLock<WatchState>, inner: Option<&Arc<Mutex<FileWatcherInner>>>, event_paths: &[PathBuf])` | privé `async static` | racine | Pour chaque abonné, calcule les chemins à notifier, détecte les migrations de watch actuel, puis envoie les changements via les `WatchSender`. |
| `FileWatcher::send_paths_for_test(&self, paths: Vec<PathBuf>)` | `pub(crate)` (test) `async` | racine | Injection synthétique d'événements dans les tests. |
| `FileWatcher::spawn_event_loop_for_test(&self, raw_rx: mpsc::UnboundedReceiver<notify::Result<Event>>)` | `pub(crate)` (test) | racine | Expose `spawn_event_loop` pour les tests. |
| `FileWatcher::watch_counts_for_test(&self, path: &Path) -> Option<(usize, usize)>` | `pub(crate)` (test) | racine | Retourne `(non_recursive, recursive)` pour un chemin, ou `None`. |
| `is_mutating_event(event: &Event) -> bool` | privé | racine | Filtre : vrai pour `Create`, `Modify`, `Remove` ; faux pour `Access` et autres. |
| `dedupe_watched_paths(watched_paths: Vec<WatchPath>) -> Vec<WatchPath>` | privé | racine | Trie et déduplique les `WatchPath` avant enregistrement. |
| `actual_watch_path(requested: &WatchPath) -> (WatchPath, WatchPath, bool)` | privé | racine | Retourne `(actual, matched, fallback)` : si la cible existe, `actual = requested` ; sinon remonte à l'ancêtre existant le plus proche. |
| `changed_path_for_event(subscriber_watch: &SubscriberWatchKey, subscriber_watch_state: &mut SubscriberWatchState, event_path: &Path) -> Option<PathBuf>` | privé | racine | Essaie le namespace canonique puis le namespace demandé pour résoudre l'événement. |
| `changed_path_for_matched_path(subscriber_watch: &SubscriberWatchKey, subscriber_watch_state: &mut SubscriberWatchState, matched: &WatchPath, event_path: &Path) -> Option<PathBuf>` | privé | racine | Applique les règles de correspondance dans un namespace donné et remet le chemin dans le namespace demandé. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `TEST_THROTTLE_INTERVAL` | privé `const Duration` (tests) | `tests` | `Duration::from_millis(50)` — intervalle partagé par tous les tests de throttle/debounce. |

> Il n'y a pas de constantes ni de statiques dans le code de production.

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` explicite : tous les types publics sont définis directement à
la racine de `lib.rs`.

| Symbole public | Chemin |
|---------------|--------|
| `FileWatcherEvent` | `coder_file_watcher::FileWatcherEvent` |
| `WatchPath` | `coder_file_watcher::WatchPath` |
| `Receiver` | `coder_file_watcher::Receiver` |
| `ThrottledWatchReceiver` | `coder_file_watcher::ThrottledWatchReceiver` |
| `DebouncedWatchReceiver` | `coder_file_watcher::DebouncedWatchReceiver` |
| `FileWatcherSubscriber` | `coder_file_watcher::FileWatcherSubscriber` |
| `WatchRegistration` | `coder_file_watcher::WatchRegistration` |
| `FileWatcher` | `coder_file_watcher::FileWatcher` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph pub["API publique (lib.rs)"]
        FW["FileWatcher\nnew() / noop()\nadd_subscriber()"]
        FWS["FileWatcherSubscriber\nregister_paths()"]
        WR["WatchRegistration\n(RAII drop)"]
        RCV["Receiver\nrecv() async"]
        THRV["ThrottledWatchReceiver\nrecv() async"]
        DBRV["DebouncedWatchReceiver\nrecv() async"]
        EVT["FileWatcherEvent\n{ paths: Vec<PathBuf> }"]
        WP["WatchPath\n{ path, recursive }"]
    end

    subgraph priv["Internals (privé)"]
        WS["WatchState\n(RwLock)\nnext_id / path_ref_counts / subscribers"]
        SS["SubscriberState\nwatched_paths / tx"]
        SWK["SubscriberWatchKey\nrequested / matched"]
        SWST["SubscriberWatchState\nactual / count / last_exists / fallback"]
        FWI["FileWatcherInner\n(Mutex)\nwatcher / watched_paths"]
        RCI["ReceiverInner\n(Arc)\nchanged_paths / Notify / sender_count"]
        WSND["WatchSender\n(Clone/Drop)"]
        PWC["PathWatchCounts\nnon_recursive / recursive"]
    end

    subgraph ext["Dépendances externes"]
        NOTIFY["notify\nRecommendedWatcher"]
        TOKIO["tokio\nruntime / sync / time"]
        TRACING["tracing\nwarn!"]
    end

    FW -->|"Arc<Mutex>"| FWI
    FW -->|"Arc<RwLock>"| WS
    FW --> FWS
    FW --> RCV
    FWS --> WR
    RCV --> THRV
    RCV --> DBRV
    THRV --> EVT
    DBRV --> EVT
    RCV --> RCI
    WSND --> RCI
    WS --> SS
    SS --> SWK
    SS --> SWST
    SS --> WSND
    WS --> PWC
    FWI --> NOTIFY
    WSND -.->|"Notify"| TOKIO
    FW -.->|"spawn"| TOKIO
    FW -.->|"warn!"| TRACING
```

## 6. Diagramme de flux (cycle de vie d'un événement)

```mermaid
flowchart TD
    A["notify backend\n(inotify / FSEvents / …)"] -->|"Result<Event>"| B["mpsc::UnboundedChannel\n(raw_rx)"]
    B --> C["spawn_event_loop\n(tâche Tokio)"]
    C --> D{"is_mutating_event ?"}
    D -->|"non (Access, etc.)"| SKIP["ignoré"]
    D -->|"oui"| E["notify_subscribers\n(state write-lock)"]
    E --> F["Pour chaque abonné\npour chaque event_path"]
    F --> G["changed_path_for_event\n(namespace canonique → demandé)"]
    G --> H{"chemin correspondant ?"}
    H -->|"non"| F
    H -->|"oui"| I["collect changed_paths\npour cet abonné"]
    I --> J["actual_watch_path:\nmigration vers nouveau actual ?"]
    J -->|"oui"| K["apply_actual_watch_move\nreconfigure OS watch"]
    J -->|"non"| L["WatchSender::add_changed_paths\n(AsyncMutex + Notify)"]
    K --> L
    L --> M["Receiver::recv()\n(en attente sur Notify)"]
    M --> N["FileWatcherEvent\n{ paths: Vec<PathBuf> }"]
    N --> O["ThrottledWatchReceiver::recv()\nou DebouncedWatchReceiver::recv()"]
    O --> P["Consommateur (coder-app-server)"]
```

## 7. Diagramme de séquence (inscription + réception d'un événement)

```mermaid
sequenceDiagram
    participant App as "coder-app-server"
    participant FW as "FileWatcher"
    participant Sub as "FileWatcherSubscriber"
    participant Reg as "WatchRegistration"
    participant OS as "notify (OS)"
    participant Loop as "Tâche Tokio (event loop)"
    participant Rcv as "Receiver"

    App->>FW: Arc::new(FileWatcher::new())
    FW->>OS: recommended_watcher(callback → mpsc)
    FW->>Loop: handle.spawn(event_loop)
    App->>FW: add_subscriber()
    FW-->>App: (FileWatcherSubscriber, Receiver)

    App->>Sub: register_paths(vec![WatchPath{path, recursive}])
    Sub->>Sub: dedupe_watched_paths()
    Sub->>Sub: actual_watch_path() → (actual, matched, fallback)
    Sub->>FW: register_paths(subscriber_id, registrations)
    FW->>FW: increment PathWatchCounts
    FW->>OS: watcher.watch(actual_path, mode)
    Sub-->>App: WatchRegistration (RAII)

    OS->>Loop: Event { paths: ["/tmp/skills/SKILL.md"] }
    Loop->>Loop: is_mutating_event? → oui
    Loop->>FW: notify_subscribers(state, inner, paths)
    FW->>FW: changed_path_for_event → Some("/tmp/skills/SKILL.md")
    FW->>Rcv: WatchSender::add_changed_paths(["…"])
    Rcv->>Rcv: changed_paths.insert + Notify::notify_one()

    App->>Rcv: recv().await
    Rcv-->>App: Some(FileWatcherEvent { paths: ["…"] })

    App->>Reg: drop(registration)
    Reg->>FW: unregister_paths(subscriber_id, keys)
    FW->>FW: decrement PathWatchCounts
    FW->>OS: watcher.unwatch(path)
```

## 8. Points d'attention

- **Double verrouillage `state` / `inner`** : `WatchState` est protégé par un
  `RwLock` (verrou principal), et `FileWatcherInner` par un `Mutex` séparé. Les
  appels à `reconfigure_watch_inner` acquièrent le `Mutex` de l'inner à
  l'intérieur du verrou write sur `state`. L'inner guard est passé par
  `Option<MutexGuard>` et initialisé au premier besoin pour éviter plusieurs
  acquisitions dans la même transaction. Le test
  `unregister_holds_state_lock_until_unwatch_finishes` vérifie explicitement
  que le verrou state est maintenu pendant `unwatch`.

- **Canonicalisation et double namespace** : certains backends OS (macOS
  `/private/var/…`) rapportent des chemins canoniques différents du chemin
  enregistré. La clé `SubscriberWatchKey` stocke à la fois le chemin `requested`
  (visible abonné) et le chemin `matched` (canonique pour correspondance).
  `changed_path_for_event` essaie d'abord le namespace canonique puis le
  namespace demandé en repli.

- **Migration de watch pour cibles manquantes** : quand un chemin manquant est
  surveillé via un ancêtre (`fallback = true`), chaque événement ré-évalue
  `actual_watch_path`. Si la cible est désormais accessible, `apply_actual_watch_move`
  migre atomiquement les ref-counts de l'ancêtre vers la cible réelle et
  reconfigure l'OS watch. Cette migration se fait dans le verrou write de
  `notify_subscribers` — les chemins modifiés sont envoyés après relâche du
  verrou pour éviter un interblocage avec `add_changed_paths` (async).

- **`unwrap_or_else(PoisonError::into_inner)`** : tous les accès aux `Mutex`
  et `RwLock` récupèrent les guards empoisonnés plutôt que de paniquer. C'est
  un choix délibéré de résilience : une panique dans un thread ne doit pas
  bloquer l'ensemble du watcher.

- **`noop()` pour les tests** : `FileWatcher::noop()` crée un watcher sans
  backend OS (`inner = None`). `send_paths_for_test` et
  `spawn_event_loop_for_test` permettent d'injecter des événements synthétiques
  sans dépendre du système de fichiers réel, rendant les tests déterministes et
  rapides.

- **`ThrottledWatchReceiver` vs `DebouncedWatchReceiver`** : le throttle impose
  un délai minimum *après* chaque émission (rate-limiting) ; le debounce
  accumule tous les événements arrivant dans une fenêtre *depuis le premier*
  avant d'émettre (burst grouping). Les deux délèguent à `Receiver::recv()` et
  ne buffèrent pas eux-mêmes les chemins (le `BTreeSet` interne est dans
  `ReceiverInner`), sauf `DebouncedWatchReceiver` qui maintient son propre
  `changed_paths: BTreeSet<PathBuf>`.

- **Pas de doctests** (`doctest = false`) : la couverture vient exclusivement
  du fichier `file_watcher_tests.rs` (16 tests), couvrant ref-counting, RAII,
  chemins manquants, filtrage d'événements, throttle et debounce.
