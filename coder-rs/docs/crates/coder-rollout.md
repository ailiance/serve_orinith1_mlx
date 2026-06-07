# coder-rollout

> Persistance, découverte et gestion des fichiers JSONL de rollout : écriture
> asynchrone (recorder), listing paginé avec tri, recherche plein-texte,
> index de noms de threads et synchronisation avec la base SQLite (coder-state).

| | |
|---|---|
| **Couche** | 10 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-rollout` est la **couche de persistance des sessions** : chaque tour
agent est sérialisé en JSONL (`.jsonl`) dans `~/.ailiance_coder/sessions/YYYY/MM/DD/`
et peut ensuite être relu, repris ou archivé.

La crate expose :

- **L'écriture de rollout** : `RolloutRecorder` (canal MPSC + tâche Tokio
  d'écriture asynchrone), avec démarrage différé, reprise d'une session
  existante et récupération sur erreur I/O.
- **La compression** : worker fond-de-tâche qui comprime les fichiers inactifs
  (>7 j) en `.jsonl.zst` via `zstd`; dé-compression transparente à la lecture.
- **Le listing paginé** : `get_threads` / `get_threads_in_root` — traversée
  YYYY/MM/DD ou mode plat — tri par `created_at` (filename) ou `updated_at`
  (mtime), curseur RFC-3339 opaque, filtre par source / provider / cwd.
- **La recherche plein-texte** : `search_rollout_matches` — ripgrep sur les
  `.jsonl` bruts + scan natif sur `.jsonl.zst`.
- **L'index de noms** : `session_index.jsonl` append-only pour associer un
  `ThreadId` à un nom affiché, avec lecture depuis la fin pour la fraîcheur.
- **La synchronisation SQLite** : `state_db` — init avec backfill, upsert
  incrémental, réconciliation, read-repair et listing DB-first avec fallback FS.
- **La politique de filtrage** : `policy` — sélection des `RolloutItem` et
  `EventMsg` à persister.
- **La configuration** : `RolloutConfigView` (trait) + `RolloutConfig` (struct).
- **Les méta-données** : extraction depuis le rollout pour alimenter SQLite.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas la logique de session ni les outils agent.
- Elle n'expose pas d'API HTTP/SSH.
- Elle n'écrit pas dans la base SQLite directement ; elle délègue à `coder-state`.

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-file-search` — recherche de fichiers par UUID dans l'arborescence
    lors du fallback `find_thread_path_by_id_str`.
  - `coder-git-utils` — collecte d'info git (`collect_git_info`,
    `get_git_repo_root`) lors de l'écriture du `SessionMetaLine`.
  - `coder-login` — `default_client::originator()` pour le champ d'origine
    dans `SessionMeta`.
  - `coder-otel` — émission de métriques OTEL (compression, backfill, SQLite).
  - `coder-protocol` — types du protocole : `RolloutItem`, `RolloutLine`,
    `SessionMeta`, `SessionMetaLine`, `SessionSource`, `ThreadId`, etc.
  - `coder-state` — `StateRuntime` (SQLite), `ThreadMetadataBuilder`,
    `apply_rollout_item`, backfill, curseur `Anchor`, `DbTelemetry`.
  - `coder-utils-path` — `paths_match_after_normalization`,
    `normalize_for_path_comparison`.
- **Dépendances externes notables** :
  - `chrono` — `DateTime<Utc>` dans l'interface `state_db`.
  - `regex` — recherche insensible à la casse dans `search`.
  - `serde` / `serde_json` — sérialisation JSONL.
  - `time` — formatage/parsing de timestamps dans les noms de fichiers et les
    curseurs.
  - `tokio` — I/O async, canal MPSC, `spawn_blocking`, timers.
  - `uuid` — parsing UUID dans les noms de fichiers.
  - `zstd` — compression/décompression des rollouts archivés.
  - `tempfile` — fichiers temporaires atomiques lors de la compression.
