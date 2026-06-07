# coder-thread-store

> Couche de persistance des threads de conversation : trait `ThreadStore` storage-neutre, implémentation locale sur système de fichiers + SQLite, implémentation en mémoire pour les tests.

| | |
|---|---|
| **Couche** | 11 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | activés |

---

## 1. Rôle et responsabilité

`coder-thread-store` définit le **contrat de stockage des threads** et ses deux implémentations de référence :

- **`LocalThreadStore`** : persistance sur le système de fichiers via les fichiers JSONL de `coder-rollout`, indexée par une base SQLite gérée par `coder-state`. C'est l'implémentation utilisée en production.
- **`InMemoryThreadStore`** : implémentation en mémoire, partageable par identifiant de chaîne, utilisée pour les tests et les configurations de débogage.

La crate n'écrit pas directement en base ni sur le disque : elle délègue les écritures JSONL à `RolloutRecorder` (coder-rollout) et les lectures/écritures d'index à `StateDbHandle` (coder-state).

Ce que cette crate ne fait **pas** :
- Pas de connexion réseau ni de backend gRPC.
- Pas de gestion de session HTTP ni d'authentification.
- Pas de compactage ni de migration des fichiers JSONL.

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-git-utils` — collecte d'infos git pour `ThreadMetadataSync`
  - `coder-install-context` — accès au binaire `rg` pour `search_threads`
  - `coder-protocol` — `ThreadId`, `RolloutItem`, `SessionSource`, `AskForApproval`, `TokenUsage`, `GitInfo`, `PermissionProfile`, etc.
  - `coder-rollout` — `RolloutRecorder`, `RolloutConfig`, `RolloutRecorderParams`, `StateDbHandle`, `find_thread_path_by_id_str`, `search_rollout_matches`, etc.
  - `coder-state` — `StateRuntime`, `ThreadMetadata`, `ThreadMetadataBuilder`, `StateDbHandle`
  - `coder-utils-path` — dépendance transitive (non importé directement dans les sources)

- **Dépendances externes notables** :
  - `async-trait` — impl de trait asynchrone
  - `chrono` — horodatages `DateTime<Utc>`
  - `serde` / `serde_json` — sérialisation des curseurs, des métadonnées et de `ClearableField`
  - `thiserror` — dérivation de `ThreadStoreError`
  - `tokio` — runtime asynchrone, `Mutex`, `spawn`
  - `tracing` — logs `warn!`

- **Crates dépendantes** : `coder-app-server`, `coder-cli`, `coder-core`, `coder-tui`

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` | — | Réexporte l'ensemble de l'API publique |
| `error.rs` | `pub` | `ThreadStoreError` (5 variantes) + `ThreadStoreResult<T>` |
| `store.rs` | `pub` | Trait `ThreadStore` — 14 méthodes async |
| `types.rs` | `pub` | Tous les types param/résultat : `StoredThread`, `ThreadMetadataPatch`, `ClearableField<T>`, pagination, etc. |
| `live_thread.rs` | `pub` | `LiveThread` et `LiveThreadInitGuard` — handle de session active |
| `thread_metadata_sync.rs` | `pub(crate)` | `ThreadMetadataSync` — dérivation de métadonnées depuis les items appendés |
| `in_memory.rs` | `pub` | `InMemoryThreadStore` + `InMemoryThreadStoreCalls` |
| `local/mod.rs` | `pub` | `LocalThreadStore` + `LocalThreadStoreConfig` + impl `ThreadStore` |
| `local/create_thread.rs` | `pub(super)` | Création d'un `RolloutRecorder` pour un nouveau thread |
| `local/live_writer.rs` | `pub(super)` | Orchestration du cycle de vie du writer live (create/resume/append/flush/shutdown/discard) |
| `local/read_thread.rs` | `pub(super)` | Lecture d'un thread depuis SQLite ou JSONL |
| `local/list_threads.rs` | `pub(super)` | Listing paginé depuis SQLite/JSONL (actifs + archivés) |
| `local/search_threads.rs` | `pub(super)` | Recherche plein-texte via `rg` + listing |
| `local/update_thread_metadata.rs` | `pub(super)` | Application des patches de métadonnées (SQLite + compat JSONL) |
| `local/archive_thread.rs` | `pub(super)` | Déplacement d'un rollout dans le sous-dossier archivé |
| `local/unarchive_thread.rs` | `pub(super)` | Opération inverse de l'archivage |
| `local/helpers.rs` | `pub(super)` | Fonctions utilitaires partagées entre sous-modules locaux |
| `local/test_support.rs` | `pub(super)` (cfg test) | Helpers de test : `test_config`, `write_session_file`, etc. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `ThreadStore` | `pub` | `store` | Trait async (14 méthodes) définissant le contrat de persistance |
| `ThreadStoreError` | `pub` | `error` | Erreurs du store (5 variantes) |
| `ThreadStoreResult<T>` | `pub` | `error` | Alias `Result<T, ThreadStoreError>` |
| `StoredThread` | `pub` | `types` | Enregistrement complet d'un thread (25+ champs) |
| `StoredThreadHistory` | `pub` | `types` | Historique d'un thread : `thread_id` + `Vec<RolloutItem>` |
| `ThreadMetadataPatch` | `pub` | `types` | Patch de mise à jour de métadonnées (20+ champs optionnels) avec `merge()` / `is_empty()` |
| `GitInfoPatch` | `pub` | `types` | Patch git (sha / branch / origin_url) avec `merge()` |
| `ClearableField<T>` | `pub` | `types` | `Option<Option<T>>` — trois états : absent (no-op), `Some(Some(v))` (set), `Some(None)` (clear) |
| `ThreadPersistenceMetadata` | `pub` | `types` | Métadonnées de cycle de vie pour create/resume (cwd, model_provider, memory_mode) |
| `CreateThreadParams` | `pub` | `types` | Paramètres de création de thread |
| `ResumeThreadParams` | `pub` | `types` | Paramètres de reprise de thread |
| `AppendThreadItemsParams` | `pub` | `types` | thread_id + `Vec<RolloutItem>` |
| `LoadThreadHistoryParams` | `pub` | `types` | thread_id + include_archived |
| `ReadThreadParams` | `pub` | `types` | thread_id + include_archived + include_history |
| `ReadThreadByRolloutPathParams` | `pub` | `types` | rollout_path + include_archived + include_history |
| `UpdateThreadMetadataParams` | `pub` | `types` | thread_id + patch + include_archived |
| `ListThreadsParams` | `pub` | `types` | Pagination : page_size, cursor, sort_key, sort_direction, filters, archived, search_term, use_state_db_only |
| `SearchThreadsParams` | `pub` | `types` | Comme `ListThreadsParams` + search_term obligatoire |
| `ArchiveThreadParams` | `pub` | `types` | thread_id seul |
| `ThreadPage` | `pub` | `types` | `items: Vec<StoredThread>` + `next_cursor: Option<String>` |
| `ThreadSearchPage` | `pub` | `types` | `items: Vec<StoredThreadSearchResult>` + `next_cursor` |
| `StoredThreadSearchResult` | `pub` | `types` | `thread: StoredThread` + `snippet: String` |
| `TurnPage` | `pub` | `types` | Pagination de tours |
| `ItemPage` | `pub` | `types` | Pagination d'items |
| `StoredTurn` | `pub` | `types` | Enregistrement d'un tour |
| `StoredTurnItemsView` | `pub` | `types` | Vue des items d'un tour (Summary / Full) |
| `ListTurnsParams` | `pub` | `types` | Paramètres de listing des tours |
| `ListItemsParams` | `pub` | `types` | Paramètres de listing des items |
| `SortDirection` | `pub` | `types` | `Asc` / `Desc` |
| `ThreadSortKey` | `pub` | `types` | `CreatedAt` / `UpdatedAt` |
| `LiveThread` | `pub` | `live_thread` | Handle de session active : wraps `Arc<dyn ThreadStore>` + `ThreadMetadataSync` |
| `LiveThreadInitGuard` | `pub` | `live_thread` | Guard RAII : discard asynchrone si l'init échoue avant `commit()` |
| `InMemoryThreadStore` | `pub` | `in_memory` | Impl `ThreadStore` entièrement en mémoire |
| `InMemoryThreadStoreCalls` | `pub` | `in_memory` | Compteurs d'appels pour assertions de test (14 champs) |
| `InMemoryThreadStoreState` | `priv` | `in_memory` | État interne partagé via `tokio::sync::Mutex` |
| `LocalThreadStore` | `pub` | `local` | Impl `ThreadStore` sur FS + SQLite |
| `LocalThreadStoreConfig` | `pub` | `local` | Configuration : coder_home, sqlite_home, default_model_provider_id |
| `ThreadMetadataSync` | `pub(crate)` | `thread_metadata_sync` | Dérivation incrémentale de métadonnées depuis les items appendés |
| `PendingThreadMetadataPatch` | `pub(crate)` | `thread_metadata_sync` | Patch en attente avec génération pour idempotence |
| `ThreadSearchItem` | `priv` | `local/search_threads` | Item intermédiaire : `ThreadItem` + snippet |
| `ResolvedRolloutPath` | `priv` | `local/update_thread_metadata` | Chemin résolu + flag archived |

