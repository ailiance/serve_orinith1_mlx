# `coder-thread-store`

> Crate `lib` — dossier `coder-rs/thread-store`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Storage-neutral thread persistence interfaces. Application code should treat [`coder_protocol::ThreadId`] as the only durable thread handle. Implementations are responsible for resolving that id to local rollout files, RPC requests, or any other backing store.

## Fichiers (18)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/error.rs` | — | `type ThreadStoreResult`, `enum ThreadStoreError` |
| `src/in_memory.rs` | — | `struct InMemoryThreadStoreCalls`, `struct InMemoryThreadStore`, `fn for_id`, `fn remove_id`, `fn calls` |
| `src/lib.rs` | Storage-neutral thread persistence interfaces. Application code should treat [`coder_protocol::ThreadId`] as the only durable thread handle. Implementations are responsible for resolving that id to local rollout files, RPC requests, or any other backing store. | `use error`, `use in_memory`, `use live_thread`, `use local`, `use store`, `use types` |
| `src/live_thread.rs` | — | `struct LiveThread`, `struct LiveThreadInitGuard`, `fn new`, `fn as_ref`, `fn commit`, `fn discard`, `fn create`, `fn resume`, `fn append_items`, `fn persist`, `fn flush`, `fn shutdown`, `fn load_history`, `fn read_thread`, `fn update_memory_mode`, `fn update_metadata`, `fn local_rollout_path` |
| `src/local/archive_thread.rs` | — | — |
| `src/local/create_thread.rs` | — | — |
| `src/local/helpers.rs` | — | — |
| `src/local/list_threads.rs` | — | — |
| `src/local/live_writer.rs` | — | — |
| `src/local/mod.rs` | — | `struct LocalThreadStore`, `struct LocalThreadStoreConfig`, `fn from_config`, `fn new`, `fn state_db`, `fn read_thread_by_rollout_path`, `fn live_rollout_path` |
| `src/local/read_thread.rs` | — | — |
| `src/local/search_threads.rs` | — | — |
| `src/local/test_support.rs` | — | — |
| `src/local/unarchive_thread.rs` | — | — |
| `src/local/update_thread_metadata.rs` | — | — |
| `src/store.rs` | — | `trait ThreadStore` |
| `src/thread_metadata_sync.rs` | — | — |
| `src/types.rs` | — | `fn serialize`, `fn deserialize`, `struct ThreadPersistenceMetadata`, `struct CreateThreadParams`, `struct ResumeThreadParams`, `struct AppendThreadItemsParams`, `struct LoadThreadHistoryParams`, `struct StoredThreadHistory`, `struct ReadThreadParams`, `struct ReadThreadByRolloutPathParams`, `enum ThreadSortKey`, `enum SortDirection`, `struct ListThreadsParams`, `struct SearchThreadsParams`, `struct ThreadPage`, `struct StoredThreadSearchResult`, `struct ThreadSearchPage`, `enum StoredTurnItemsView`, `enum StoredTurnStatus`, `struct StoredTurnError`, `struct ListTurnsParams`, `struct StoredTurn`, `struct TurnPage`, `struct ListItemsParams`, `struct ItemPage` … (+8) |