- **Crates dépendantes** :
  - `coder-app-server`, `coder-cli`, `coder-core`, `coder-memories-write`,
    `coder-thread-store`, `coder-tui`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` | — | Façade `pub use` ; constantes `SESSIONS_SUBDIR`, `ARCHIVED_SESSIONS_SUBDIR` ; liste statique `INTERACTIVE_SESSION_SOURCES`. |
| `compression` | `pub(crate)` | Transparence `.jsonl` / `.jsonl.zst` : `RolloutLineReader`, `RolloutFile`, worker de compression, matérialisation pour append, chemins utilitaires, métriques. |
| `config` | `pub(crate)` | Trait `RolloutConfigView` + struct `RolloutConfig` (alias `Config`), impls pour `&T` et `Arc<T>`. |
| `list` | `pub(crate)` | Listing paginé et découverte de fichiers : `ThreadsPage`, `ThreadItem`, `Cursor`, `ThreadSortKey`, `SortDirection`, `ThreadListConfig`, `ThreadListLayout` ; fonctions de traversée et de filtrage. |
| `metadata` | `pub(crate)` | Extraction de métadonnées depuis un rollout : `builder_from_items`, `builder_from_session_meta`, `extract_metadata_from_rollout`, `backfill_sessions`. |
| `policy` | `pub(crate)` | Filtrage des items persistés : `is_persisted_rollout_item`, `persisted_rollout_items`, `should_persist_response_item`, `should_persist_response_item_for_memories`, `should_persist_event_msg`. |
| `recorder` | `pub(crate)` | `RolloutRecorder` (écriture asynchrone), `RolloutRecorderParams`, `append_rollout_item_to_path` ; état interne `RolloutWriterState`, `JsonlWriter`, `RolloutWriterTask`. |
| `search` | `pub(crate)` | Recherche plein-texte : `search_rollout_matches`, `search_rollout_paths`, `first_rollout_content_match_snippet` ; ripgrep + fallback scan. |
| `session_index` | `pub(crate)` | Index append-only `session_index.jsonl` : `SessionIndexEntry`, `append_thread_name`, `find_thread_name_by_id`, `find_thread_names_by_ids`, `find_thread_meta_by_name_str`. |
| `sqlite_metrics` | privé | Implémentation de `DbTelemetry` par délégation à `coder-otel`. |
| `state_db` | **pub** | Init SQLite (`init`, `try_init`, `get_state_db`), listing DB (`list_threads_db`, `list_thread_ids_db`), réconciliation, read-repair, backfill, `StateDbHandle`. |
| `tests` | `#[cfg(test)]` | Tests d'intégration couvrant plusieurs modules. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types publics (structs / enums / traits / alias)

**`config`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `trait RolloutConfigView` | pub | Interface de configuration : `coder_home`, `sqlite_home`, `cwd`, `model_provider_id`, `generate_memories`. |
| `struct RolloutConfig` | pub | Implémentation concrète de `RolloutConfigView` (tous champs `pub`). |
| `type Config` | pub | Alias de `RolloutConfig`. |

**`list`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ThreadsPage` | pub | Page de résultats : `items`, `next_cursor?`, `num_scanned_files`, `reached_scan_cap`. |
| `struct ThreadItem` | pub | Résumé d'un thread : `path`, `thread_id?`, `first_user_message?`, `preview?`, `cwd?`, `git_branch?`, `git_sha?`, `git_origin_url?`, `source?`, `parent_thread_id?`, `agent_nickname?`, `agent_role?`, `model_provider?`, `cli_version?`, `created_at?`, `updated_at?`. |
| `struct Cursor` | pub | Jeton de pagination opaque (RFC-3339 timestamp). Sérialisable. |
| `enum ThreadSortKey` | pub | `CreatedAt`, `UpdatedAt`. |
| `enum SortDirection` | pub | `Asc`, `Desc`. |
| `enum ThreadListLayout` | pub | `NestedByDate` (YYYY/MM/DD), `Flat`. |
| `struct ThreadListConfig<'a>` | pub | `allowed_sources`, `model_providers?`, `cwd_filters?`, `default_provider`, `layout`. |
| `type ConversationItem` | pub (déprécié) | Alias de `ThreadItem`. |
| `type ConversationsPage` | pub (déprécié) | Alias de `ThreadsPage`. |