**Variantes de `ThreadStoreError`** :

| Variante | Champs | Condition |
|----------|--------|-----------|
| `ThreadNotFound` | `thread_id: ThreadId` | Thread absent du store |
| `InvalidRequest` | `message: String` | Paramètre invalide (cwd manquant, curseur incorrect, chemin hors scope, etc.) |
| `Conflict` | `message: String` | Conflit de concurrence (réservé) |
| `Unsupported` | `operation: &'static str` | Méthode non implémentée par ce store |
| `Internal` | `message: String` | Erreur I/O, SQLite, ou échec interne non classifiable |

### 4.2 Fonctions et méthodes

**Trait `ThreadStore`** (`store.rs`)

| Signature | Rôle |
|-----------|------|
| `fn as_any(&self) -> &dyn Any` | Downcast vers l'implémentation concrète |
| `async fn create_thread(&self, params: CreateThreadParams) -> ThreadStoreResult<()>` | Crée un nouveau thread et ouvre le writer live |
| `async fn resume_thread(&self, params: ResumeThreadParams) -> ThreadStoreResult<()>` | Rouvre un thread existant pour continuer l'écriture |
| `async fn append_items(&self, params: AppendThreadItemsParams) -> ThreadStoreResult<()>` | Appende des items dans l'historique (JSONL brut, sans mise à jour SQLite) |
| `async fn persist_thread(&self, thread_id: ThreadId) -> ThreadStoreResult<()>` | Persiste le writer (flush + sync chemin JSONL dans SQLite) |
| `async fn flush_thread(&self, thread_id: ThreadId) -> ThreadStoreResult<()>` | Flush sans fermeture du writer |
| `async fn shutdown_thread(&self, thread_id: ThreadId) -> ThreadStoreResult<()>` | Ferme proprement le writer et supprime le handle live |
| `async fn discard_thread(&self, thread_id: ThreadId) -> ThreadStoreResult<()>` | Supprime le writer live sans matérialiser sur disque |
| `async fn load_history(&self, params: LoadThreadHistoryParams) -> ThreadStoreResult<StoredThreadHistory>` | Charge l'historique complet (items JSONL) |
| `async fn read_thread(&self, params: ReadThreadParams) -> ThreadStoreResult<StoredThread>` | Lit les métadonnées et optionnellement l'historique |
| `async fn read_thread_by_rollout_path(&self, params: ReadThreadByRolloutPathParams) -> ThreadStoreResult<StoredThread>` | Lit par chemin de fichier JSONL |
| `async fn list_threads(&self, params: ListThreadsParams) -> ThreadStoreResult<ThreadPage>` | Liste paginée de threads |
| `async fn search_threads(&self, params: SearchThreadsParams) -> ThreadStoreResult<ThreadSearchPage>` | Recherche plein-texte (défaut : `Unsupported`) |
| `async fn update_thread_metadata(&self, params: UpdateThreadMetadataParams) -> ThreadStoreResult<StoredThread>` | Applique un `ThreadMetadataPatch` |
| `async fn archive_thread(&self, params: ArchiveThreadParams) -> ThreadStoreResult<()>` | Archive un thread |
| `async fn unarchive_thread(&self, params: ArchiveThreadParams) -> ThreadStoreResult<StoredThread>` | Désarchive un thread |

