# `coder-state`

> Crate `lib` — dossier `coder-rs/state`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : SQLite-backed state for rollout metadata. This crate is intentionally small and focused: it extracts rollout metadata from JSONL rollouts and mirrors it into a local SQLite database. Backfill orchestration and rollout scanning live in `coder-core`.

## Fichiers (25)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/audit.rs` | Read-only state database queries for diagnostics. | `struct ThreadStateAuditRow`, `fn read_thread_state_audit_rows` |
| `src/bin/logs_client.rs` | — | — |
| `src/extract.rs` | — | `fn apply_rollout_item`, `fn rollout_item_affects_thread_metadata` |
| `src/lib.rs` | SQLite-backed state for rollout metadata. This crate is intentionally small and focused: it extracts rollout metadata from JSONL rollouts and mirrors it into a local SQLite database. Backfill orchestration and rollout scanning live in `coder-core`. | `mod log_db`, `use model`, `use runtime`, `use audit`, `use extract`, `use telemetry`, `const SQLITE_HOME_ENV`, `const LOGS_DB_FILENAME`, `const GOALS_DB_FILENAME`, `const MEMORIES_DB_FILENAME`, `const STATE_DB_FILENAME`, `const DB_ERROR_METRIC`, `const DB_METRIC_BACKFILL`, `const DB_METRIC_BACKFILL_DURATION_MS`, `const DB_INIT_METRIC`, `const DB_INIT_DURATION_METRIC`, `const DB_FALLBACK_METRIC` |
| `src/log_db.rs` | Tracing log export into the local SQLite log database. This module provides a `tracing_subscriber::Layer` that captures events, formats each one into a `LogEntry`, and sends entries to a bounded background queue. The background task inserts into the dedicated `logs` SQLite database in batches to keep logging overhead low. ## Usage ```no_run use coder_state::log_db; use tracing_subscriber::prelude::*; # async fn example(state_db: std::sync::Arc<coder_state::StateRuntime>) { let layer = log_db::start(state_db); let _ = tracing_subscriber::registry()     .with(layer)     .try_init(); # } ``` | `struct LogSinkQueueConfig`, `trait LogWriter`, `struct LogDbLayer`, `fn start`, `fn start_with_config`, `fn flush` |
| `src/migrations.rs` | — | — |
| `src/model/agent_job.rs` | — | `enum AgentJobStatus`, `fn as_str`, `fn parse`, `fn is_final`, `enum AgentJobItemStatus`, `struct AgentJob`, `struct AgentJobItem`, `struct AgentJobProgress`, `struct AgentJobCreateParams`, `struct AgentJobItemCreateParams` |
| `src/model/backfill_state.rs` | — | `struct BackfillState`, `enum BackfillStatus`, `fn as_str`, `fn parse` |
| `src/model/graph.rs` | — | `enum DirectionalThreadSpawnEdgeStatus` |
| `src/model/log.rs` | — | `struct LogEntry`, `struct LogRow`, `struct LogQuery` |
| `src/model/memories.rs` | — | `struct Stage1Output`, `enum Stage1JobClaimOutcome`, `struct Stage1JobClaim`, `struct Stage1StartupClaimParams`, `enum Phase2JobClaimOutcome` |
| `src/model/mod.rs` | — | `use agent_job`, `use backfill_state`, `use graph`, `use log`, `use memories`, `use thread_goal`, `use thread_metadata` |
| `src/model/thread_goal.rs` | — | `enum ThreadGoalStatus`, `fn as_str`, `fn is_active`, `fn is_terminal`, `struct ThreadGoal` |
| `src/model/thread_metadata.rs` | — | `enum SortKey`, `enum SortDirection`, `struct Anchor`, `struct ThreadsPage`, `struct ExtractionOutcome`, `struct ThreadMetadata`, `struct ThreadMetadataBuilder`, `fn new`, `fn build`, `fn prefer_existing_git_info`, `fn prefer_existing_explicit_title`, `fn diff_fields`, `struct BackfillStats` |
| `src/paths.rs` | — | — |
| `src/runtime/agent_jobs.rs` | — | `fn create_agent_job`, `fn get_agent_job`, `fn list_agent_job_items`, `fn get_agent_job_item`, `fn mark_agent_job_running`, `fn mark_agent_job_completed`, `fn mark_agent_job_failed`, `fn mark_agent_job_cancelled`, `fn is_agent_job_cancelled`, `fn mark_agent_job_item_running`, `fn mark_agent_job_item_running_with_thread`, `fn mark_agent_job_item_pending`, `fn set_agent_job_item_thread`, `fn report_agent_job_item_result`, `fn mark_agent_job_item_completed`, `fn mark_agent_job_item_failed`, `fn get_agent_job_progress` |
| `src/runtime/backfill.rs` | — | `fn get_backfill_state`, `fn try_claim_backfill`, `fn mark_backfill_running`, `fn checkpoint_backfill`, `fn mark_backfill_complete` |
| `src/runtime/goals.rs` | — | `struct GoalStore`, `struct GoalUpdate`, `enum GoalAccountingOutcome`, `enum GoalAccountingMode`, `fn get_thread_goal`, `fn replace_thread_goal`, `fn insert_thread_goal`, `fn update_thread_goal`, `fn pause_active_thread_goal`, `fn usage_limit_active_thread_goal`, `fn delete_thread_goal`, `fn account_thread_goal_usage` |
| `src/runtime/logs.rs` | — | `fn insert_log`, `fn insert_logs`, `fn query_logs`, `fn query_feedback_logs_for_threads`, `fn query_feedback_logs`, `fn max_log_id` |
| `src/runtime/memories.rs` | — | `struct MemoryStore`, `fn clear_memory_data`, `fn record_stage1_output_usage`, `fn claim_stage1_jobs_for_startup`, `fn list_stage1_outputs_for_global`, `fn prune_stage1_outputs_for_retention`, `fn get_phase2_input_selection`, `fn mark_thread_memory_mode_polluted`, `fn try_claim_stage1_job`, `fn mark_stage1_job_succeeded`, `fn mark_stage1_job_succeeded_no_output`, `fn mark_stage1_job_failed`, `fn enqueue_global_consolidation`, `fn try_claim_global_phase2_job`, `fn heartbeat_global_phase2_job`, `fn mark_global_phase2_job_succeeded`, `fn mark_global_phase2_job_failed`, `fn mark_global_phase2_job_failed_if_unowned` |
| `src/runtime/remote_control.rs` | — | `struct RemoteControlEnrollmentRecord`, `fn get_remote_control_enrollment`, `fn upsert_remote_control_enrollment`, `fn delete_remote_control_enrollment` |
| `src/runtime/test_support.rs` | — | — |
| `src/runtime/threads.rs` | — | `fn get_thread`, `fn get_thread_memory_mode`, `fn set_thread_preview_if_empty`, `fn upsert_thread_spawn_edge`, `fn set_thread_spawn_edge_status`, `fn list_thread_spawn_children_with_status`, `fn list_thread_spawn_children`, `fn list_thread_spawn_descendants_with_status`, `fn list_thread_spawn_descendants`, `fn find_thread_spawn_child_by_path`, `fn find_thread_spawn_descendant_by_path`, `fn find_rollout_path_by_id`, `fn find_thread_by_exact_title`, `fn list_threads`, `fn list_thread_ids`, `fn upsert_thread`, `fn insert_thread_if_absent`, `fn set_thread_memory_mode`, `fn update_thread_title`, `fn touch_thread_updated_at`, `fn update_thread_git_info`, `fn apply_rollout_items`, `fn mark_archived`, `fn mark_unarchived`, `fn delete_thread` … (+1) |
| `src/runtime.rs` | — | `use goals`, `use memories`, `use remote_control`, `use threads`, `struct RuntimeDbPath`, `struct StateRuntime`, `fn init`, `fn coder_home`, `fn thread_goals`, `fn memories`, `fn clear_memory_data_in_sqlite_home`, `fn state_db_filename`, `fn state_db_path`, `fn logs_db_filename`, `fn logs_db_path`, `fn goals_db_filename`, `fn goals_db_path`, `fn memories_db_filename`, `fn memories_db_path`, `fn runtime_db_paths`, `fn sqlite_integrity_check` |
| `src/telemetry.rs` | — | `trait DbTelemetry`, `type DbTelemetryHandle`, `fn install_process_db_telemetry`, `fn record_backfill_gate`, `fn record_fallback` |