**`recorder`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RolloutRecorder` | pub | Écrivain de session asynchrone : `tx: Sender<RolloutCmd>`, `writer_task: Arc<RolloutWriterTask>`, `rollout_path`. Clone-able. |
| `enum RolloutRecorderParams` | pub | `Create { conversation_id, forked_from_id?, parent_thread_id?, source, thread_source?, base_instructions, dynamic_tools, multi_agent_version? }` \| `Resume { path }`. |

**`compression`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RolloutLineReader` | pub | Lecteur ligne-à-ligne transparent plain/zstd ; méthode `next_line() -> io::Result<Option<String>>`. |
| `struct RolloutFile` | pub(crate) | Fichier rollout découvert (path physique + `plain_file_name`). |

**`session_index`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SessionIndexEntry` | pub (via `pub(crate)` module) | `id: ThreadId`, `thread_name: String`, `updated_at: String`. Sérialisable. |

**`state_db`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `type StateDbHandle` | pub | `Arc<coder_state::StateRuntime>`. |
| `type LogEntry` | pub | Réexport de `coder_state::LogEntry`. |

**`lib.rs` (réexports)**

| Symbole réexporté | Source |
|------------------|--------|
| `SessionMeta` | `coder_protocol::protocol` |
| `RolloutLineReader` | `compression` |
| `existing_rollout_path` | `compression` |
| `open_rollout_line_reader` | `compression` |
| `plain_rollout_path` | `compression` |
| `spawn_rollout_compression_worker` | `compression` |
| `Config` / `RolloutConfig` / `RolloutConfigView` | `config` |
| `Cursor` / `SortDirection` / `ThreadItem` / `ThreadListConfig` / `ThreadListLayout` / `ThreadSortKey` / `ThreadsPage` | `list` |
| `find_archived_thread_path_by_id_str` | `list` |
| `find_conversation_path_by_id_str` (déprécié) | `list` |
| `find_thread_path_by_id_str` | `list` |
| `get_threads` / `get_threads_in_root` | `list` |
| `parse_cursor` / `read_head_for_summary` / `read_session_meta_line` | `list` |
| `read_thread_item_from_rollout` / `rollout_date_parts` | `list` |
| `builder_from_items` | `metadata` |
| `is_persisted_rollout_item` / `persisted_rollout_items` / `should_persist_response_item_for_memories` | `policy` |
| `RolloutRecorder` / `RolloutRecorderParams` / `append_rollout_item_to_path` | `recorder` |
| `first_rollout_content_match_snippet` / `search_rollout_matches` / `search_rollout_paths` | `search` |
| `append_thread_name` / `find_thread_meta_by_name_str` / `find_thread_name_by_id` / `find_thread_names_by_ids` | `session_index` |
| `StateDbHandle` / `sqlite_telemetry_recorder` | `state_db` |

### 4.2 Constantes et statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `SESSIONS_SUBDIR` | pub `const &str` | `lib` | `"sessions"` |
| `ARCHIVED_SESSIONS_SUBDIR` | pub `const &str` | `lib` | `"archived_sessions"` |
| `INTERACTIVE_SESSION_SOURCES` | pub `static LazyLock<Vec<SessionSource>>` | `lib` | `[Cli, VSCode, Custom("atlas"), Custom("chatgpt")]` |
| `MAX_SCAN_FILES` | privé `const usize` | `list` | `10_000` — plafond de fichiers par requête |
| `HEAD_RECORD_LIMIT` | privé `const usize` | `list` | `10` — lignes lues pour le résumé de tête |
| `USER_EVENT_SCAN_LIMIT` | privé `const usize` | `list` | `200` — lignes supplémentaires si preview manquant |
| `BACKFILL_BATCH_SIZE` | privé `const usize` | `metadata` | `200` — rollouts par batch de backfill |
| `BACKFILL_LEASE_SECONDS` | privé `const i64` | `metadata` | `900` (prod) / `1` (test) |
| `COMPRESSED_SUFFIX` | privé `const &str` | `compression` | `".zst"` |
| `MIN_ROLLOUT_AGE` | privé `const Duration` | `compression::worker` | `7 * 24 h` — âge minimal avant compression |
| `RUN_MARKER_STALE_AFTER` | privé `const Duration` | `compression::worker` | `6 h` — verrou de compression considéré périmé |
| `WORKER_MAX_RUNTIME` | privé `const Duration` | `compression::worker` | `5 h` — durée maximale du worker |
| `COMPRESSION_LEVEL` | privé `const i32` | `compression::worker` | `3` — niveau zstd |
| `MAX_CONCURRENT_COMPRESSION_JOBS` | privé `const usize` | `compression::worker` | `2` |
| `SESSION_INDEX_FILE` | privé `const &str` | `session_index` | `"session_index.jsonl"` |
| `READ_CHUNK_SIZE` | privé `const usize` | `session_index` | `8192` — taille de chunk pour lecture depuis la fin |
| `MATCH_CONTEXT_BEFORE_CHARS` | privé `const usize` | `search` | `48` |
| `MATCH_CONTEXT_AFTER_CHARS` | privé `const usize` | `search` | `96` |
| `STARTUP_BACKFILL_WAIT_TIMEOUT` | privé `const Duration` | `state_db` | `30 s` (prod) / `2 s` (test) |

### 4.3 Fonctions publiques

**`list`**

| Signature | Rôle |
|-----------|------|
| `get_threads(coder_home, page_size, cursor?, sort_key, allowed_sources, model_providers?, cwd_filters?, default_provider) -> io::Result<ThreadsPage>` | Listing paginé NestedByDate depuis `sessions/`. |
| `get_threads_in_root(root, page_size, cursor?, sort_key, config) -> io::Result<ThreadsPage>` | Listing paginé depuis une racine arbitraire. |
| `find_thread_path_by_id_str(coder_home, id_str, state_db_ctx?) -> io::Result<Option<PathBuf>>` | Résolution UUID → chemin de rollout (DB en premier, fallback FS). |
| `find_archived_thread_path_by_id_str(coder_home, id_str, state_db_ctx?) -> io::Result<Option<PathBuf>>` | Identique pour les sessions archivées. |
| `parse_cursor(token) -> Option<Cursor>` | Parse un token RFC-3339 en curseur de pagination. |
| `read_head_for_summary(path) -> io::Result<Vec<Value>>` | Lit les `HEAD_RECORD_LIMIT` premiers enregistrements. |
| `read_session_meta_line(path) -> io::Result<SessionMetaLine>` | Lit la première ligne de métadonnées d'un rollout. |
| `read_thread_item_from_rollout(path) -> Option<ThreadItem>` | Extrait un `ThreadItem` depuis un rollout déjà résolu. |
| `rollout_date_parts(file_name) -> Option<(String, String, String)>` | Extrait `(YYYY, MM, DD)` depuis un nom de fichier rollout. |
| `parse_timestamp_uuid_from_filename(name) -> Option<(OffsetDateTime, Uuid)>` _(pub(crate), non exporté)_ | Parse timestamp + UUID depuis le nom de fichier rollout. |

**`compression`**

| Signature | Rôle |
|-----------|------|
| `spawn_rollout_compression_worker(coder_home)` | Lance le worker de compression en arrière-plan (fire-and-forget). |
| `open_rollout_line_reader(path) -> io::Result<RolloutLineReader>` | Ouvre un lecteur transparent plain/zstd avec retry sur NotFound. |
| `existing_rollout_path(path) -> Option<PathBuf>` | Chemin physique existant (plain prime sur zstd). |
| `plain_rollout_path(path) -> PathBuf` | Chemin `.jsonl` depuis un chemin plain ou compressé. |

**`metadata`**

| Signature | Rôle |
|-----------|------|
| `builder_from_items(items, rollout_path) -> Option<ThreadMetadataBuilder>` | Construit un builder de métadonnées depuis une liste de `RolloutItem`. |
| `extract_metadata_from_rollout(path, default_provider) -> anyhow::Result<ExtractionOutcome>` | Lit un rollout complet et en extrait les métadonnées. |

**`policy`**

| Signature | Rôle |
|-----------|------|
| `is_persisted_rollout_item(item) -> bool` | Vérifie si un `RolloutItem` doit être persisté. |
| `persisted_rollout_items(items) -> Vec<RolloutItem>` | Filtre une liste d'items à persister. |
| `should_persist_response_item(item) -> bool` | Filtre un `ResponseItem` pour la persistance rollout. |
| `should_persist_response_item_for_memories(item) -> bool` | Filtre un `ResponseItem` pour le système de mémoire (exclut `Reasoning`, messages `developer`, etc.). |
| `should_persist_event_msg(ev) -> bool` | Filtre un `EventMsg` pour la persistance rollout. |

**`recorder`**

| Signature | Rôle |
|-----------|------|
| `RolloutRecorder::new(config, params) -> io::Result<Self>` | Crée ou reprend un recorder ; lance la tâche d'écriture. |
| `RolloutRecorder::record_canonical_items(&self, items) -> io::Result<()>` | Enfile des items dans le canal MPSC. |
| `RolloutRecorder::persist(&self) -> io::Result<()>` | Matérialise le fichier et écrit les items en attente. |
| `RolloutRecorder::flush(&self) -> io::Result<()>` | Attend la confirmation de l'écriture avec retry sur erreur. |
| `RolloutRecorder::shutdown(&self) -> io::Result<()>` | Draine et arrête la tâche d'écriture. |
| `RolloutRecorder::load_rollout_items(path) -> io::Result<(Vec<RolloutItem>, Option<ThreadId>, usize)>` | Charge tous les items depuis un rollout (avec comptage d'erreurs de parse). |
| `RolloutRecorder::get_rollout_history(path) -> io::Result<InitialHistory>` | Retourne l'historique initial pour reprise de session. |
| `RolloutRecorder::rollout_path(&self) -> &Path` | Chemin du fichier rollout. |
| `RolloutRecorder::list_threads(...)` | Listing paginé avec DB-first + fallback FS + repair. |
| `RolloutRecorder::list_threads_from_state_db(...)` | Listing DB uniquement (sans scan FS). |
| `RolloutRecorder::list_archived_threads(...)` | Listing des sessions archivées avec DB-first. |
| `RolloutRecorder::find_latest_thread_path(...)` | Trouve le rollout le plus récent (DB-first avec fallback FS paginé). |
| `append_rollout_item_to_path(rollout_path, item) -> io::Result<()>` | Append atomique d'un item à un rollout existant (hors session active). |
| `RolloutRecorderParams::new(...)` | Constructeur pour `Create`. |
| `RolloutRecorderParams::with_multi_agent_version(...)` | Setter fluent pour `multi_agent_version`. |
| `RolloutRecorderParams::resume(path)` | Constructeur pour `Resume`. |

**`search`**

| Signature | Rôle |
|-----------|------|
| `search_rollout_matches(rg_command, coder_home, archived, search_term) -> io::Result<RolloutSearchMatches>` | Retourne `HashMap<PathBuf, Option<String>>` (path → snippet?). |
| `search_rollout_paths(rg_command, coder_home, archived, search_term) -> io::Result<HashSet<PathBuf>>` | Variante retournant uniquement les chemins. |
| `first_rollout_content_match_snippet(path, search_term) -> io::Result<Option<String>>` | Premier extrait correspondant dans un rollout (utile pour .zst). |

**`session_index`**

| Signature | Rôle |
|-----------|------|
| `append_thread_name(coder_home, thread_id, name) -> io::Result<()>` | Ajoute une entrée de nom dans `session_index.jsonl`. |
| `find_thread_name_by_id(coder_home, thread_id) -> io::Result<Option<String>>` | Récupère le nom le plus récent pour un thread (lecture depuis la fin). |
| `find_thread_names_by_ids(coder_home, thread_ids) -> io::Result<HashMap<ThreadId, String>>` | Batch — dernier nom connu pour chaque id. |
| `find_thread_meta_by_name_str(coder_home, name, state_db_ctx?) -> io::Result<Option<(PathBuf, SessionMetaLine)>>` | Résout un nom en chemin + métadonnées (dernier nom correspondant avec rollout lisible). |

**`state_db`**

| Signature | Rôle |
|-----------|------|
| `init(config) -> Option<StateDbHandle>` | Initialise le runtime SQLite + backfill ; retourne `None` si erreur. |
| `try_init(config) -> anyhow::Result<StateDbHandle>` | Variante propageant l'erreur. |
| `get_state_db(config) -> Option<StateDbHandle>` | Ouvre le DB si existant et backfill complet (sans déclencher de backfill). |
| `sqlite_telemetry_recorder(metrics, originator) -> DbTelemetryHandle` | Crée un enregistreur de télémétrie SQLite via OTEL. |
| `list_threads_db(context?, coder_home, page_size, cursor?, sort_key, sort_direction, allowed_sources, model_providers?, cwd_filters?, archived, search_term?) -> Option<coder_state::ThreadsPage>` | Listing SQLite avec validation des chemins. |
| `list_thread_ids_db(...) -> Option<Vec<ThreadId>>` | Listing d'IDs uniquement (pour parité). |
| `find_rollout_path_by_id(context?, thread_id, archived_only?, stage) -> Option<PathBuf>` | Résolution UUID → chemin via SQLite. |
| `reconcile_rollout(context?, rollout_path, default_provider, builder?, items, archived_only?, new_thread_memory_mode?) -> ()` | Resynchronise un rollout dans SQLite (full scan ou incrémental). |
| `read_repair_rollout_path(context?, thread_id?, archived_only?, rollout_path)` | Répare le chemin de rollout dans SQLite (fast path puis slow path). |
| `apply_rollout_items(context?, rollout_path, default_provider, builder?, items, stage, new_thread_memory_mode?, updated_at_override?)` | Applique des items incrémentaux dans SQLite. |
| `touch_thread_updated_at(context?, thread_id?, updated_at, stage) -> bool` | Met à jour `updated_at` d'un thread dans SQLite. |
| `mark_thread_memory_mode_polluted(context?, thread_id, stage)` | Marque le mode mémoire comme pollué dans SQLite. |
| `normalize_cwd_for_state_db(cwd) -> PathBuf` | Normalise un chemin pour la comparaison SQLite. |

### 4.4 Fonctions privées notables (par module)

**`compression`** — `materialize_rollout_for_append`, `materialize_rollout_for_append_blocking`, `parse_rollout_file_name` ; sous-modules `worker` (compression des fichiers froids), `reader` (ouverture conditionnelle), `path` (calculs de chemins), `file_name` (validation du nom), `metrics` (OTEL).

**`list`** — `walk_rollout_files` (visiteur sur YYYY/MM/DD), `build_thread_item` (lecture de tête + filtrage), `read_head_summary` (parse les `HEAD_RECORD_LIMIT` premières lignes), `traverse_directories_for_paths_{created,updated}`, `traverse_flat_paths_{created,updated}`, `find_thread_path_by_id_str_in_subdir`, `find_rollout_path_by_id_from_filenames` (fallback récursif).

**`recorder`** — `rollout_writer` (boucle de la tâche de fond), `RolloutWriterState` (buffer + gestion recovery), `JsonlWriter` (écriture JSONL atomique), `precompute_log_file_info` (construction du chemin YYYY/MM/DD), `write_session_meta` (premier item + git info), `strip_legacy_ghost_snapshot_rollout_line` (compatibilité ascendante).

**`metadata`** — `builder_from_session_meta`, `backfill_sessions_with_lease` (avec verrou distribué), `collect_rollout_paths`, `backfill_watermark_for_path`.

**`search`** — `ripgrep_rollout_paths` (appel `rg -l`), `scan_rollout_matches` (fallback natif), `scan_compressed_rollout_matches`, `content_match_snippet`, `excerpt_around_match`, `conversation_text_from_item`.

**`session_index`** — `scan_index_from_end_for_each` (lecture inverse par chunks de 8 Kio), `stream_thread_ids_from_end_by_name`.

---

## 5. Diagramme d'architecture (modules et relations)

```mermaid
graph TD
    subgraph crate["crate coder_rollout"]
        LIB["lib.rs\nfaçade pub use\nSESSIONS_SUBDIR\nARCHIVED_SESSIONS_SUBDIR\nINTERACTIVE_SESSION_SOURCES"]

        subgraph write["Écriture"]
            REC["recorder.rs\nRolloutRecorder\nRolloutRecorderParams\nRolloutWriterState\nJsonlWriter\nappend_rollout_item_to_path"]
        end

        subgraph compress["Compression"]
            COMP["compression.rs\nRolloutLineReader\nRolloutFile\nworker (zstd)\npath / file_name / reader / metrics"]
        end

        subgraph listing["Listing"]
            LIST["list.rs\nThreadsPage · ThreadItem\nCursor · ThreadSortKey\nSortDirection · ThreadListConfig\nwalk_rollout_files\nbuild_thread_item\nfind_thread_path_by_id_str"]
        end

        subgraph meta["Métadonnées"]
            META["metadata.rs\nbuilder_from_items\nextract_metadata_from_rollout\nbackfill_sessions"]
        end

        subgraph pol["Politique"]
            POL["policy.rs\nis_persisted_rollout_item\npersisted_rollout_items\nshould_persist_event_msg"]
        end

        subgraph srch["Recherche"]
            SRCH["search.rs\nsearch_rollout_matches\nfirst_rollout_content_match_snippet\nripgrep + scan natif"]
        end

        subgraph idx["Index de noms"]
            IDX["session_index.rs\nSessionIndexEntry\nappend_thread_name\nfind_thread_name_by_id\nscan_index_from_end"]
        end

        subgraph db["SQLite"]
            DB["state_db.rs\nStateDbHandle\ninit / try_init / get_state_db\nlist_threads_db\nreconcile_rollout\nread_repair_rollout_path\napply_rollout_items"]
            DBMET["sqlite_metrics.rs\nOtelDbTelemetry"]
        end

        CFG["config.rs\nRolloutConfigView\nRolloutConfig"]
    end

    LIB --> REC & COMP & LIST & META & POL & SRCH & IDX & DB & CFG

    REC -->|"ouvre/décompresse"| COMP
    REC -->|"list_threads"| LIST
    REC -->|"session_meta"| META
    LIST -->|"liste/filtre"| COMP
    LIST -->|"fallback ids"| DB
    META -->|"builder"| DB
    DB -->|"backfill"| META
    DB -->|"métriques"| DBMET
    SRCH -->|"lecture"| COMP
    IDX -->|"résolution path"| LIST

    crate -.->|"RolloutItem / SessionMeta / ThreadId"| PROTO["coder-protocol"]
    crate -.->|"StateRuntime / ThreadMetadataBuilder"| STATE["coder-state"]
    crate -.->|"MetricsClient"| OTEL["coder-otel"]
    crate -.->|"collect_git_info"| GIT["coder-git-utils"]
    crate -.->|"FileSearchOptions"| FS["coder-file-search"]
    crate -.->|"originator()"| LOGIN["coder-login"]
    crate -.->|"paths_match_after_normalization"| PATHS["coder-utils-path"]
