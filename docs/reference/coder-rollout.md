# `coder-rollout`

> Crate `lib` — dossier `coder-rs/rollout`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Rollout persistence and discovery for Coder session files.

## Fichiers (17)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/compression.rs` | — | `fn spawn_rollout_compression_worker`, `fn open_rollout_line_reader`, `fn plain_rollout_path`, `struct RolloutLineReader`, `fn next_line`, `fn existing_rollout_path` |
| `src/compression_tests.rs` | _tests_ | — |
| `src/config.rs` | — | `trait RolloutConfigView`, `struct RolloutConfig`, `type Config`, `fn from_view` |
| `src/lib.rs` | Rollout persistence and discovery for Coder session files. | `mod state_db`, `use coder_login`, `const SESSIONS_SUBDIR`, `const ARCHIVED_SESSIONS_SUBDIR`, `static INTERACTIVE_SESSION_SOURCES`, `use coder_protocol`, `use compression`, `use config`, `use list`, `use metadata`, `use policy`, `use recorder`, `use search`, `use session_index`, `use state_db` |
| `src/list.rs` | — | `struct ThreadsPage`, `struct ThreadItem`, `type ConversationItem`, `type ConversationsPage`, `enum ThreadSortKey`, `enum SortDirection`, `enum ThreadListLayout`, `struct ThreadListConfig`, `struct Cursor`, `fn get_threads`, `fn get_threads_in_root`, `fn parse_cursor`, `fn read_thread_item_from_rollout`, `fn read_head_for_summary`, `fn read_session_meta_line`, `fn find_thread_path_by_id_str`, `fn find_archived_thread_path_by_id_str`, `fn rollout_date_parts` |
| `src/metadata.rs` | — | `fn builder_from_items`, `fn extract_metadata_from_rollout` |
| `src/metadata_tests.rs` | _tests_ | — |
| `src/policy.rs` | — | `fn is_persisted_rollout_item`, `fn persisted_rollout_items`, `fn should_persist_response_item`, `fn should_persist_response_item_for_memories`, `fn should_persist_event_msg` |
| `src/recorder.rs` | Persist Coder session rollouts (.jsonl) so sessions can be replayed or inspected later. | `struct RolloutRecorder`, `enum RolloutRecorderParams`, `fn new`, `fn with_multi_agent_version`, `fn resume`, `fn list_threads`, `fn list_threads_from_state_db`, `fn list_archived_threads`, `fn list_archived_threads_from_state_db`, `fn find_latest_thread_path`, `fn rollout_path`, `fn record_canonical_items`, `fn persist`, `fn flush`, `fn load_rollout_items`, `fn get_rollout_history`, `fn shutdown`, `fn append_rollout_item_to_path` |
| `src/recorder_tests.rs` | _tests_ | — |
| `src/search.rs` | — | `type RolloutSearchMatches`, `fn search_rollout_paths`, `fn search_rollout_matches`, `fn first_rollout_content_match_snippet` |
| `src/session_index.rs` | — | `struct SessionIndexEntry`, `fn append_thread_name`, `fn append_session_index_entry`, `fn find_thread_name_by_id`, `fn find_thread_names_by_ids`, `fn find_thread_meta_by_name_str` |
| `src/session_index_tests.rs` | _tests_ | — |
| `src/sqlite_metrics.rs` | — | — |
| `src/state_db.rs` | — | `use coder_state`, `type StateDbHandle`, `fn init`, `fn try_init`, `fn get_state_db`, `fn sqlite_telemetry_recorder`, `fn normalize_cwd_for_state_db`, `fn list_thread_ids_db`, `fn list_threads_db`, `fn find_rollout_path_by_id`, `fn mark_thread_memory_mode_polluted`, `fn reconcile_rollout`, `fn read_repair_rollout_path`, `fn apply_rollout_items`, `fn touch_thread_updated_at` |
| `src/state_db_tests.rs` | _tests_ | — |
| `src/tests.rs` | — | — |
