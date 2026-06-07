# coder-agent-graph-store

Abstraction de stockage pour la topologie parent/enfant des agents multi-threads :
graphe orienté d'arêtes de spawn entre `ThreadId`, avec statut de cycle de vie
`Open` / `Closed`.

**Couche 7** — dépend de `coder-protocol`, `coder-state`.

> **Attention** : aucune crate du workspace ne consomme actuellement cette crate.
> Elle est en attente d'intégration.

## Concepts

- `ThreadSpawnEdgeStatus` — `Open` (enfant vivant) ou `Closed` (enfant terminé)
- `AgentGraphStore` — trait async : upsert d'arête, mise à jour de statut, liste enfants, liste descendants BFS
- `LocalAgentGraphStore` — implémentation SQLite via `coder-state::StateRuntime`

## Utilisation

```rust
let store = LocalAgentGraphStore::new(state_db);

// Enregistrer un spawn
store.upsert_thread_spawn_edge(parent_id, child_id, ThreadSpawnEdgeStatus::Open).await?;

// Fermer une arête
store.set_thread_spawn_edge_status(child_id, ThreadSpawnEdgeStatus::Closed).await?;

// Lister les enfants ouverts
let open = store.list_thread_spawn_children(parent_id, Some(ThreadSpawnEdgeStatus::Open)).await?;

// Tous les descendants BFS
let descendants = store.list_thread_spawn_descendants(root_id, None).await?;
```

Documentation détaillée : [`../docs/crates/coder-agent-graph-store.md`](../docs/crates/coder-agent-graph-store.md)