```

---

## 6. Flux : cycle de vie d'un enregistrement de session

```mermaid
flowchart TD
    A["Appelant\n(coder-core / coder-tui)"] -->|"RolloutRecorderParams::Create"| B["RolloutRecorder::new"]
    B --> C["precompute_log_file_info\n~/.ailiance_coder/sessions/YYYY/MM/DD/\nrollout-YYYY-MM-DDThh-mm-ss-UUID.jsonl"]
    B --> D["Spawn rollout_writer task\n(canal MPSC 256 items)"]

    A -->|"record_canonical_items(items)"| E["RolloutCmd::AddItems → canal"]
    D -->|"reçoit AddItems"| F["RolloutWriterState::add_items\n+ flush_if_materialized"]
    F --> G{"writer déjà\nouvert ?"}
    G -->|"non (différé)"| H["tampon en mémoire\njusqu'à persist()"]
    G -->|"oui"| I["JsonlWriter::write_rollout_item\n+ flush"]

    A -->|"persist()"| J["RolloutCmd::Persist → canal"]
    J --> K["ensure_writer_open\n(crée YYYY/MM/DD/ + fichier)"]
    K --> L["write_session_meta\n(SessionMetaLine + git info)"]
    L --> M["write_pending_items_once\n(JSONL avec timestamp)"]
    M --> N["file.flush()"]

    A -->|"shutdown()"| O["RolloutCmd::Shutdown\n→ flush + arrêt de la tâche"]

    I -->|"erreur I/O"| P["enter_recovery_mode\n(writer = None, retry)"]
    P --> Q["write_pending_with_recovery\n(réouvre le fichier, retry)"]