**`LiveThread`** (`live_thread.rs`)

| Signature | Rôle |
|-----------|------|
| `async fn create(store: Arc<dyn ThreadStore>, params: CreateThreadParams) -> ThreadStoreResult<Self>` | Crée un handle live + initialise `ThreadMetadataSync` |
| `async fn resume(store: Arc<dyn ThreadStore>, params: ResumeThreadParams) -> ThreadStoreResult<Self>` | Reprend un thread existant, charge l'historique si absent |
| `async fn append_items(&self, items: &[RolloutItem]) -> ThreadStoreResult<()>` | Appende des items canoniques + observe les métadonnées |
| `async fn persist(&self) -> ThreadStoreResult<()>` | Persist + flush des métadonnées en attente |
| `async fn flush(&self) -> ThreadStoreResult<()>` | Flush + métadonnées pour l'historique existant |
| `async fn shutdown(&self) -> ThreadStoreResult<()>` | Flush + fermeture propre |
| `async fn discard(&self) -> ThreadStoreResult<()>` | Discard sans matérialisation |
| `async fn load_history(&self, include_archived: bool) -> ThreadStoreResult<StoredThreadHistory>` | Proxy vers le store |
| `async fn read_thread(&self, include_archived: bool, include_history: bool) -> ThreadStoreResult<StoredThread>` | Proxy vers le store |
| `async fn update_memory_mode(&self, mode: ThreadMemoryMode, include_archived: bool) -> ThreadStoreResult<()>` | Met à jour le mode mémoire (flush préalable) |
| `async fn update_metadata(&self, patch: ThreadMetadataPatch, include_archived: bool) -> ThreadStoreResult<StoredThread>` | Applique un patch de métadonnées (flush préalable) |
| `async fn local_rollout_path(&self) -> ThreadStoreResult<Option<PathBuf>>` | Chemin JSONL live (None pour stores non-locaux) |
| `fn flush_pending_metadata_update(&self) -> ThreadStoreResult<()>` | (privé) Flush le patch en attente |
| `fn flush_pending_metadata_update_for_existing_history(&self) -> ThreadStoreResult<()>` | (privé) Flush différé (résume sans append) |
| `fn apply_pending_metadata_update(&self, update) -> ThreadStoreResult<()>` | (privé) Applique effectivement le patch |

