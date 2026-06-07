# coder-goal-extension

Extension de couche 15 qui implémente les **goals persistants** pour les threads de l'agent Coder.

Un goal est un objectif attaché à un `ThreadId`, optionnellement assorti d'un budget de tokens.
Cette crate enregistre les contributors `coder-extension-api` (cycle de vie thread/tour, tokens,
outils, config) et expose :

- **Trois outils agent** : `get_goal`, `create_goal`, `update_goal`
- **`GoalService`** : API async pour les mutations externes (app-server, UI)
- **Comptabilité** de tokens et de temps réel, sérialisée par un `Semaphore`
- **Steering** automatique injecté en cas de dépassement de budget ou de reprise idle

> **Note** : cette crate n'est pas encore câblée dans le binaire principal
> (`install_with_backend` non appelé dans `src/main.rs`).

Documentation détaillée : [`docs/crates/coder-goal-extension.md`](../../docs/crates/coder-goal-extension.md)
