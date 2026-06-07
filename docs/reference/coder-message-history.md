# `coder-message-history`

> Crate `lib` — dossier `coder-rs/message-history`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Persistence layer for the global, append-only *message history* file. The history is stored at `~/.ailiance_coder/history.jsonl` with **one JSON object per line** so that it can be efficiently appended to and parsed with standard JSON-Lines tooling. Each record has the following schema: ````text {"session_id":"<uuid>","ts":<unix_seconds>,"text":"<message>"} ```` To minimize the chance of interleaved writes when multiple processes are appending concurrently, callers should *prepare the full line* (record + trailing `\n`) and write it with a **single `write(2)` system call** while the file descriptor is opened with the `O_APPEND` flag. POSIX guarantees that writes up to `PIPE_BUF` bytes are atomic in that case.

## Fichiers (2)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | Persistence layer for the global, append-only *message history* file. The history is stored at `~/.ailiance_coder/history.jsonl` with **one JSON object per line** so that it can be efficiently appended to and parsed with standard JSON-Lines tooling. Each record has the following schema: ````text {"session_id":"<uuid>","ts":<unix_seconds>,"text":"<message>"} ```` To minimize the chance of interleaved writes when multiple processes are appending concurrently, callers should *prepare the full line* (record + trailing `\n`) and write it with a **single `write(2)` system call** while the file descriptor is opened with the `O_APPEND` flag. POSIX guarantees that writes up to `PIPE_BUF` bytes are atomic in that case. | `struct HistoryEntry`, `struct HistoryConfig`, `fn new`, `fn append_entry`, `fn history_metadata`, `fn lookup` |
| `src/tests.rs` | — | — |
