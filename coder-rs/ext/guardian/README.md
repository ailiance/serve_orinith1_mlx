# coder-guardian

Extension du cycle de vie des threads pour l'agent guardian. Implémente
`ThreadLifecycleContributor` : au démarrage de chaque thread d'agent, capture
l'identifiant du thread parent et le stocke dans le `ThreadStore` sous forme
de `GuardianThreadContext`. Fournit également `spawn_subagent` qui délègue au
`AgentSpawner` fourni par le host (`coder-app-server`).

La fonction `install(registry, spawner)` enregistre l'extension dans le
registre d'extensions du framework.

Documentation détaillée : [`docs/crates/coder-guardian.md`](../../docs/crates/coder-guardian.md)