**`LiveThreadInitGuard`**

| Signature | Rôle |
|-----------|------|
| `fn new(live_thread: Option<LiveThread>) -> Self` | Construit le guard |
| `fn as_ref(&self) -> Option<&LiveThread>` | Accès en lecture |
| `fn commit(&mut self)` | Marque l'init réussie (supprime la référence, désactive le discard automatique) |
| `async fn discard(&mut self)` | Discard explicite (init échouée) |
| `fn drop(&mut self)` | Discard asynchrone via `tokio::spawn` si non commité |

**`InMemoryThreadStore`**

| Signature | Rôle |
|-----------|------|
| `fn for_id(id: impl Into<String>) -> Arc<Self>` | Récupère ou crée le store partagé pour un identifiant |
| `fn remove_id(id: &str) -> Option<Arc<Self>>` | Supprime un store partagé |
| `async fn calls(&self) -> InMemoryThreadStoreCalls` | Retourne les compteurs d'appels |
| Impl `ThreadStore` (toutes méthodes) | Comportement in-memory fidèle au contrat |

**`LocalThreadStore`**

| Signature | Rôle |
|-----------|------|
| `fn new(config: LocalThreadStoreConfig, state_db: Option<StateDbHandle>) -> Self` | Construit le store local |
| `async fn state_db(&self) -> Option<StateDbHandle>` | Retourne le handle SQLite |
| `async fn read_thread_by_rollout_path(rollout_path, include_archived, include_history) -> ThreadStoreResult<StoredThread>` | Lit directement par chemin |
| `async fn live_rollout_path(&self, thread_id: ThreadId) -> ThreadStoreResult<PathBuf>` | Chemin JSONL du writer live actif |
| `pub(super) async fn live_recorder(&self, thread_id) -> ThreadStoreResult<RolloutRecorder>` | Accès au recorder live |
| `pub(super) async fn ensure_live_recorder_absent(&self, thread_id) -> ThreadStoreResult<()>` | Vérifie l'absence de writer (anti-doublon) |
| `pub(super) async fn insert_live_recorder(&self, thread_id, recorder) -> ThreadStoreResult<()>` | Insère un recorder (erreur si déjà présent) |
| `LocalThreadStoreConfig::from_config(config: &impl RolloutConfigView) -> Self` | Construction depuis la config rollout |

