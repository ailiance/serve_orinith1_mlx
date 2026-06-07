# coder-tui

> Interface terminal (TUI) de Coder, bâtie sur **ratatui** + **crossterm** :
> boucle d'événements input→update→draw, composition de la saisie, historique
> de chat scrollable, streaming incrémental des réponses, navigation (popups,
> modales, onboarding, resume picker). Dialogue avec le runtime de l'agent
> **exclusivement** via un app-server (`coder-app-server-protocol`).

- **Couche** : 26 · **Type** : lib (`coder_tui`) + 2 bin (`coder-tui`, `md-events`)
- **Taille** : ~327 fichiers `.rs`, ~202 000 LOC (2ᵉ plus grosse crate du workspace)
- **Dépend de** (interne, principales) : `coder-app-server-client`,
  `coder-app-server-protocol`, `coder-config`, `coder-protocol`, `coder-login`,
  `coder-rollout`, `coder-state`, `coder-otel`, `coder-file-search`,
  `coder-feedback`, `coder-connectors`, `coder-core-plugins`,
  `coder-core-skills`, `coder-models-manager`, `coder-model-provider(-info)`,
  `coder-realtime-webrtc`, `coder-sandboxing`, `coder-shell-command`,
  `coder-terminal-detection`, `coder-cloud-config`, `coder-features`,
  `coder-arg0`, `coder-install-context`, `coder-windows-sandbox`,
  `coder-exec-server` (+ nombreux `coder-utils-*`)
- **Dépend de** (externe, notables) : `ratatui`, `crossterm`, `tokio`,
  `syntect` + `two-face`, `pulldown-cmark`, `image`, `arboard`, `textwrap`,
  `color-eyre`, `webbrowser`, `cpal` (audio hors Linux)
- **Utilisée par** : `coder-cli` (lance via `run_main`), `coder-cloud-tasks`

📖 Documentation détaillée : [docs/crates/coder-tui.md](../docs/crates/coder-tui.md)

---

`coder-tui` est le **front-end terminal** de Coder. Elle n'exécute aucune
logique d'agent : tout passe par un app-server (process séparé ou in-process)
hébergeant le runtime `coder-core`. La TUI capture l'entrée, compose la saisie,
affiche l'historique de chat (cellules `HistoryCell`), streame les réponses du
modèle dans le scrollback terminal, et gère les approbations et écrans annexes.

## Point d'entrée

```rust
// coder-cli appelle :
coder_tui::run_main(cli, arg0_paths, loader_overrides, explicit_remote_endpoint)
```

La boucle principale est `App::run`, un `tokio::select!` sur trois flux :
le bus interne `AppEvent`, les événements terminal `TuiEvent` (crossterm), et
les événements serveur `AppServerEvent`. Voir la documentation détaillée pour
la carte des sous-systèmes et les diagrammes de la boucle d'événements et d'un
échange chat.