```

---

## 7. Flux : listing paginé avec DB-first et fallback FS

```mermaid
sequenceDiagram
    participant Caller as "coder-core / coder-app-server"
    participant Rec as "RolloutRecorder::list_threads"
    participant DB as "state_db::list_threads_db"
    participant FS as "list::get_threads (FS scan)"
    participant Repair as "state_db::reconcile_rollout"

    Caller->>Rec: "list_threads(state_db_ctx, config, page_size, ...)"

    alt "StateDbOnly mode"
        Rec->>DB: "list_threads_db(...)"
        DB-->>Rec: "ThreadsPage ou None"
        Rec-->>Caller: "ThreadsPage"
    else "ScanAndRepair mode (défaut)"
        Rec->>FS: "list_threads_from_files_desc(page_size*2, ...)"
        FS-->>Rec: "fs_page (overfetch)"

        loop "pour chaque item fs_page"
            Rec->>Repair: "read_repair_rollout_path ou reconcile_rollout"
        end

        Rec->>DB: "list_threads_db(...) — après warm-up"

        alt "DB ok + pas de filtre metadata"
            DB-->>Rec: "db_page"
            Rec-->>Caller: "db_page"
        else "filtre metadata ou DB vide"
            note over Rec: "retourne fs_page tronqué\n+ overlay métadonnées DB"
            Rec-->>Caller: "ThreadsPage (FS)"
        else "DB indisponible"
            note over Rec: "record_fallback, retourne fs_page"
            Rec-->>Caller: "ThreadsPage (FS)"
        end
    end
