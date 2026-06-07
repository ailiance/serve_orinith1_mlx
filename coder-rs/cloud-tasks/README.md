# coder-cloud-tasks

Couche 27 — Commande `coder cloud` : TUI ratatui et CLI non interactive pour la
gestion des tâches cloud.

| | |
|---|---|
| **Crate** | `coder-cloud-tasks` |
| **Couche** | 27 (surface binaire) |
| **Type** | lib (réexporte `Cli`) |

## Rôle

Fournit le sous-commande `coder cloud` avec deux modes de fonctionnement :

- **TUI interactif** : interface ratatui complète (liste des tâches, diffvue,
  modal « best-of-N », création de tâche, progression en temps réel) pilotée
  par une boucle d'événements `tokio::select!`.
- **CLI non interactif** : sous-commandes `exec`, `status`, `list`, `diff`,
  `apply` utilisables en scripts ou en CI.

## Modules principaux

| Module | Rôle |
|--------|------|
| `lib.rs` | Boucle TUI + 5 fonctions `run_*_command` (CLI) |
| `app.rs` | `App` (état TUI), `AppEvent` (10 variantes), modals |
| `cli.rs` | Types clap : `Cli`, `Command`, `ExecCommand`, … |
| `env_detect.rs` | Détection automatique d'environnement via git origin |
| `ui.rs` | Fonctions ratatui `draw_*` |
| `scrollable_diff.rs` | `ScrollableDiff` avec soft-wrap unicode |
| `new_task.rs` | Page de création de tâche (`NewTaskPage`) |
| `util.rs` | Helpers : URL, log d'erreurs, headers ChatGPT |

## Dépendances notables

`ratatui`, `crossterm`, `tokio`, `coder-cloud-tasks-client` (backend dyn),
`coder-tui`, `coder-git-utils`, `coder-login`, `coder-model-provider`,
`unicode-width`, `chrono`, `clap`.

## Utilisation

```bash
coder cloud                         # Lance le TUI
coder cloud exec "ajouter un test"  # CLI non interactif
coder cloud status <task-id>
coder cloud list --limit 20
coder cloud diff <task-id>
coder cloud apply <task-id>
```

## Documentation détaillée

Voir [`docs/crates/coder-cloud-tasks.md`](../docs/crates/coder-cloud-tasks.md).