**`ThreadMetadataSync`** (`thread_metadata_sync.rs`)

| Signature | Rôle |
|-----------|------|
| `pub(crate) async fn for_create(params: &CreateThreadParams) -> Self` | Init pour création : collecte git info, construit le patch initial |
| `pub(crate) fn for_resume(params: &ResumeThreadParams) -> Self` | Init pour reprise : observe l'historique passé |
| `pub(crate) fn take_pending_update(&self) -> Option<PendingThreadMetadataPatch>` | Lit le patch en attente sans le supprimer |
| `pub(crate) fn take_pending_update_for_existing_history(&self) -> Option<PendingThreadMetadataPatch>` | Lit le patch uniquement si l'historique existe déjà |
| `pub(crate) fn mark_pending_update_applied(&mut self, update: &PendingThreadMetadataPatch)` | Acquitte le patch appliqué (par génération) |
| `pub(crate) fn observe_appended_items(&mut self, items: &[RolloutItem]) -> Option<PendingThreadMetadataPatch>` | Dérive un patch depuis les items appendés (coalesce les touches) |
| `fn observe_items(&mut self, items) -> Option<ThreadMetadataPatch>` | (privé) Observe avec updated_at |
| `fn observe_resume_history(&mut self, items) -> Option<ThreadMetadataPatch>` | (privé) Observe sans updated_at |
| `fn observe_items_with_update(&mut self, items, update) -> Option<ThreadMetadataPatch>` | (privé) Cœur de l'observation par pattern-match sur `RolloutItem` |
| `fn merge_pending_update(&mut self, update)` | (privé) Merge dans le patch en attente |

**Modules locaux** (`local/`)

