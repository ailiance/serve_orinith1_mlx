# coder-state

> Couche de persistance locale de l'agent : état des threads, journaux, objectifs, mémoires et jobs d'agent, stockés dans quatre bases SQLite WAL dédiées.

| | |
|---|---|
| **Couche** | 6 |
| **Type** | lib + bin (`logs_client`) |
| **Édition / version** | workspace |
| **Doctests** | activés |

---

## 1. Rôle et responsabilité

`coder-state` fournit la persistance durable de toutes les données d'exécution de l'agent. Il ouvre et migre quatre bases SQLite indépendantes, expose un unique point d'entrée (`StateRuntime`) consommé via `Arc<StateRuntime>`, et implémente :

- le suivi des **threads** (métadonnées, arbre de spawn, git info, archivage) ;
- la **journalisation structurée** avec rétention automatique (10 Mio ou 1 000 lignes par partition) et un `tracing::Layer` asynchrone (`LogDbLayer`) ;
- les **objectifs par thread** (`GoalStore`) avec comptabilisation de tokens et budget ;
- le pipeline de **mémorisation en deux phases** (`MemoryStore`) : extraction par thread (Stage 1) puis consolidation globale (Phase 2, cooldown 6 h) ;
- la gestion de **jobs d'agent** (`AgentJob` / `AgentJobItem`) pour les traitements batch ;
- l'état du **backfill** (reprise incrémentale des rollouts JSONL) ;
- l'enrôlement **remote control** (endpoint WebSocket app-server).

Ce que la crate ne fait **pas** : lire ou écrire les fichiers JSONL de rollout (rôle de `coder-rollout`), décider du contenu des mémoires (rôle de `coder-memories-write`), ni exposer d'API réseau.

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-protocol` (runtime) — types `ThreadId`, `ThreadSource`, `SessionSource`, `RolloutItem`, `ReasoningEffort`, etc.
  - `coder-git-utils` (dev uniquement) — utilisé dans les tests d'intégration.
- **Dépendances externes notables** : `sqlx` (SQLite + WAL, pool async), `tokio` (rt-multi-thread, sync, fs, time), `serde` / `serde_json`, `chrono`, `tracing` / `tracing-subscriber`, `uuid`, `strum` (derive), `anyhow`, `clap` (bin `logs_client`).
- **Crates dépendantes** : `coder-agent-graph-store`, `coder-app-server`, `coder-app-server-transport`, `coder-cli`, `coder-core`, `coder-goal-extension`, `coder-memories-write`, `coder-rollout`, `coder-thread-store`, `coder-tui`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` | — | Façade : déclare les modules, réexporte l'API publique, constantes de noms de fichiers et de métriques |
| `runtime` | `pub(crate)` | Point d'entrée `StateRuntime` + sous-modules fonctionnels |
| `runtime::threads` | privé | CRUD threads, spawn-edges, arbre CTE, backfill de métadonnées |
| `runtime::logs` | privé | Insertion, requête, pruning et maintenance logs |
| `runtime::goals` | privé | `GoalStore` : objectifs, budget de tokens, états |
| `runtime::memories` | privé | `MemoryStore` : pipeline Stage 1 / Phase 2, lease, cooldown |
| `runtime::agent_jobs` | privé | `AgentJob` / `AgentJobItem` CRUD + progression |
| `runtime::backfill` | privé | Backfill state, claim/checkpoint/complete |
| `runtime::remote_control` | privé | Enrôlement remote control |
| `runtime::test_support` | `cfg(test)` | `unique_temp_dir()` pour les tests |
| `model` | `pub` | Types publics et lignes SQLite (`Row`) |
| `model::thread_metadata` | `pub` | `ThreadMetadata`, builder, pagination, conversions datetime |
| `model::agent_job` | `pub` | `AgentJob`, `AgentJobItem`, statuts, params de création |
| `model::log` | `pub` | `LogEntry`, `LogRow`, `LogQuery` |
| `model::memories` | `pub` | `Stage1Output`, claims outcomes, params de réclamation |
| `model::thread_goal` | `pub` | `ThreadGoal`, `ThreadGoalStatus` |
| `model::backfill_state` | `pub` | `BackfillState`, `BackfillStatus` |
| `model::graph` | `pub` | `DirectionalThreadSpawnEdgeStatus` |
| `log_db` | `pub` | `LogDbLayer` (`tracing::Layer`), `LogWriter`, `LogSinkQueueConfig` |
| `extract` | `pub` | `apply_rollout_item`, `rollout_item_affects_thread_metadata` |
| `audit` | `pub` | `read_thread_state_audit_rows` (lecture seule, sans migration) |
| `telemetry` | `pub` | Trait `DbTelemetry`, handle global `OnceLock`, constantes de métriques |
| `migrations` | `pub(crate)` | Quatre `Migrator` sqlx statiques, wrappés avec `ignore_missing: true` |
| `paths` | `pub(crate)` | `file_modified_time_utc` (fs async) |
| `src/bin/logs_client.rs` | bin | Client CLI de consultation des logs SQLite |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

