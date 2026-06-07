# `coder-agent-graph-store`

> Crate `lib` — dossier `coder-rs/agent-graph-store`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Storage-neutral parent/child topology for thread-spawned agents.

## Fichiers (5)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/error.rs` | — | `type AgentGraphStoreResult`, `enum AgentGraphStoreError` |
| `src/lib.rs` | Storage-neutral parent/child topology for thread-spawned agents. | `use error`, `use local`, `use store`, `use types` |
| `src/local.rs` | — | `struct LocalAgentGraphStore`, `fn new` |
| `src/store.rs` | — | `trait AgentGraphStore` |
| `src/types.rs` | — | `enum ThreadSpawnEdgeStatus` |
