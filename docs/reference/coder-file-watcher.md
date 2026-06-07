# `coder-file-watcher`

> Crate `lib` — dossier `coder-rs/file-watcher`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Watches subscribed files or directories and routes coarse-grained change notifications to the subscribers that own matching watched paths.

## Fichiers (2)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/file_watcher_tests.rs` | _tests_ | — |
| `src/lib.rs` | Watches subscribed files or directories and routes coarse-grained change notifications to the subscribers that own matching watched paths. | `struct FileWatcherEvent`, `struct WatchPath`, `struct Receiver`, `fn recv`, `struct ThrottledWatchReceiver`, `fn new`, `struct DebouncedWatchReceiver`, `struct FileWatcherSubscriber`, `fn register_paths`, `struct WatchRegistration`, `struct FileWatcher`, `fn noop`, `fn add_subscriber` |