#### Structs publiques

| Symbole | Module | Rôle |
|---------|--------|------|
| `StateRuntime` | `runtime` | Point d'entrée principal, toujours utilisé via `Arc<Self>` ; possède les 4 pools + `GoalStore` + `MemoryStore` + watermark atomique |
| `ThreadMetadata` | `model::thread_metadata` | Snapshot d'un thread (24 champs) : id, chemin rollout, source, modèle, git, tokens, archivage… |
| `ThreadMetadataBuilder` | `model::thread_metadata` | Builder pour `ThreadMetadata` ; `new(…)` + `build(default_provider)` |
| `ThreadFilterOptions<'a>` | `runtime::threads` | 8 filtres de pagination pour `list_threads` |
| `ThreadsPage` | `model::thread_metadata` | Page de résultats : `items`, `next_anchor`, `num_scanned_rows` |
| `Anchor` | `model::thread_metadata` | Curseur de pagination basé sur `DateTime<Utc>` |
| `ExtractionOutcome` | `model::thread_metadata` | Résultat d'extraction : `metadata`, `memory_mode`, `parse_errors` |
| `BackfillStats` | `model::thread_metadata` | `scanned`, `upserted`, `failed` |
| `GoalStore` | `runtime::goals` | Store d'objectifs par thread (pool goals SQLite) ; `Clone` |
| `GoalUpdate` | `runtime::goals` | Patch partiel d'objectif (4 champs `Option`) |
| `ThreadGoal` | `model::thread_goal` | Objectif persisté : id, statut, budget tokens, temps utilisé |
| `MemoryStore` | `runtime::memories` | Pipeline mémoire Stage 1 / Phase 2 ; possède le pool memories + référence pool state |
| `Stage1Output` | `model::memories` | Sortie Stage 1 : `thread_id`, `raw_memory`, `rollout_summary`, `rollout_slug`, `cwd`, `git_branch`, `generated_at` |
| `Stage1JobClaim` | `model::memories` | Thread réclamé pour Stage 1 avec `ownership_token` |
| `Stage1StartupClaimParams<'a>` | `model::memories` | Paramètres de réclamation au démarrage (limites, âge, idle, sources, lease) |
| `AgentJob` | `model::agent_job` | Job batch (14 champs) : id, nom, statut, instruction, CSV I/O, schema JSON sortie |
| `AgentJobItem` | `model::agent_job` | Item d'un job (14 champs) : row_json, result_json, thread assigné, tentatives |
| `AgentJobProgress` | `model::agent_job` | Compteurs par statut : total/pending/running/completed/failed |
| `AgentJobCreateParams` | `model::agent_job` | 9 champs de création de job |
| `AgentJobItemCreateParams` | `model::agent_job` | `item_id`, `row_index`, `source_id`, `row_json` |
| `LogEntry` | `model::log` | Entrée de log (11 champs) : ts, ts_nanos, level, target, message, feedback_log_body, thread_id, process_uuid… |
| `LogQuery` | `model::log` | 10 filtres de requête logs (`Default`) |
| `BackfillState` | `model::backfill_state` | `status`, `last_watermark`, `last_success_at` ; `Default` |
| `RemoteControlEnrollmentRecord` | `runtime::remote_control` | `websocket_url`, `account_id`, `app_server_client_name`, `server_id`, `environment_id`, `server_name` |
| `RuntimeDbPath` | `runtime` | `label: &'static str`, `path: PathBuf` |
| `ThreadStateAuditRow` | `audit` | Ligne d'audit : id, chemin, archivé, source, model_provider |
| `LogDbLayer` | `log_db` | `tracing::Layer` asynchrone ; buffering 512 entrées, flush batch 128, intervalle 2 s |
| `LogSinkQueueConfig` | `log_db` | Paramètres de la queue : `queue_capacity`, `batch_size`, `flush_interval` ; `Default` + `Clone` |

#### Enums publiques