| Fonction | Module | Rôle |
|----------|--------|------|
| `create_thread(store, params) -> ThreadStoreResult<RolloutRecorder>` | `create_thread` | Initialise un `RolloutRecorder` via `RolloutConfig` |
| `live_writer::create_thread(store, params)` | `live_writer` | Orchestre create + insert recorder |
| `live_writer::resume_thread(store, params)` | `live_writer` | Résout le chemin + crée un `RolloutRecorder` en mode resume |
| `live_writer::append_items(store, params)` | `live_writer` | Appende + flush immédiat (JSONL avant SQLite) |
| `live_writer::persist_thread(store, thread_id)` | `live_writer` | Persist + sync chemin SQLite |
| `live_writer::flush_thread(store, thread_id)` | `live_writer` | Flush + sync chemin SQLite |
| `live_writer::shutdown_thread(store, thread_id)` | `live_writer` | Shutdown + sync + suppression recorder |
| `live_writer::discard_thread(store, thread_id)` | `live_writer` | Suppression recorder (retourne `ThreadNotFound` si absent) |
| `live_writer::rollout_path(store, thread_id)` | `live_writer` | Chemin JSONL du recorder live |
| `sync_materialized_rollout_path(store, thread_id)` | `live_writer` | (privé) Met à jour le chemin SQLite si le fichier existe |
| `read_thread::read_thread(store, params)` | `read_thread` | Lit depuis SQLite puis JSONL en fallback |
| `read_thread::read_thread_by_rollout_path(store, path, ...)` | `read_thread` | Lit directement depuis le fichier JSONL |
| `list_threads::list_threads(store, params)` | `list_threads` | Listing paginé + résolution des noms (SQLite puis legacy) |
| `list_threads::list_rollout_threads(...)` | `list_threads` | Dispatch vers les 4 variantes `RolloutRecorder::list_*` |
| `search_threads::search_threads(store, params)` | `search_threads` | rg + listing + déduplication + curseur |
| `update_thread_metadata::update_thread_metadata(store, params)` | `update_thread_metadata` | Patch SQLite + compat JSONL + thread name |
| `archive_thread::archive_thread(store, params)` | `archive_thread` | `fs::rename` vers `archived_sessions/` + SQLite |
| `unarchive_thread::unarchive_thread(store, params)` | `unarchive_thread` | `fs::rename` vers `sessions/` + SQLite |
| `helpers::scoped_rollout_path(root, path, name)` | `helpers` | Vérifie que le chemin est bien sous `root` (anti-traversal) |
| `helpers::rollout_path_is_archived(coder_home, path)` | `helpers` | Détecte si un chemin appartient au sous-dossier archivé |
| `helpers::matching_rollout_file_name(path, thread_id, display)` | `helpers` | Valide que le nom de fichier correspond au `ThreadId` |
| `helpers::touch_modified_time(path)` | `helpers` | Met à jour le mtime (horodatage de liste) |
| `helpers::stored_thread_from_rollout_item(item, archived, default_provider)` | `helpers` | Construit un `StoredThread` depuis un `ThreadItem` rollout |
| `helpers::permission_profile_from_metadata_value(value, cwd)` | `helpers` | Désérialise `PermissionProfile` (JSON ou legacy sandbox policy) |
| `helpers::permission_profile_to_metadata_value(profile)` | `helpers` | Sérialise `PermissionProfile` en JSON |
| `helpers::distinct_thread_metadata_title(metadata)` | `helpers` | Retourne le titre SQLite s'il diffère du `first_user_message` |
| `helpers::set_thread_name_from_title(thread, title)` | `helpers` | Affecte `thread.name` si le titre diffère du preview |
| `helpers::git_info_from_parts(sha, branch, origin_url)` | `helpers` | Construit `GitInfo` depuis des champs optionnels |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `IMAGE_ONLY_USER_MESSAGE_PLACEHOLDER` | `priv` | `thread_metadata_sync` | `"[Image]"` — preview pour messages image-only |
| `THREAD_UPDATED_AT_TOUCH_INTERVAL` | `priv` | `thread_metadata_sync` | 5 s (prod) / 50 ms (test) — fenêtre de coalescence des touches `updated_at` |
| `IN_MEMORY_THREAD_STORES` | `priv` (static) | `in_memory` | `OnceLock<Mutex<HashMap<String, Arc<InMemoryThreadStore>>>>` — registre global des stores in-memory |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `ThreadStore` | `store::ThreadStore` |
| `ThreadStoreError` | `error::ThreadStoreError` |
| `ThreadStoreResult` | `error::ThreadStoreResult` |
| `InMemoryThreadStore` | `in_memory::InMemoryThreadStore` |
| `InMemoryThreadStoreCalls` | `in_memory::InMemoryThreadStoreCalls` |
| `LiveThread` | `live_thread::LiveThread` |
| `LiveThreadInitGuard` | `live_thread::LiveThreadInitGuard` |
| `LocalThreadStore` | `local::LocalThreadStore` |
| `LocalThreadStoreConfig` | `local::LocalThreadStoreConfig` |
| Tous les types de `types` | `types::*` |

---

## 5. Diagramme d'architecture (modules et relations)