```

---

## 8. Points d'attention

- **Deux représentations physiques coexistent** : `.jsonl` (append actif) et
  `.jsonl.zst` (archivé). `RolloutFile::from_path` masque cette dualité au
  reste du code. Lors d'un append sur un fichier compressé,
  `materialize_rollout_for_append` le décompresse d'abord (opération atomique
  via lien hard + rename).

- **Worker de compression concurrent** : au plus `MAX_CONCURRENT_COMPRESSION_JOBS=2`
  fichiers en parallèle. Un verrou fichier `rollout-compression.lock` sous
  `~/.ailiance_coder/.tmp/` empêche deux workers simultanés dans le même dossier.
  Le worker ne compresse que les archives (`archived_sessions/`) et jamais les
  sessions actives.

- **Persistance différée** : à la création d'un `RolloutRecorder`, aucun fichier
  n'est ouvert. Le premier appel `persist()` crée physiquement le répertoire
  et le fichier. Les items reçus avant sont mis en tampon en mémoire. Ce
  mécanisme évite de créer un fichier vide si la session est annulée avant
  d'être persistée.

- **Récupération sur erreur I/O** : en cas d'échec lors de `write_pending_once`,
  `enter_recovery_mode` ferme le handle (`writer = None`) mais conserve les
  items non écrits dans `pending_items`. Le prochain `flush/persist/shutdown`
  rouvre le fichier et réessaie (`write_pending_with_recovery`). Seul un
  double échec est retourné à l'appelant.

- **DB-first avec fallback FS** : `list_threads` utilise SQLite comme source
  principale mais bascule automatiquement sur le scan FS si la DB est
  indisponible, si le backfill n'est pas terminé, ou si les filtres de metadata
  demandent une validation depuis les fichiers. Les cas de bascule sont tracés
  via `coder_state::record_fallback`.

- **Scan paginé borné** : `MAX_SCAN_FILES=10_000` borne le pire cas par
  requête. Passé cette limite, `reached_scan_cap=true` et `next_cursor` est
  positionné pour la reprise.

- **Index de noms append-only** : `session_index.jsonl` ne se tronque jamais.
  La lecture est toujours faite depuis la fin (par chunks de 8 Kio) pour
  obtenir la valeur la plus récente. Un thread renommé a plusieurs entrées ;
  seule la dernière est retenue.

- **Recherche plein-texte hybride** : pour les `.jsonl` bruts, ripgrep est
  utilisé si disponible (recherche fixe insensible à la casse). En son absence
  ou pour les `.jsonl.zst`, un scan Rust natif lit chaque fichier ligne par
  ligne. Les snippets sont extraits depuis le texte de conversation reconstruit
  (`EventMsg::UserMessage`, `EventMsg::AgentMessage`, `ResponseItem::Message`).

- **Compatibilité ascendante** : `strip_legacy_ghost_snapshot_rollout_line`
  filtre silencieusement les items `ghost_snapshot` (anciens rollouts) lors du
  chargement. Les items inconnus de `serde_json` tombent sur la variante
  `ResponseItem::Other` sans erreur.

- **`INTERACTIVE_SESSION_SOURCES`** est une `LazyLock` initialisée une seule
  fois par processus ; les appelants qui filtrent les sources interactives ne
  doivent pas reconstruire cette liste.