| Symbole | Module | Variantes |
|---------|--------|-----------|
| `AgentJobStatus` | `model::agent_job` | `Pending`, `Running`, `Completed`, `Failed`, `Cancelled` |
| `AgentJobItemStatus` | `model::agent_job` | `Pending`, `Running`, `Completed`, `Failed` |
| `ThreadGoalStatus` | `model::thread_goal` | `Active`, `Paused`, `Blocked`, `UsageLimited`, `BudgetLimited`, `Complete` |
| `GoalAccountingMode` | `runtime::goals` | `ActiveStatusOnly`, `ActiveOnly`, `ActiveOrComplete`, `ActiveOrStopped` |
| `GoalAccountingOutcome` | `runtime::goals` | `Unchanged(Option<ThreadGoal>)`, `Updated(ThreadGoal)` |
| `BackfillStatus` | `model::backfill_state` | `Pending`, `Running`, `Complete` |
| `DirectionalThreadSpawnEdgeStatus` | `model::graph` | `Open`, `Closed` (strum `AsRefStr`, `Display`, `EnumString`, snake_case) |
| `Stage1JobClaimOutcome` | `model::memories` | `Claimed { ownership_token }`, `SkippedUpToDate`, `SkippedRunning`, `SkippedRetryBackoff`, `SkippedRetryExhausted` |
| `Phase2JobClaimOutcome` | `model::memories` | `Claimed { ownership_token, input_watermark: i64 }`, `SkippedRetryUnavailable`, `SkippedCooldown`, `SkippedRunning` |
| `SortKey` | `model::thread_metadata` | `CreatedAt`, `UpdatedAt` |
| `SortDirection` | `model::thread_metadata` | `Asc`, `Desc` |

#### Traits publics

| Symbole | Module | Rôle |
|---------|--------|------|
| `DbTelemetry` | `telemetry` | `counter(name, tags)` + `record_duration(name, ms, tags)` ; `Send + Sync + 'static` |
| `LogWriter<S>` | `log_db` | Extension de `Layer<S>` avec méthode `flush() -> impl Future` |

#### Types privés / pub(crate) notables

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `ThreadRow` | `pub(crate)` | `model::thread_metadata` | Miroir SQLite de `ThreadMetadata` |
| `AgentJobRow` | `pub(crate)` | `model::agent_job` | Miroir SQLite de `AgentJob` |
| `AgentJobItemRow` | `pub(crate)` | `model::agent_job` | Miroir SQLite de `AgentJobItem` |
| `ThreadGoalRow` | `pub(crate)` | `model::thread_goal` | Miroir SQLite de `ThreadGoal` |
| `LogRow` | `pub` | `model::log` | Ligne lue depuis la DB (`FromRow`) |
| `RuntimeDbSpec` | privé | `runtime` | Spec de démarrage d'une base (label, filename, kind, phases) |
| `DbKind` | `pub(crate)` | `telemetry` | `State`, `Logs`, `Goals`, `Memories` |
| `DbTelemetryHandle` | `pub` | `telemetry` | `Arc<dyn DbTelemetry>` |
| `SpanLogContext` | privé | `log_db` | Contexte de span stocké dans les extensions tracing |
| `LogDbCommand` | privé | `log_db` | `Entry(Box<LogEntry>)` \| `Flush(oneshot::Sender<()>)` |

---

### 4.2 Fonctions et méthodes publiques

#### `StateRuntime` — initialisation

| Méthode | Rôle |
|---------|------|
| `StateRuntime::init(coder_home, default_provider) -> anyhow::Result<Arc<Self>>` | Ouvre les 4 bases, exécute les migrations, insère la ligne backfill |
| `coder_home(&self) -> &Path` | Répertoire racine SQLite |
| `thread_goals(&self) -> &GoalStore` | Accès au store d'objectifs |
| `memories(&self) -> &MemoryStore` | Accès au store de mémoires |
| `clear_memory_data_in_sqlite_home(path) -> anyhow::Result<bool>` | Fonction associée (`StateRuntime::…`) : vide les données mémoire sur le disque |

#### Fonctions libres du module `runtime`

> Définies au niveau module (hors `impl StateRuntime`), toutes `pub` et
> réexportées depuis `lib.rs` ; à appeler par chemin (`coder_state::…`), pas
> sur une instance.