```mermaid
graph TD
    LIB["lib.rs\n(pub use)"]

    subgraph "Contrat"
        STORE["store.rs\nThreadStore (trait)"]
        TYPES["types.rs\nStoredThread, ThreadMetadataPatch,\nClearableField, Params, Pages"]
        ERROR["error.rs\nThreadStoreError"]
    end

    subgraph "Handle de session"
        LIVE["live_thread.rs\nLiveThread\nLiveThreadInitGuard"]
        SYNC["thread_metadata_sync.rs\nThreadMetadataSync"]
    end

    subgraph "Impl in-memory"
        INMEM["in_memory.rs\nInMemoryThreadStore\nInMemoryThreadStoreCalls"]
    end

    subgraph "Impl locale"
        LOCAL["local/mod.rs\nLocalThreadStore\nLocalThreadStoreConfig"]
        LIVEWR["local/live_writer.rs"]
        READTH["local/read_thread.rs"]
        LISTTH["local/list_threads.rs"]
        SEARCH["local/search_threads.rs"]
        UPDATE["local/update_thread_metadata.rs"]
        ARCH["local/archive_thread.rs"]
        HELP["local/helpers.rs"]
    end

    subgraph "Dépendances externes"
        ROLLOUT["coder-rollout\nRolloutRecorder"]
        STATE["coder-state\nStateDbHandle"]
        PROTO["coder-protocol\nThreadId, RolloutItem"]
        GIT["coder-git-utils"]
        IC["coder-install-context (rg)"]
    end

    LIB --> STORE
    LIB --> TYPES
    LIB --> ERROR
    LIB --> LIVE
    LIB --> INMEM
    LIB --> LOCAL

    LIVE --> SYNC
    LIVE --> STORE
    INMEM --> STORE
    LOCAL --> STORE
    LOCAL --> LIVEWR
    LOCAL --> READTH
    LOCAL --> LISTTH
    LOCAL --> SEARCH
    LOCAL --> UPDATE
    LOCAL --> ARCH
    LOCAL --> HELP

    LIVEWR --> ROLLOUT
    READTH --> ROLLOUT
    READTH --> STATE
    LISTTH --> ROLLOUT
    LISTTH --> STATE
    SEARCH --> ROLLOUT
    SEARCH --> IC
    UPDATE --> ROLLOUT
    UPDATE --> STATE
    ARCH --> ROLLOUT
    ARCH --> STATE
    SYNC --> GIT
    INMEM --> PROTO
    LOCAL --> PROTO
```

---

## 6. Diagramme de flux (session active complète)

```mermaid
flowchart LR
    A["Appelant\n(coder-cli / coder-app-server)"]

    subgraph "LiveThread"
        B["create ou resume"]
        C["append_items"]
        D["flush / persist / shutdown"]
    end

    subgraph "ThreadStore"
        E["create_thread\nou resume_thread"]
        F["append_items\n(JSONL brut)"]
        G["update_thread_metadata\n(patch SQLite)"]
        H["flush / shutdown"]
    end

    subgraph "Sync interne"
        S["ThreadMetadataSync\nobserve_appended_items"]
        P["PendingThreadMetadataPatch"]
    end

    subgraph "LocalThreadStore"
        R["RolloutRecorder\n(.jsonl)"]
        Q["StateDbHandle\n(SQLite)"]
    end

    A --> B
    B --> E
    E --> R
    A --> C
    C --> F
    F --> R
    C --> S
    S --> P
    P --> G
    G --> Q
    A --> D
    D --> H
    H --> R
    D --> G
```

---

## 7. Diagramme de séquence (création et premier append)

