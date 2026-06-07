# coder-state

> Couche de persistance locale de l'agent : état des threads, journaux,
> objectifs, mémoires et jobs d'agent, stockés dans quatre bases SQLite WAL
> dédiées (`state_5`, `logs_2`, `goals_1`, `memories_1`).

- **Couche** : 6 · **Type** : lib + bin (`logs_client`)
- **Dépend de** (interne) : `coder-protocol` (runtime), `coder-git-utils` (dev)
- **Utilisée par** : `coder-agent-graph-store`, `coder-app-server`, `coder-app-server-transport`, `coder-cli`, `coder-core`, `coder-goal-extension`, `coder-memories-write`, `coder-rollout`, `coder-thread-store`, `coder-tui`

Documentation détaillée : [docs/crates/coder-state.md](../docs/crates/coder-state.md)