| Fonction | Rôle |
|----------|------|
| `state_db_filename() -> String` | Nom de fichier de la base d'état |
| `state_db_path(coder_home: &Path) -> PathBuf` | Chemin de la base d'état |
| `logs_db_filename() -> String` | Nom de fichier de la base de logs |
| `logs_db_path(coder_home: &Path) -> PathBuf` | Chemin de la base de logs |
| `goals_db_filename() -> String` | Nom de fichier de la base d'objectifs |
| `goals_db_path(coder_home: &Path) -> PathBuf` | Chemin de la base d'objectifs |
| `memories_db_filename() -> String` | Nom de fichier de la base de mémoires |
| `memories_db_path(coder_home: &Path) -> PathBuf` | Chemin de la base de mémoires |
| `runtime_db_paths(coder_home: &Path) -> Vec<RuntimeDbPath>` | Chemins des 4 bases |
| `sqlite_integrity_check(path: &Path) -> anyhow::Result<Vec<String>>` | `PRAGMA integrity_check` en lecture seule (`async`) |

#### `StateRuntime` — threads

| Méthode | Rôle |
|---------|------|
| `get_thread(id)` | Lecture d'un thread par id |
| `upsert_thread(builder)` | Insert-or-update avec préservation git + watermark atomique |
| `insert_thread_if_absent(builder)` | Insert uniquement si absent |
| `apply_rollout_items(thread_id, items, …)` | Applique un lot de `RolloutItem` sur un thread |
| `list_threads(opts, limit)` | Pagination avec filtres (source, modèle, cwd, archivé, recherche texte) |
| `list_thread_ids()` | Tous les ids |
| `update_thread_title(id, title)` | Mise à jour du titre |
| `update_thread_git_info(id, sha, branch, origin)` | Mise à jour des champs git |
| `touch_thread_updated_at(id)` | Rafraîchit `updated_at` |
| `mark_archived(id)` / `mark_unarchived(id)` | Archivage / désarchivage |
| `delete_thread(id)` | Supprime thread + objectif + mémoire Stage 1 |
| `get_thread_memory_mode(id)` | Lecture du mode mémoire |
| `set_thread_memory_mode(id, mode)` | Écriture du mode mémoire |
| `set_thread_preview_if_empty(id, preview)` | Renseigne le preview si vide |
| `upsert_thread_spawn_edge(parent, child, status)` | Crée ou met à jour un arc de spawn |
| `set_thread_spawn_edge_status(child, status)` | Mise à jour du statut de l'arc entrant de l'enfant |
| `list_thread_spawn_children(id)` / `_with_status` | Fils directs |
| `list_thread_spawn_descendants(id)` / `_with_status` | Sous-arbre (CTE récursif) |
| `find_thread_spawn_child_by_path(parent, path)` | Recherche par chemin rollout |
| `find_thread_spawn_descendant_by_path(root, path)` | Recherche récursive |
| `find_rollout_path_by_id(id)` | Chemin rollout par id |
| `find_thread_by_exact_title(title)` | Recherche par titre exact |

#### `StateRuntime` — logs

| Méthode | Rôle |
|---------|------|
| `insert_log(entry)` | Insère une entrée puis prune |
| `insert_logs(entries)` | Insertion batch |
| `query_logs(query)` | Requête filtrée de logs |
| `query_feedback_logs_for_threads(ids)` | Feedback logs pour plusieurs threads |
| `query_feedback_logs(thread_id)` | Feedback logs formatés pour un thread |
| `max_log_id()` | Dernier id de log |
| `delete_logs_before(ts)` | Suppression par timestamp |
| `run_logs_startup_maintenance()` | Purge 10 jours + checkpoint WAL passif |

#### `StateRuntime` — backfill

| Méthode | Rôle |
|---------|------|
| `get_backfill_state()` | Lecture du statut backfill |
| `try_claim_backfill(lease_seconds)` | Réclame le slot singleton (renvoie `false` si complet ou actif) |
| `mark_backfill_running()` | Marque Running |
| `checkpoint_backfill(watermark)` | Enregistre le curseur |
| `mark_backfill_complete(watermark)` | Finalise le backfill |

#### `StateRuntime` — remote control

| Méthode | Rôle |
|---------|------|
| `get_remote_control_enrollment()` | Lecture |
| `upsert_remote_control_enrollment(record)` | Upsert |
| `delete_remote_control_enrollment()` | Suppression |

#### `StateRuntime` — agent jobs