```mermaid
sequenceDiagram
    participant Caller as "Appelant"
    participant LT as "LiveThread"
    participant MSync as "ThreadMetadataSync"
    participant TS as "LocalThreadStore"
    participant RR as "RolloutRecorder"
    participant DB as "StateDbHandle"

    Caller->>LT: "LiveThread::create(store, params)"
    LT->>MSync: "for_create(params) — collecte git info"
    LT->>TS: "create_thread(params)"
    TS->>RR: "RolloutRecorder::new(config, params)"
    RR-->>TS: "recorder (writer live)"
    TS-->>LT: "Ok(())"
    LT-->>Caller: "Ok(LiveThread)"

    Caller->>LT: "append_items([UserMessage])"
    LT->>TS: "append_items(canonical_items)"
    TS->>RR: "record_canonical_items + flush"
    RR-->>TS: "Ok(())"
    LT->>MSync: "observe_appended_items(items)"
    MSync-->>LT: "Some(PendingPatch{preview, first_user_message, ...})"
    LT->>TS: "update_thread_metadata(patch)"
    TS->>DB: "upsert_thread(metadata)"
    DB-->>TS: "Ok(StoredThread)"
    LT->>MSync: "mark_pending_update_applied"
    LT-->>Caller: "Ok(())"

    Caller->>LT: "flush()"
    LT->>TS: "flush_thread(thread_id)"
    TS->>RR: "flush"
    LT->>TS: "update_thread_metadata (si patch en attente)"
    TS->>DB: "upsert si nécessaire"
    LT-->>Caller: "Ok(())"
```

---

## 8. Points d'attention

### Double surface de compatibilité

`LocalThreadStore` maintient **deux formats simultanés** :
- Les fichiers JSONL (via `coder-rollout`) sont la source de vérité historique, lisibles sans SQLite.
- SQLite (via `coder-state`) est l'index rapide utilisé pour les listings et les recherches.

Cette dualité implique des chemins de code spéciaux : `update_thread_metadata` met à jour SQLite puis réécrit certains champs dans le JSONL (nom du thread, mode mémoire, git info) via des fonctions de compat. Si SQLite est absent (`state_db: None`), le store se replie sur le scan JSONL.

### Séparation stricte JSONL / métadonnées

Le contrat de `ThreadStore::append_items` est intentionnellement **pure JSONL** : aucune mise à jour SQLite n'est effectuée. C'est `LiveThread` qui observe les items appendés via `ThreadMetadataSync` et appelle `update_thread_metadata` séparément. Les appelants qui bypassent `LiveThread` (appel direct à `append_items`) n'obtiennent pas de mise à jour SQLite — comportement confirmé par le test `raw_append_items_does_not_update_sqlite_metadata`.

### `ClearableField<T>` = `Option<Option<T>>`

Ce type encode trois états sémantiques distincts pour les patches :
- `None` → champ absent du patch (aucune modification)
- `Some(Some(v))` → remplace la valeur par `v`
- `Some(None)` → efface la valeur (set à NULL)

La sérialisation utilise le module `optional_option` dans `types.rs` pour produire le JSON correct.

### Coalescence des touches `updated_at`

`ThreadMetadataSync` évite les écritures SQLite redondantes en coalesçant les touches `updated_at` sur une fenêtre de 5 secondes (50 ms en test). Seuls les items porteurs de métadonnées réelles (preview, git, model, etc.) court-circuitent cette coalescence et déclenchent une écriture immédiate.

### Defer du patch de resume

Lors d'un `resume`, le patch dérivé de l'historique existant est **différé jusqu'au premier append**. Ce comportement garantit que la relecture d'un thread (sans rien écrire) ne génère pas d'écriture SQLite spurieuse.

### Guard `LiveThreadInitGuard`

Le guard utilise `tokio::runtime::Handle::try_current()` dans son `Drop` pour lancer le discard asynchrone. Si aucun runtime Tokio n'est disponible au moment du drop (ex. : drop en dehors d'un contexte async), le discard est logué comme avertissement mais non exécuté — risque de rollout fantôme sur le disque.

### Sécurité des chemins

`helpers::scoped_rollout_path` utilise `std::fs::canonicalize` pour valider que le chemin JSONL fourni par l'appelant est bien sous `coder_home`. Ce mécanisme protège contre la traversée de répertoire mais nécessite que le fichier existe déjà sur le disque au moment de la validation.

### Méthodes `Unsupported` par défaut

`search_threads`, `list_turns` et `list_items` ont une implémentation par défaut qui retourne `ThreadStoreError::Unsupported`. `LocalThreadStore` implémente `search_threads` ; `InMemoryThreadStore` ne l'implémente pas. Ce choix est documenté par le test `default_turn_pagination_methods_return_unsupported`.