| Méthode | Rôle |
|---------|------|
| `create_agent_job(params, items)` | Crée job + items en transaction |
| `get_agent_job(id)` | Lecture |
| `list_agent_job_items(job_id, status, limit)` | Liste items filtrés |
| `get_agent_job_item(job_id, item_id)` | Lecture item |
| `get_agent_job_progress(job_id)` | Compteurs par statut |
| `mark_agent_job_running/completed/failed/cancelled` | Transitions d'état du job |
| `is_agent_job_cancelled(id)` | Interrogation d'état |
| `mark_agent_job_item_running(…)` / `_with_thread` | Transition Pending→Running |
| `mark_agent_job_item_pending(…)` | Retour en Pending |
| `set_agent_job_item_thread(…)` | Assigne un thread à l'item |
| `report_agent_job_item_result(…, result_json)` | Complète l'item atomiquement (vérifie ownership du thread) |
| `mark_agent_job_item_completed/failed` | Transitions finales |

#### `GoalStore`

| Méthode | Rôle |
|---------|------|
| `get_thread_goal(thread_id)` | Lecture |
| `insert_thread_goal(thread_id, goal)` | Insertion |
| `replace_thread_goal(thread_id, goal)` | Remplacement |
| `update_thread_goal(thread_id, update)` | Mise à jour partielle (protégée si BudgetLimited) |
| `pause_active_thread_goal(thread_id)` | Paused si Active |
| `usage_limit_active_thread_goal(thread_id)` | UsageLimited si Active |
| `delete_thread_goal(thread_id)` | Suppression |
| `account_thread_goal_usage(thread_id, tokens, seconds, mode)` | Comptabilise tokens+temps, applique limite budget |

#### `MemoryStore`

| Méthode | Rôle |
|---------|------|
| `claim_stage1_jobs_for_startup(params)` | Réclame des jobs Stage 1 au démarrage (lease, filtres) |
| `try_claim_stage1_job(thread_id, token, params)` | Tente la réclamation d'un job Stage 1 pour un thread |
| `mark_stage1_job_succeeded(thread_id, token, output)` | Enregistre la sortie Stage 1 |
| `mark_stage1_job_succeeded_no_output(thread_id, token)` | Stage 1 OK sans sortie |
| `mark_stage1_job_failed(thread_id, token, error)` | Échec Stage 1 |
| `record_stage1_output_usage(thread_id)` | Marque la sortie comme utilisée |
| `list_stage1_outputs_for_global()` | Liste les sorties éligibles Phase 2 |
| `get_phase2_input_selection(watermark, limit)` | Sélection paginée pour Phase 2 |
| `prune_stage1_outputs_for_retention()` | Purge les sorties obsolètes |
| `mark_thread_memory_mode_polluted(thread_id)` | Invalide le mode mémoire d'un thread |
| `enqueue_global_consolidation()` | Enfile une consolidation globale |
| `try_claim_global_phase2_job(token)` | Réclame le singleton Phase 2 (cooldown 6 h) |
| `heartbeat_global_phase2_job(token)` | Renouvelle le lease Phase 2 |
| `mark_global_phase2_job_succeeded(token, watermark)` | Finalise Phase 2 |
| `mark_global_phase2_job_failed(token, error)` | Échec Phase 2 |
| `mark_global_phase2_job_failed_if_unowned(token)` | Échec conditionnel (idempotent) |
| `clear_memory_data()` | Vide toutes les données mémoire |

#### Module `extract`

| Fonction | Rôle |
|----------|------|
| `apply_rollout_item(metadata, item, default_provider)` | Applique un `RolloutItem` sur un `ThreadMetadata` mutable |
| `rollout_item_affects_thread_metadata(item) -> bool` | Filtre rapide avant application |

#### Module `audit`

| Fonction | Rôle |
|----------|------|
| `read_thread_state_audit_rows(path) -> Result<Vec<ThreadStateAuditRow>>` | Lit les lignes d'audit en lecture seule |

#### Module `telemetry`

| Fonction | Rôle |
|----------|------|
| `install_process_db_telemetry(handle) -> bool` | Installe le handle global (une seule fois) |
| `record_backfill_gate(outcome, db_kind)` | Enregistre un compteur de backfill |
| `record_fallback(db_kind)` | Enregistre un compteur de fallback |

#### Module `log_db`

| Fonction / méthode | Rôle |
|--------------------|------|
| `log_db::start(state_db) -> LogDbLayer` | Crée et démarre le layer avec config par défaut |
| `LogDbLayer::start(state_db)` | Alias de `start` |
| `LogDbLayer::start_with_config(state_db, config)` | Démarrage avec config personnalisée |
| `LogDbLayer::flush()` | Attend que toutes les entrées acceptées soient persistées |

---

### 4.3 Constantes / statiques

| Symbole | Visibilité | Valeur / Rôle |
|---------|-----------|---------------|
| `SQLITE_HOME_ENV` | `pub` | `"AILIANCE_CODER_SQLITE_HOME"` — variable d'env pour surcharger le répertoire |
| `STATE_DB_FILENAME` | `pub` | `"state_5.sqlite"` |
| `LOGS_DB_FILENAME` | `pub` | `"logs_2.sqlite"` |
| `GOALS_DB_FILENAME` | `pub` | `"goals_1.sqlite"` |
| `MEMORIES_DB_FILENAME` | `pub` | `"memories_1.sqlite"` |
| `DB_ERROR_METRIC` | `pub` | Nom de métrique d'erreur SQLite |
| `DB_METRIC_BACKFILL` | `pub` | Nom de métrique backfill gate |
| `DB_METRIC_BACKFILL_DURATION_MS` | `pub` | Nom de métrique durée backfill |
| `DB_INIT_METRIC` | `pub` | Nom de métrique d'initialisation |
| `DB_INIT_DURATION_METRIC` | `pub` | Nom de métrique durée d'init |
| `DB_FALLBACK_METRIC` | `pub` | Nom de métrique fallback |
| `LOG_PARTITION_SIZE_LIMIT_BYTES` | privé | `10 * 1024 * 1024` (10 Mio) |
| `LOG_PARTITION_ROW_LIMIT` | privé | `1_000` lignes par partition |
| `MIN_EPOCH_MILLIS` | privé | `1_577_836_800_000` — seuil détection timestamp en secondes |
| `IMAGE_ONLY_USER_MESSAGE_PLACEHOLDER` | privé | `"[Image]"` |
| `JOB_KIND_MEMORY_STAGE1` | privé | `"memory_stage1"` |
| `JOB_KIND_MEMORY_CONSOLIDATE_GLOBAL` | privé | `"memory_consolidate_global"` |
| `MEMORY_CONSOLIDATION_JOB_KEY` | privé | `"global"` |
| `PHASE2_SUCCESS_COOLDOWN_SECONDS` | privé | `6 * 60 * 60` (6 heures) |
| `PHASE2_INPUT_SELECTION_PAGE_SIZE` | privé | `512` |
| `DEFAULT_RETRY_REMAINING` | privé | `3` |
| `LOG_QUEUE_CAPACITY` | privé | `512` |
| `LOG_BATCH_SIZE` | privé | `128` |
| `LOG_FLUSH_INTERVAL` | privé | `Duration::from_secs(2)` |
| `PROCESS_DB_TELEMETRY` | privé | `OnceLock<DbTelemetryHandle>` global process |
| `STATE_MIGRATOR` | `pub(crate)` | `sqlx::migrate!("./migrations")` |
| `LOGS_MIGRATOR` | `pub(crate)` | `sqlx::migrate!("./logs_migrations")` |
| `GOALS_MIGRATOR` | `pub(crate)` | `sqlx::migrate!("./goals_migrations")` |
| `MEMORIES_MIGRATOR` | `pub(crate)` | `sqlx::migrate!("./memory_migrations")` |

---

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `StateRuntime` | `runtime` |
| `GoalStore`, `GoalUpdate`, `GoalAccountingMode`, `GoalAccountingOutcome` | `runtime::goals` |
| `MemoryStore` | `runtime::memories` |
| `RemoteControlEnrollmentRecord` | `runtime::remote_control` |
| `ThreadFilterOptions` | `runtime::threads` |
| `ThreadMetadata`, `ThreadMetadataBuilder`, `ThreadsPage`, `Anchor`, `ExtractionOutcome`, `BackfillStats`, `SortKey`, `SortDirection` | `model::thread_metadata` |
| `AgentJob`, `AgentJobItem`, `AgentJobStatus`, `AgentJobItemStatus`, `AgentJobProgress`, `AgentJobCreateParams`, `AgentJobItemCreateParams` | `model::agent_job` |
| `LogEntry`, `LogRow`, `LogQuery` | `model::log` |
| `Stage1Output`, `Stage1JobClaimOutcome`, `Stage1JobClaim`, `Stage1StartupClaimParams`, `Phase2JobClaimOutcome` | `model::memories` |
| `ThreadGoal`, `ThreadGoalStatus` | `model::thread_goal` |
| `BackfillState`, `BackfillStatus` | `model::backfill_state` |
| `DirectionalThreadSpawnEdgeStatus` | `model::graph` |
| `DbTelemetry`, `DbTelemetryHandle`, `install_process_db_telemetry`, `record_backfill_gate`, `record_fallback` | `telemetry` |
| `ThreadStateAuditRow`, `read_thread_state_audit_rows` | `audit` |
| `apply_rollout_item`, `rollout_item_affects_thread_metadata` | `extract` |
| `SQLITE_HOME_ENV`, `STATE_DB_FILENAME`, `LOGS_DB_FILENAME`, `GOALS_DB_FILENAME`, `MEMORIES_DB_FILENAME` | `lib.rs` |
| `DB_ERROR_METRIC`, `DB_METRIC_BACKFILL`, `DB_METRIC_BACKFILL_DURATION_MS`, `DB_INIT_METRIC`, `DB_INIT_DURATION_METRIC`, `DB_FALLBACK_METRIC` | `lib.rs` |

---

## 5. Diagramme d'architecture (modules et bases de données)

```mermaid
graph TD
    RT["StateRuntime\n(Arc)"]
    subgraph "state_5.sqlite"
        TH["threads"]
        SE["thread_spawn_edges"]
        AJ["agent_jobs / agent_job_items"]
        BF["backfill_state"]
        RC["remote_control_enrollment"]
    end
    subgraph "logs_2.sqlite"
        LG["logs"]
    end
    subgraph "goals_1.sqlite"
        GL["thread_goals"]
    end
    subgraph "memories_1.sqlite"
        M1["memory_stage1_jobs"]
        M2["memory_stage1_outputs"]
        M3["memory_consolidate_jobs"]
    end
    RT -->|"pool"| TH
    RT -->|"pool"| SE
    RT -->|"pool"| AJ
    RT -->|"pool"| BF
    RT -->|"pool"| RC
    RT -->|"logs_pool"| LG
    RT -->|"thread_goals (GoalStore)"| GL
    RT -->|"memories (MemoryStore)"| M1
    RT -->|"memories (MemoryStore)"| M2
    RT -->|"memories (MemoryStore)"| M3
    LD["LogDbLayer\n(tracing::Layer)"] -->|"insert_logs"| RT
    EX["extract::apply_rollout_item"] -->|"mute ThreadMetadata"| RT
```

---

## 6. Diagramme de flux — pipeline mémoire deux phases

```mermaid
flowchart LR
    RO["Fichiers\nrollout JSONL"]
    S1C["claim_stage1_jobs_for_startup\n(démarrage, lease)"]
    S1P["Traitement\nStage 1\n(coder-memories-write)"]
    S1DB["memory_stage1_outputs\n(memories DB)"]
    GC["enqueue_global_consolidation"]
    S2C["try_claim_global_phase2_job\n(cooldown 6 h)"]
    S2P["Consolidation\nglobale\n(Phase 2)"]
    MEM["Mémoire\nconsolidée"]

    RO --> S1C
    S1C -->|"Stage1JobClaim"| S1P
    S1P -->|"mark_stage1_job_succeeded"| S1DB
    S1DB --> GC
    GC --> S2C
    S2C -->|"Phase2JobClaimOutcome::Claimed"| S2P
    S2P -->|"mark_global_phase2_job_succeeded"| MEM
    S2P -->|"mark_global_phase2_job_failed"| S2C

    S1C -->|"SkippedUpToDate\nSkippedRunning\n…"| RO
    S2C -->|"SkippedCooldown\nSkippedRunning\n…"| GC
```

---

## 7. Diagramme de séquence — démarrage de StateRuntime

```mermaid
sequenceDiagram
    participant Appelant
    participant StateRuntime
    participant "SQLite state_5"
    participant "SQLite logs_2"
    participant "SQLite goals_1"
    participant "SQLite memories_1"

    Appelant->>StateRuntime: init(coder_home, default_provider)
    StateRuntime->>"SQLite state_5": open (WAL, pool 5 conn, auto_vacuum INCREMENTAL)
    StateRuntime->>"SQLite state_5": runtime_state_migrator().run() [ignore_missing=true]
    StateRuntime->>"SQLite logs_2": open + runtime_logs_migrator().run()
    StateRuntime->>"SQLite goals_1": open + runtime_goals_migrator().run()
    StateRuntime->>"SQLite memories_1": open + runtime_memories_migrator().run()
    StateRuntime->>"SQLite state_5": ensure_backfill_state_row_in_pool()
    StateRuntime->>Appelant: Ok(Arc<StateRuntime>)

    note over StateRuntime: thread_updated_at_millis = AtomicI64(0)
    note over StateRuntime: GoalStore et MemoryStore partagent les Arc<SqlitePool>
```

---

## 8. Points d'attention

### Invariants critiques

- **`StateRuntime` toujours via `Arc`** : aucune méthode ne prend `self` par valeur ; la crate est conçue pour être clonée entre tâches Tokio via `Arc::clone`.
- **Watermark `updated_at` monotone** : `allocate_thread_updated_at` fait une boucle CAS sur `Arc<AtomicI64>` pour garantir des curseurs croissants sans requête SQL, même sous concurrence élevée.
- **Préservation des champs git** : l'upsert thread utilise `COALESCE(threads.git_sha, excluded.git_sha)` — une fois définis, les champs git ne peuvent pas être écrasés par `NULL`.
- **Singleton backfill** : `try_claim_backfill` est protégé par une condition SQL `status != Complete AND (status != Running OR updated_at <= lease_cutoff)` ; un binary plus récent qui a migré la DB ne bloque pas un binary plus ancien grâce à `ignore_missing: true`.
- **Budget BudgetLimited immuable** : quand `tokens_used >= token_budget`, le statut `BudgetLimited` est positionné immédiatement et `update_thread_goal` ne peut plus le remplacer par `Paused` ou `Blocked`.

### Persistance et état process-wide

- **`PROCESS_DB_TELEMETRY`** est un `OnceLock` global : `install_process_db_telemetry` ne peut être appelé qu'une fois par processus. Les appels ultérieurs retournent `false` silencieusement.
- **`LogDbLayer::process_uuid`** est généré une seule fois par processus via un autre `OnceLock` (`PROCESS_LOG_UUID`) combinant PID + UUIDv4.
- **`LogDbLayer` non-bloquant** : `on_event` utilise `try_send` — si la queue (512 entrées) est pleine, l'événement est silencieusement ignoré. Appeler `flush()` est nécessaire pour garantir la persistance avant un arrêt.

### Compatibilité ascendante des migrations

`runtime_migrator` clone le `Migrator` sqlx statique et y positionne `ignore_missing: true`. Un binary plus ancien qui ouvre une base migrée par un binary plus récent ne plante pas sur les migrations inconnues. Corollaire : les migrations ne peuvent jamais être réordonnées ni supprimées.

### Gestion des timestamps legacy

`epoch_millis_to_datetime` détecte les timestamps en secondes (valeur `< 1_577_836_800_000`, soit avant le 1er janvier 2020) et les multiplie par 1 000. Les données historiques pré-migration sont ainsi correctement interprétées sans conversion explicite.

### Sentinel chaîne vide (`RemoteControlEnrollmentRecord`)

`app_server_client_name` vaut `None` en Rust mais est persisté en base sous forme de chaîne vide `""` pour des raisons de contrainte d'unicité SQLite (SQLite traite plusieurs `NULL` comme distincts dans une contrainte `UNIQUE`).

### Encodage enum → DB

`enum_to_string<T: Serialize>` passe par `serde_json::to_string` puis retire les guillemets. Ce choix introduit une dépendance implicite entre les attributs serde des enums et leur représentation en base ; un renommage de variante sans migration est un bug silencieux.

### Pruning des logs par fenêtre glissante

La rétention est calculée par une **fonction de fenêtre SQL** (`SUM(estimated_bytes) OVER PARTITION BY thread_id ORDER BY ts DESC`) plutôt qu'une suppression naïve par âge. Le double critère (10 Mio ou 1 000 lignes) s'applique par `thread_id` ; les lignes sans `thread_id` sont partitionnées par `process_uuid`.

### Dette identifiée

- `#![warn(missing_docs)]` n'est pas encore activé sur cette crate.
- Quelques `unwrap_or_default()` sur des conversions `usize::try_from(i64)` dans `get_agent_job_progress` — inoffensifs (valeurs SQL jamais négatives) mais contournent le lint `clippy::unwrap_used`.
- `report_agent_job_item_result` vérifie l'ownership via `assigned_thread_id = ?` dans le `WHERE` SQL — un thread qui rapporte un résultat sans avoir été assigné est silencieusement rejeté (`rows_affected == 0`).
- La Phase 2 consolide globalement sans parallélisme : un seul job singleton actif à la fois, cooldown 6 h strict, sans mécanisme de backpressure si le volume Stage 1 est très élevé.
