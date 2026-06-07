# coder-tui

> Interface terminal (TUI) de Coder, bâtie sur **ratatui** + **crossterm**.
> Pilote le rendu plein-écran, la boucle d'événements input→update→draw,
> la composition de la saisie, l'historique de chat scrollable, le streaming
> incrémental des réponses du modèle, et toute la navigation (popups, modales,
> écrans d'onboarding, resume picker). Elle dialogue avec le runtime de l'agent
> **exclusivement** via un app-server (local ou distant) parlant le protocole
> `coder-app-server-protocol`. C'est la deuxième crate la plus volumineuse du
> workspace : **327 fichiers `.rs`, ~202 000 LOC** sous `src/`.

| | |
|---|---|
| **Couche** | 26 |
| **Type** | lib (`coder_tui`) + 2 bin (`coder-tui`, `md-events`) |
| **Édition / version** | workspace |
| **Crate name (Rust)** | `coder_tui` |
| **Doctests** | désactivés (`doctest = false`) |

> **Note de cadrage.** Vu la taille (~202 k LOC, certains fichiers > 11 000
> lignes), ce document est une **carte d'architecture de référence**, pas un
> inventaire exhaustif par symbole. Il décrit les grands sous-systèmes, leurs
> **types publics/structurants** et leurs **points d'entrée**, et résume le
> reste en narratif. L'exhaustivité par-symbole est explicitement hors de
> portée à cette échelle. Tout symbole cité existe (vérifié par grep dans
> `src/`).

---

## 1. Rôle et responsabilité

`coder-tui` est le **front-end terminal** de Coder. Il rend une interface
plein-écran interactive et inline (viewport ratatui) qui :

- **Capture l'entrée terminal** (clavier, paste collé, focus, redimensionnement)
  via crossterm en `event-stream`, la normalise, et la traduit en
  [`TuiEvent`] puis en actions applicatives ([`AppEvent`]).
- **Compose la saisie utilisateur** : zone de texte multi-lignes
  ([`ChatComposer`], [`TextArea`]), popups de complétion (slash-commands,
  fichiers `@mentions`, skills), historique de composer, paste-burst,
  éditeur externe.
- **Affiche l'historique de chat** : un transcript scrollable de cellules
  ([`HistoryCell`]) — messages utilisateur/agent, raisonnement, sorties exec,
  diffs/patches, appels MCP, plans, notices, en-tête de session.
- **Streame les réponses du modèle** ligne à ligne ([`StreamController`],
  [`StreamState`]) avec animation de cadence et insertion incrémentale dans
  le scrollback terminal ([`insert_history_lines`]).
- **Gère les approbations** (exec, patch, réseau, MCP elicitation) via des
  overlays/modales empilées dans le [`BottomPane`].
- **Rend du markdown riche** ([`render_markdown_text`]), des diffs colorés
  (coloration syntaxique via `syntect`/`two-face`), des tableaux, des liens
  hypertextes terminaux (OSC 8), et des compagnons « pets ».
- **Orchestre les écrans annexes** : onboarding (auth ChatGPT, clés API, trust
  directory), resume picker (reprise de sessions), overlays pager (transcript
  `Ctrl+T`, diff statique), keymap setup, theme picker.
- **Parle à l'agent via un app-server** ([`AppServerSession`]) : démarrage de
  threads, soumission de tours, réception des notifications/événements serveur,
  arrêt propre.

**Ce que la crate ne fait PAS** :

- Elle n'exécute **aucune logique d'agent** : pas de boucle de conversation,
  pas de dispatch d'outils, pas de sandbox. Tout cela vit dans `coder-core`,
  derrière l'app-server. La TUI est un **client**.
- Elle ne définit pas le protocole (`coder-app-server-protocol`) ni la config
  brute (`coder-config`).
- Pas d'écriture directe sur stdout/stderr en dehors du backend ratatui :
  `lib.rs` active `#![deny(clippy::print_stdout, clippy::print_stderr)]`
  (les rares `eprintln!`/`println!` au tout début/fin de process sont
  `#[allow]` ciblés).

## 2. Position architecturale

### Dépendances internes principales (cf. `Cargo.toml`)

`coder-app-server-client` (transport vers l'app-server, [`AppServerEvent`]),
`coder-app-server-protocol` (notifications/items serveur, `ThreadItem`,
`ServerNotification`), `coder-cli` (en dev-dependency, pour le binaire de
test), `coder-config` (Config), `coder-login` (auth/onboarding),
`coder-protocol` (types partagés `Op`/events), `coder-rollout` (lecture des
sessions pour le resume picker), `coder-state` (`StateDbHandle`),
`coder-otel` (télémétrie de session), `coder-message-history`,
`coder-file-search` ([`FileSearchManager`]), `coder-feedback`,
`coder-connectors`, `coder-core-plugins` / `coder-core-skills` / `coder-plugin`,
`coder-models-manager` / `coder-model-provider(-info)`,
`coder-realtime-webrtc` (mode voix temps-réel), `coder-sandboxing`,
`coder-shell-command`, `coder-terminal-detection`, `coder-cloud-config`,
`coder-features`, `coder-arg0`, `coder-install-context`,
`coder-windows-sandbox`, `coder-exec-server`, et de nombreux `coder-utils-*`
(absolute-path, cli, elapsed, fuzzy-match, home-dir, oss, path, plugins,
sandbox-summary, sleep-inhibitor, string), `coder-ansi-escape`,
`coder-git-utils`.

> Note : `coder-core` n'est **pas** une dépendance directe. La TUI l'atteint
> **indirectement** via `coder-app-server-client`, qui pilote un app-server
> (process séparé ou in-process) hébergeant le runtime `coder-core`.

### Dépendances externes notables

`ratatui` (features `scrolling-regions`, `unstable-backend-writer`,
`unstable-rendered-line-info`, `unstable-widget-ref`), `ratatui-macros`,
`crossterm` (features `bracketed-paste`, `event-stream`), `tokio`
(rt-multi-thread, process, signal, time, io-std), `tokio-stream`, `tokio-util`,
`syntect` + `two-face` (coloration syntaxique des diffs), `pulldown-cmark`
(parsing markdown), `image` (jpeg/png/gif/webp pour les pets et images
collées), `arboard` (presse-papier, hors Android), `textwrap` /
`unicode-segmentation` / `unicode-width` (wrapping prose), `diffy` (diffs),
`color-eyre` (rapports d'erreur/panic), `webbrowser` (ouverture de liens),
`supports-color` (capacités terminal ; `terminal_palette` est un module *interne*, pas une crate), `cpal` (audio,
non-Linux), `clap` (CLI). Spécifiques Windows : `windows-sys`, `which`,
`winsplit`.

### Crates dépendantes (consommateurs)

`coder-cli` (lance la TUI via [`run_main`]) et `coder-cloud-tasks` (réutilise
des widgets/écrans).

## 3. Structure interne (modules de premier niveau)

`lib.rs` (~3 000 lignes) déclare ~120 modules et réexporte l'API publique. Le
tableau regroupe par sous-système ; la quasi-totalité des modules sont privés
ou `pub(crate)` (la TUI expose une **surface publique minuscule**, cf. §4.0).

| Module(s) | Visibilité | Responsabilité |
|-----------|-----------|----------------|
| `app` (`app.rs` + dir `app/` ~25 sous-mods) | `pub(crate)` (réexporte `AppExitInfo`, `ExitReason`) | **Gestionnaire d'état principal et boucle d'événements.** [`App`] détient l'état global, [`App::run`] est la boucle `tokio::select!`, `app/event_dispatch.rs` route les [`AppEvent`], `app/app_server_events.rs` traite les notifications serveur, `app/thread_*` gère le multi-thread (subagents, routing). |
| `app_event`, `app_event_sender` | `pub(crate)` | [`AppEvent`] (≈168 variantes — bus interne) et [`AppEventSender`] (façade typée d'émission). |
| `app_command` | `pub(crate)` | [`AppCommand`] : opérations agent normalisées (interruption, compaction, review…) envoyées via `AppEvent::CoderOp`. |
| `app_server_session` | `pub(crate)` | [`AppServerSession`] : **pont vers l'app-server** (bootstrap, threads, `next_event`, shutdown). 2 539 lignes. |
| `app_server_approval_conversions`, `approval_events`, `auto_review_denials` | `pub(crate)` | Conversion des requêtes d'approbation protocole ⇄ UI. |
| `app_backtrack` | `pub(crate)` | État de backtracking Esc (rollback de tours dans le transcript). |
| `chatwidget` (`chatwidget.rs` 2 045 l + dir `chatwidget/` ~55 sous-mods) | `pub(crate)` | **Widget central de la conversation.** [`ChatWidget`] orchestre transcript + bottom pane + streaming + statut. Sous-mods : `streaming`, `turn_lifecycle`, `tool_lifecycle`, `protocol`, `replay`, `rendering`, `permissions_menu`, `plugins`, `skills`, `goal_*`, `realtime`, etc. |
| `bottom_pane` (dir, ~40 fichiers) | `pub(crate)` | **Zone de saisie + pile de vues.** [`BottomPane`], trait [`BottomPaneView`], [`ChatComposer`], [`TextArea`], popups (commandes, fichiers, skills), overlays d'approbation, élicitation MCP, footer, status-line. |
| `history_cell` (dir, ~16 fichiers) | `pub(crate)` | **Cellules de l'historique de chat.** Trait [`HistoryCell`] + ~30 implémentations concrètes (messages, raisonnement, exec, patches, plans, MCP, notices, en-tête). |
| `exec_cell` (dir) | `pub(crate)` | Modèle + rendu des cellules d'exécution de commandes (live + finalisées). |
| `streaming` (dir) | `pub(crate)` | **Streaming des réponses.** [`StreamController`], [`StreamState`], chunking, cadence (`commit_tick`), holdback de tableaux. |
| `render` (dir) | `pub(crate)` | Primitives de rendu : trait [`Renderable`], `Insets`/`RectExt`, coloration, utilitaires de lignes. |
| `markdown`, `markdown_render` (+ tests, +`markdown_render/`), `table_detect` | `pub`/`pub(crate)` | Rendu markdown → `ratatui::Text` ([`render_markdown_text`], `append_markdown`), détection/rendu de tableaux. 2 770 lignes pour `markdown_render.rs`. |
| `diff_render`, `diff_model`, `get_git_diff` | `pub(crate)` | Rendu de diffs colorés (syntect), résumés de patch, récupération du diff git. |
| `pager_overlay`, `transcript_reflow` | `pub(crate)` | Overlays plein-écran : [`Overlay`] (transcript `Ctrl+T`, diff statique), [`TranscriptOverlay`], [`StaticOverlay`], reflow du transcript au resize. |
| `keymap`, `keymap_setup` (+ dir) | `pub(crate)` | **Keymap runtime configurable.** [`RuntimeKeymap`] et sous-keymaps ([`ChatKeymap`], `EditorKeymap`, `VimNormalKeymap`, `PagerKeymap`…), UI de configuration (capture, picker, debug). `keymap.rs` = 2 840 lignes. |
| `slash_command` | `pub(crate)` | [`SlashCommand`] (énumération des commandes `/…`) + métadonnées (disponibilité, args inline). |
| `mention_codec`, `file_search`, `clipboard_paste`, `clipboard_copy` | `pub(crate)` | `@mentions`, recherche de fichiers, collage/copie (texte + images). |
| `onboarding` (dir) | `pub(crate)` | Écrans de première utilisation : auth ChatGPT, saisie clé API, trust directory, welcome. |
| `resume_picker` (+ dir, 6 338 l) | `pub` (`run_resume_picker_*`) | **Sélecteur de reprise de session** (liste/recherche/tri des rollouts, aperçu transcript). |
| `cwd_prompt`, `additional_dirs`, `workspace_command`, `oss_selection`, `collaboration_modes`, `theme_picker`, `model_migration`, `model_catalog` | `pub(crate)` | Modales/écrans de configuration runtime (cwd, dossiers, provider OSS, thème, migration de modèle). |
| `tui` (`tui.rs` + dir) | `pub(crate)` (réexporte `Terminal`) | **Abstraction terminal/boucle bas-niveau.** [`Tui`] (cycle de vie terminal, alt-screen, notifications desktop), [`TuiEvent`], `EventBroker`/`TuiEventStream`, `FrameRequester` (cadence de frames), `frame_rate_limiter`, `job_control` (suspend/resume Unix), `keyboard_modes`, `terminal_stderr`. |
| `custom_terminal`, `insert_history`, `live_wrap`, `wrapping`, `transcript_reflow`, `resize_reflow_cap`, `line_truncation`, `width`, `text_formatting` | `pub`/`pub(crate)` | **Moteur d'insertion scrollback & wrapping.** `CustomTerminal` (backend ratatui custom inline), `insert_history_lines`, `RowBuilder`, algorithmes de wrapping Unicode. `wrapping.rs` = 56 k octets. |
| `status` (dir), `status_indicator_widget`, `token_usage`, `goal_display`, `branch_summary` | `pub`/`pub(crate)` | Affichage de statut (`/status`, rate-limits, compte, connexion distante), indicateur d'activité, usage de tokens, statut de goal. |
| `terminal_palette`, `terminal_probe`, `terminal_detection` (via dep), `terminal_hyperlinks`, `terminal_title`, `color`, `style`, `shimmer`, `ascii_animation`, `motion`, `frames`, `key_hint`, `tooltips` | `pub(crate)` | Détection de capacités terminal, palette, liens OSC 8, titre OSC, styles, animations (shimmer/ascii), indices de touches, tooltips. |
| `pets` (dir) | `pub(crate)` | Compagnons animés « pets » (catalogue, frames, protocole image kitty/sixel, picker, preview). |
| `voice`, `audio_device` | `pub(crate)` (cfg) | Mode voix temps-réel (capture audio via `cpal`, hors Linux ; stub sinon). |
| `notifications` (dir) | `pub(crate)` | Notifications terminal (BEL, OSC 9) et desktop. |
| `ide_context` (+ dir), `hooks_rpc` | `pub(crate)` | Contexte IDE (IPC, named pipe Windows), RPC hooks. |
| `update_prompt`, `update_action`, `updates`, `update_versions`, `npm_registry` | `pub`/`pub(crate)` | Détection/proposition de mise à jour. |
| `external_agent_config_migration(_startup)`, `permission_compat`, `config_update`, `debug_config` | `pub(crate)` | Migrations de config et compat permissions. `debug_config.rs` = 39 k. |
| `session_archive_commands`, `session_resume`, `session_log`, `session_state`, `local_chatgpt_auth`, `startup_*`, `startup_error` | `pub`/`pub(crate)` | Cycle de vie session (archive, resume, log, démarrage, erreurs). |
| `public_widgets`, `selection_list`, `cli`, `version`, `ui_consts`, `service_tier_resolution`, `skills_helpers`, `git_action_directives`, `multi_agents`, `external_editor`, `exec_command` | mixte | Widgets publics réutilisables, CLI args ([`Cli`]), constantes, helpers transverses. |
| `test_backend`, `test_support` | `pub(crate)` | Helpers de test (backend vt100, fixtures). |
| `bin/md-events.rs` | bin | Outil de debug : rejoue des events markdown. |

## 4. Inventaire ciblé (API publique structurante)

> Cet inventaire se concentre sur les **types structurants** (façade publique,
> état principal, traits centraux, points d'entrée des grands sous-systèmes) et
> les abstractions internes (`pub(crate)`) qui charpentent la TUI.
> **L'exhaustivité par-symbole sur ~202 k LOC est hors de portée.** Tout
> symbole cité existe (vérifié par grep dans `src/`).

### 4.0 Surface publique réelle (`pub use` de `lib.rs`)

La TUI est consommée presque uniquement via une poignée de symboles :

| Symbole public | Source | Rôle |
|---------|--------|------|
| `async fn run_main(cli, arg0_paths, loader_overrides, explicit_remote_endpoint) -> io::Result<AppExitInfo>` | `lib.rs` | **Point d'entrée unique** de l'application TUI. |
| `struct Cli` | `cli` | Arguments CLI de la TUI (flatten dans le binaire). |
| `struct AppExitInfo`, `enum ExitReason` | `app` | Bilan de sortie (token usage, thread id/name, update action, raison). |
| `enum LoginStatus` | `lib.rs` | État d'authentification au démarrage. |
| `fn resolve_remote_addr(addr) -> Result<RemoteAppServerEndpoint>`, `fn remote_addr_supports_auth_token(endpoint) -> bool` | `lib.rs` | Résolution d'un endpoint app-server distant. |
| `RemoteAppServerEndpoint` | réexport `coder-app-server-client` | Endpoint distant. |
| `fn render_markdown_text(input) -> Text<'static>` | `markdown_render` | Rendu markdown réutilisable. |
| `fn insert_history_lines(...)`, `struct RowBuilder` | `insert_history`/`live_wrap` | Insertion scrollback réutilisable. |
| `struct Terminal` | `custom_terminal` | Terminal ratatui custom. |
| `struct ComposerInput`, `enum ComposerAction` | `public_widgets::composer_input` | Widget de saisie réutilisable. |
| `struct TokenUsage` | `token_usage` | Agrégat d'usage tokens. |
| `struct UpdateAction`, `fn get_update_action(...)` | `update_action` | Action de mise à jour. |
| `SessionArchiveAction`, `SessionArchiveCommandOptions`, `fn run_session_archive_command(...)` | `session_archive_commands` | Commande d'archivage de session. |
| `LocalStateDbStartupError` | `startup_error` | Erreur de démarrage de la state DB. |

### 4.1 Boucle d'événements & terminal (`tui/`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Tui` | `pub` | Cycle de vie terminal : `FrameRequester`, `EventBroker`, `Terminal`, alt-screen, notifications desktop, focus, Zellij/suspend. Méthodes : `new(...)`, `init()`, `event_stream()`, `frame_requester()`, `enter_alt_screen()`/`leave_alt_screen()`, `set_alt_screen_enabled(...)`, `pause_events()`, `with_restored(...)`, `notify(...)`, `insert_history_hyperlink_lines_with_wrap_policy(...)`. |
| `enum TuiEvent` | `pub` | Événement terminal normalisé : `Key(KeyEvent)`, `Paste(String)`, `Draw`, `Resize`. |
| `struct InitializedTerminal` | `pub(crate)` | Terminal + drapeau `enhanced_keys_supported` + guard stderr (résultat de `tui::init()`). |
| `fn init() -> Result<InitializedTerminal>` | `pub(crate)` | Initialise le terminal (raw mode, alt-scroll, keyboard enhancement). |
| `struct EventBroker<S = CrosstermEventSource>`, `struct TuiEventStream<S>` | `pub`/interne | Mutualise la source crossterm entre consommateurs ; mappe les events crossterm en [`TuiEvent`] ; `pause_events`/`resume` via état `Paused`/`Start`/`Running`. |
| `struct FrameRequester` | `pub(crate)` | Demande de repaint coalescée : `schedule_frame()`, `schedule_frame_in(delay)`. `FrameScheduler` limite à ~120 fps. |
| `struct CustomTerminal` (alias `Terminal`) | `pub` | Backend ratatui inline custom : insertion scrollback + viewport. |
| `fn insert_history_lines(...)`, `insert_history_lines_with_wrap_policy(...)`, `..._with_mode_and_wrap_policy(...)` | `pub`/`pub(crate)` | Pousse des lignes (avec hyperliens OSC 8) dans le scrollback terminal au-dessus du viewport. |

### 4.2 Gestionnaire d'état principal & bus d'événements (`app`, `app_event`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct App` | `pub(crate)` | **État global de l'application** : `chat_widget: ChatWidget`, `config`, `app_event_tx`, `file_search`, `transcript_cells: Vec<Arc<dyn HistoryCell>>`, `overlay: Option<Overlay>`, `keymap`, `backtrack`, `state_db`, `feedback`, `environment_manager`, `app_server_target`, latches de warning partagés (Arc), buffers de replay d'historique initial. |
| `App::run(tui, app_server, config, …) -> Result<AppExitInfo>` | `pub` (assoc.) | **Boucle d'événements principale** : bootstrap app-server, crée le `ChatWidget`, puis `tokio::select!` entre `app_event_rx.recv()` et `tui_events.next()`. |
| `App::handle_event(tui, app_server, event) -> AppRunControl` | `pub(super)` (dans `app/event_dispatch.rs`) | **Dispatcher des [`AppEvent`]** (match sur ≈168 variantes → mutations d'état + redraw). |
| `App::handle_tui_event(tui, app_server, event) -> ...` | `pub(crate)` | Traite un [`TuiEvent`] (clé → keymap, paste → composer, Draw/Resize → rendu). |
| `App::handle_app_server_event(...)`, `handle_server_notification_event(...)`, `handle_server_request_event(...)` | `pub(super)` (dans `app/app_server_events.rs`) | Traite les [`AppServerEvent`] (notifications + requêtes serveur → cellules d'historique, approbations, statut). |
| `enum AppRunControl` | `pub(crate)` | `Continue` / `Exit(ExitReason)` (contrôle de la boucle). |
| `enum AppEvent` | `pub(crate)` | **Bus d'événements interne** (≈168 variantes) : `SubmitThreadOp`, `CoderOp(AppCommand)`, `InsertHistoryCell`, `StartFileSearch`, `OpenResumePicker`, `NewSession`, `Exit(ExitMode)`, `RefreshRateLimits`, `SelectAgentThread`, etc. |
| `struct AppEventSender` | `pub(crate)` | Façade typée d'émission : `send(event)`, `interrupt()`, `compact()`, `review(target)`, `exec_approval(...)`, `patch_approval(...)`, `resolve_elicitation(...)`, `user_input_answer(...)`. |
| `enum AppCommand` | `pub(crate)` | Opérations agent normalisées (envoyées via `AppEvent::CoderOp`). |
| `enum ExitMode`, `enum FeedbackCategory`, `struct PermissionProfileSelection` | `pub(crate)` | Types auxiliaires du bus. |
| `struct AppExitInfo`, `enum ExitReason` | `pub` | Bilan de sortie (cf. §4.0). |

### 4.3 Pont app-server (`app_server_session`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct AppServerSession` | `pub(crate)` | **Client de l'app-server.** Encapsule `AppServerClient`. Méthodes : `new(client, thread_params_mode)`, `bootstrap(&config) -> Result<AppServerBootstrap>`, `next_event() -> Option<AppServerEvent>`, `request_handle() -> AppServerRequestHandle`, `server_version()`, `shutdown()`, `with_remote_cwd_override(...)`. |
| `struct AppServerBootstrap` | `pub(crate)` | Résultat du bootstrap : modèle par défaut, modèles disponibles, mode auth, plan type, audience feedback, etc. |
| `enum ThreadParamsMode` | `pub(crate)` | Mode de paramétrage des threads (local vs distant). |
| `struct AppServerStartedThread` | `pub(crate)` | Thread démarré côté serveur. |
| `enum TurnPermissionsOverride` | `pub(crate)` | Override de permissions pour un tour. |
| `AppServerEvent` | réexport `coder-app-server-client` | Événement serveur (notification ou requête). |

### 4.4 Widget de conversation (`chatwidget`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ChatWidget` | `pub(crate)` | **Cœur de l'écran de chat** (~80 champs) : `bottom_pane: BottomPane`, `transcript: TranscriptState`, `stream_controller: Option<StreamController>`, `config`, `model_catalog`, `session_header`, `turn_lifecycle`, `status_state`, `review`, `interrupts: InterruptManager`, état MCP startup, connectors, plugins, skills, pets, rate-limits, goal status, realtime, status-line/title caches. |
| `struct ChatWidgetInit` | `pub(crate)` | Paramètres de construction (config, frame_requester, app_event_tx, workspace_command_runner, message initial). |
| `enum ExternalEditorState`, `enum InterruptedTurnNoticeMode`, `enum ReplayKind`, `enum TurnAbortReason`, `struct ActiveCellTranscriptKey` | `pub(crate)` | États auxiliaires (éditeur externe, notice de tour interrompu, type de replay, raison d'abort). |
| `struct TranscriptState` | `pub(super)` | État du transcript (cellules vivantes, clé de cellule active). |
| `ChatWidget::on_terminal_resize(width)`, `on_diff_complete()`, `handle_history_entry_response(...)`, `on_plugin_mentions_loaded(...)` | `pub(crate)` | Points d'entrée d'événements externes. |
| `fn create_initial_user_message(...)`, `fn create_initial_user_message_for_…` | `pub(crate)` | Construction du message utilisateur initial. |

**Sous-modules notables** (`chatwidget/`) : `streaming` (intégration
`StreamController`), `turn_lifecycle` / `turn_runtime` (cycle d'un tour),
`tool_lifecycle` / `tool_requests` (cellules d'outils), `protocol` /
`protocol_requests` (traduction protocole), `replay` (rejeu d'historique au
resume/fork), `rendering` (layout transcript + bottom pane), `permissions_menu`
/ `permission_popups` / `windows_sandbox_prompts` (approbations), `plugins` /
`skills` / `connectors` (intégrations), `goal_menu` / `goal_status` /
`goal_validation` (goals), `realtime` (voix), `slash_dispatch` (commandes `/`),
`input_*` (flux de saisie/queue/restore/submission).

### 4.5 Zone de saisie & vues empilées (`bottom_pane`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct BottomPane` | `pub(crate)` | **Zone basse de l'écran** : `composer: ChatComposer`, `view_stack: Vec<Box<dyn BottomPaneView>>` (modales/popups), `status: Option<StatusIndicatorWidget>`, `unified_exec_footer`, `pending_input_preview`, `pending_thread_approvals`, keymap, contexte (% fenêtre). |
| `struct BottomPaneParams` | `pub(crate)` | Paramètres de construction du `BottomPane`. |
| `trait BottomPaneView: Renderable` | `pub(crate)` | **Contrat d'une vue empilable** : `handle_key_event(...)`, `is_complete()`, `completion()`, `on_ctrl_c() -> CancellationEvent`, `view_id()`, `selected_index()`, `active_tab_id()`. ~17 implémentations (vues/popups). |
| `enum CancellationEvent` | `pub(crate)` | Résultat d'un `Ctrl+C` sur une vue (consommé / propagé). |
| `struct ChatComposer` | `pub(crate)` | **Éditeur de saisie multi-lignes** : zone de texte + popups de complétion (slash, fichiers, skills), historique de composer, paste-burst, hint de touches. |
| `struct ChatComposerConfig`, `enum InputResult` | `pub(crate)`/`pub` | Config du composer ; résultat de soumission (texte, images, commande…). |
| `struct TextArea` | `pub(crate)` | Buffer de texte éditable (gestion curseur, sélection, vim modes, wrapping). 3 900 lignes. |
| Vues/popups concrets | `pub(crate)` | `ApprovalOverlay`, `ListSelectionView`, `CommandPopup`, `FileSearchPopup`, `SkillPopup`, `McpServerElicitation`, `FeedbackView`, `CustomPromptView`, `HooksBrowserView`, `MemoriesSettingsView`, `MultiSelectPicker`, `AppLinkView`, `ExperimentalFeaturesView`, `SkillsToggleView`, `StatusLineSetup`, `TitleSetup`, `RequestUserInput`, `PendingThreadApprovals`, etc. |

### 4.6 Historique de chat & rendu (`history_cell`, `render`, `streaming`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `trait HistoryCell: Debug + Send + Sync + Any` | `pub(crate)` | **Contrat d'une cellule d'historique** : `display_lines(width)`, `raw_lines()`, `display_hyperlink_lines(width)`, `transcript_lines(width)`, `desired_height(width)`, `desired_transcript_height(width)`, variantes `*_for_mode(HistoryRenderMode)`. |
| `enum HistoryRenderMode` | `pub(crate)` | `Rich` (avec styles/hyperliens) vs `Raw` (texte copiable pour scrollback brut). |
| Cellules concrètes (~30) | `pub(crate)` | `UserHistoryCell`, `AgentMessageCell`, `AgentMarkdownCell`, `StreamingAgentTailCell`, `ReasoningSummaryCell`, `ExecCell` (via `exec_cell/`), `PatchHistoryCell`, `McpToolCallCell`, `McpInventoryLoadingCell`, `WebSearchCell`, `ProposedPlanCell` / `PlanUpdateCell` / `StreamingPlanTailCell`, `SessionHeaderHistoryCell`, `HookCell`, `RequestUserInputResultCell`, `UnifiedExecInteractionCell`, `UpdateAvailableHistoryCell`, `DeprecationNoticeCell`, `CyberPolicyNoticeCell`, `PlainHistoryCell`, `CompositeHistoryCell`, `PrefixedWrappedHistoryCell`, `WebHyperlinkHistoryCell`, `TooltipHistoryCell`. |
| `trait Renderable` | `pub` | **Primitive de rendu de base** : `render(area, buf)`, `desired_height(width)`, `cursor_pos(area)`, `cursor_style(area)`. `RenderableItem<'a>` (Owned/Borrowed). |
| `struct StreamController` | `pub(crate)` | **Contrôleur de streaming** : `new(width, cwd, render_mode)`, `push(delta) -> bool`, `tick()`, `finalize() -> (Option<Box<dyn HistoryCell>>, Option<String>)`. Encapsule `StreamCore` (gestion du préfixe stable, file de lignes, cadence). |
| `struct StreamState` | `pub(crate)` | File de lignes prêtes : `step()`, `drain_n(max)`, `enqueue(lines)`, `is_idle()`, `oldest_queued_age(now)`. |

### 4.7 Markdown, diffs, overlays, keymap

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `fn render_markdown_text(input) -> Text<'static>` | `pub` | Rend du markdown brut en `ratatui::Text`. Variantes `_with_width`, `_with_width_and_cwd`, `_lines_*`. |
| `fn append_markdown(...)`, `append_markdown_agent(...)`, `render_markdown_agent_with_links_and_cwd(...)` | `pub(crate)` | Rendu markdown contextualisé (liens fichiers relatifs au cwd). |
| `fn create_diff_summary(...)`, `display_path_for(...)`, `calculate_add_remove_from_diff(...)`, `push_wrapped_diff_line_with_syntax_and_style_context(...)` | `pub(crate)` | Rendu de diffs colorés (syntect/two-face), résumés add/remove, wrapping. |
| `enum Overlay` | `pub(crate)` | Overlay plein-écran actif (transcript ou statique). |
| `struct TranscriptOverlay`, `struct StaticOverlay` | `pub(crate)` | Pager du transcript complet (`Ctrl+T`) et pager statique (diff). |
| `struct RuntimeKeymap` | `pub(crate)` | **Keymap runtime résolu** : `app: AppKeymap`, `chat: ChatKeymap`, `composer`, `editor`, `vim_*`, `pager`, `list`, `approval`. Construit depuis la config. |
| `struct ChatKeymap`, `ComposerKeymap`, `EditorKeymap`, `VimNormalKeymap`, `PagerKeymap`, `ApprovalKeymap`, … | `pub(crate)` | Sous-keymaps par surface. |
| `enum SlashCommand` | `pub(crate)` | Commandes `/…` + `description()`, `command()`, `supports_inline_args()`, `available_during_task()`, `built_in_slash_commands()`. |

### 4.8 Écrans annexes & entrée applicative

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `fn run_resume_picker_with_app_server(...)`, `run_resume_picker_from_existing_session_with_app_server(...)` | `pub`/`async` | Lance le sélecteur de reprise de session. |
| `enum SessionPickerAction`, `enum SessionPickerLaunchContext` | `pub` | Résultat/contexte du resume picker. |
| `onboarding` (auth, keys, trust_directory, welcome) | `pub(crate)` | Écrans de première utilisation. |
| `enum LoginStatus` | `pub` | État d'auth au démarrage (drive l'onboarding). |
| `struct FileSearchManager` | réexport / `pub(crate)` | Recherche de fichiers asynchrone pour `@mentions`. |
| `status::{StatusAccountDisplay, StatusHistoryHandle, RateLimitSnapshotDisplay, …}` | `pub(crate)` | Formatage du `/status`, rate-limits, compte, connexion distante. |

## 5. Diagramme — carte des sous-systèmes

```mermaid
graph TD
    subgraph entry["Entrée"]
        MAIN["main.rs / run_main"]
        RUNAPP["run_ratatui_app"]
    end

    subgraph term["Terminal & boucle (tui/)"]
        TUI["Tui (alt-screen, frames)"]
        EVT["EventBroker / TuiEventStream"]
        FR["FrameRequester"]
        CT["CustomTerminal + insert_history"]
    end

    subgraph state["État principal (app/)"]
        APP["App (état global)"]
        LOOP["App::run (tokio::select)"]
        DISP["handle_event (AppEvent ~168)"]
        BUS["AppEventSender / AppEvent"]
    end

    subgraph backend["Pont backend"]
        SESS["AppServerSession"]
        ASE["AppServerEvent / ServerNotification"]
    end

    subgraph chat["Conversation (chatwidget/)"]
        CW["ChatWidget"]
        TR["TranscriptState"]
        BP["BottomPane"]
        SC["StreamController"]
    end

    subgraph input["Saisie (bottom_pane/)"]
        COMP["ChatComposer / TextArea"]
        VIEWS["view_stack: BottomPaneView"]
        POPUPS["popups: slash / files / skills / approval"]
    end

    subgraph hist["Historique & rendu"]
        HC["trait HistoryCell (~30 cellules)"]
        REND["trait Renderable"]
        MD["markdown_render"]
        DIFF["diff_render (syntect)"]
    end

    subgraph screens["Écrans annexes"]
        ONB["onboarding"]
        RP["resume_picker"]
        OV["pager_overlay (Ctrl+T / diff)"]
        KM["keymap / keymap_setup"]
    end

    MAIN --> RUNAPP --> APP
    RUNAPP --> TUI
    APP --> LOOP
    LOOP --> EVT
    LOOP --> DISP
    LOOP --> SESS
    SESS --> ASE --> DISP
    DISP --> BUS --> DISP
    DISP --> CW
    CW --> TR --> HC
    CW --> BP --> COMP & VIEWS
    VIEWS --> POPUPS
    CW --> SC --> HC
    HC --> REND
    HC --> MD & DIFF
    TR --> CT
    APP --> OV & RP & ONB & KM
    BP -. keymap .- KM
    TUI --> FR --> LOOP
```

## 6. Diagramme — boucle d'événements (input → update → draw)

```mermaid
flowchart TD
    START["App::run : bootstrap + ChatWidget"] --> SELECT{"tokio::select!"}

    SELECT -->|"app_event_rx.recv()"| AEV["AppEvent"]
    SELECT -->|"tui_events.next()"| TEV["TuiEvent"]
    SELECT -->|"app_server.next_event()"| SEV["AppServerEvent"]

    TEV --> TKIND{"variante"}
    TKIND -->|"Key"| KEY["keymap : KeyEvent -> action"]
    TKIND -->|"Paste"| PASTE["composer.insert / clipboard_paste"]
    TKIND -->|"Draw | Resize"| DRAW["app.draw(tui)"]
    KEY --> EMIT["AppEventSender.send(AppEvent)"]
    PASTE --> EMIT

    SEV --> SHANDLE["handle_app_server_event"]
    SHANDLE --> SNOTE{"notification / requête"}
    SNOTE -->|"ItemStarted/Completed"| CELL["InsertHistoryCell / update transcript"]
    SNOTE -->|"approval / elicitation"| OVL["push BottomPaneView (overlay)"]
    SNOTE -->|"delta de streaming"| STREAM["StreamController.push(delta)"]
    CELL --> EMIT
    OVL --> EMIT
    STREAM --> EMIT

    AEV --> HEV["handle_event (match ~168 variantes)"]
    EMIT --> AEV
    HEV --> MUT["mutation d'état (App / ChatWidget)"]
    MUT --> REQ["frame_requester.schedule_frame()"]
    REQ --> SELECT

    DRAW --> COMPOSE["ChatWidget rendering : transcript + bottom_pane"]
    COMPOSE --> INSERT["insert_history_lines (scrollback)"]
    INSERT --> FLUSH["Terminal.flush -> crossterm"]
    FLUSH --> SELECT
```

## 7. Diagramme — séquence d'un échange chat (saisie → app-server → streaming → affichage)

```mermaid
sequenceDiagram
    participant U as "Utilisateur"
    participant Comp as "ChatComposer"
    participant CW as "ChatWidget"
    participant Tx as "AppEventSender"
    participant App as "App::handle_event"
    participant AS as "AppServerSession"
    participant Core as "app-server (coder-core)"
    participant SC as "StreamController"
    participant Term as "Terminal (scrollback)"

    U->>Comp: frappe + Entrée
    Comp->>CW: InputResult::Submitted(texte, images)
    CW->>Tx: send(AppEvent::SubmitThreadOp)
    Tx->>App: AppEvent::SubmitThreadOp
    App->>AS: request_handle().submit(Op)
    AS->>Core: requête JSON-RPC (turn)

    Core-->>AS: ServerNotification (ItemStarted: AgentMessage)
    AS-->>App: AppServerEvent
    App->>CW: handle_app_server_event
    CW->>CW: cellule streaming (StreamingAgentTailCell)

    loop "deltas de réponse"
        Core-->>AS: ServerNotification (delta texte)
        AS-->>App: AppServerEvent
        App->>CW: handle_server_notification_event
        CW->>SC: push(delta)
        SC-->>CW: lignes prêtes (tick / drain_n)
        CW->>Term: insert_history_lines (scrollback)
        CW->>App: frame_requester.schedule_frame()
    end

    Core-->>AS: ServerNotification (ItemCompleted)
    AS-->>App: AppServerEvent
    App->>CW: finalize
    CW->>SC: finalize() -> Box<dyn HistoryCell>
    SC-->>CW: AgentMarkdownCell finalisée
    CW->>Term: rendu final + TokenCount (status)
```

## 8. Points d'attention

- **Taille et densité.** Fichiers énormes :
  `bottom_pane/chat_composer.rs` (11 183 l), `resume_picker.rs` (6 338 l),
  `app/tests.rs` (5 653 l), `bottom_pane/textarea.rs` (3 900 l),
  `chatwidget/tests/status_and_layout.rs` (3 751 l), `lib.rs` (3 009 l),
  `bottom_pane/mod.rs` (3 000 l), `keymap.rs` (2 840 l),
  `markdown_render.rs` (2 770 l), `app_server_session.rs` (2 539 l). La
  navigation par grep est indispensable ; ce document sert de carte.

- **La TUI est un pur client.** Aucune logique d'agent ici : tout passe par
  l'[`AppServerSession`] → app-server → `coder-core`. Le couplage à `coder-core`
  est **indirect** (via `coder-app-server-client`). Cette frontière est l'axe
  architectural majeur : la TUI traduit des [`AppServerEvent`]/`ServerNotification`
  en cellules d'historique et des saisies en `Op` soumis.

- **Triple source d'événements.** La boucle `App::run` fait un `tokio::select!`
  sur trois flux : le bus interne ([`AppEvent`] via canal unbounded), les
  événements terminal ([`TuiEvent`] via `EventBroker`/crossterm), et les
  événements serveur ([`AppServerEvent`]). Tout converge vers des mutations
  d'état suivies de `frame_requester.schedule_frame()`. Le `AppEvent` à ~168
  variantes est le point de centralisation — et un risque de complexité (un
  match géant dans `app/event_dispatch.rs`).

- **Rendu inline + alt-screen.** Contrairement à une TUI alt-screen classique,
  l'historique de chat est **inséré dans le scrollback réel du terminal**
  (`insert_history_lines` + `CustomTerminal`), tandis que seul le viewport bas
  (composer/statut) et les overlays plein-écran utilisent l'alt-screen
  (`enter_alt_screen`/`leave_alt_screen`). Cela impose un wrapping Unicode-exact
  côté TUI (`wrapping.rs` 56 k, `live_wrap`, `transcript_reflow`) et un cap de
  reflow au resize (`resize_reflow_cap`). Cas particulier Zellij : insertion
  hors scroll-region.

- **Cadence de frames.** `FrameRequester` coalesce les demandes de repaint et
  les limite (~120 fps via `frame_rate_limiter`). Le streaming draine une ligne
  par tick (`COMMIT_ANIMATION_TICK = TARGET_FRAME_INTERVAL`) pour une vitesse de
  « frappe » perçue régulière (`streaming/commit_tick.rs`,
  `AdaptiveChunkingPolicy`). Point de perf : un transcript très long re-mesure
  les hauteurs de cellules (`desired_height` via `Paragraph::line_count`) à
  chaque resize — d'où les caches (`StablePrefixLenCache`, caches de
  status-line) et le reflow capé.

- **Pile de vues du BottomPane.** Les modales/popups sont une
  `Vec<Box<dyn BottomPaneView>>` empilée au-dessus du composer (qui est
  **toujours conservé** pour préserver l'état de saisie). Le routage des touches
  et du `Ctrl+C` (via `CancellationEvent`) descend la pile. Les approbations
  retardées (`delayed_approval_requests`) évitent d'interrompre un cycle
  d'écriture en cours (`InterruptManager`).

- **Streaming à préfixe stable.** `StreamController`/`StreamCore` ne ré-émettent
  pas tout le texte à chaque delta : ils calculent un **préfixe stable**
  (`compute_target_stable_len`, `StablePrefixLenCache`) et ne poussent dans le
  scrollback que les lignes finalisées, gardant un « tail » vivant dans le
  viewport. Le holdback de tableaux (`streaming/table_holdback.rs`) diffère
  l'émission tant qu'un tableau markdown n'est pas complet.

- **Keymap entièrement configurable.** `RuntimeKeymap` est résolu depuis la
  config et couvre chaque surface (chat, composer, editor avec modes Vim, pager,
  liste, approbation). Les warnings de config invalide (status-line, terminal
  title) utilisent des `Arc<AtomicBool>` partagés entre instances de
  `ChatWidget` pour ne s'émettre qu'une fois.

- **Multi-thread / subagents.** `app/thread_*` (routing, events, settings,
  session state) gère plusieurs threads (agent principal + subagents collab),
  avec un canal d'événements de capacité 32768
  (`THREAD_EVENT_CHANNEL_CAPACITY`). Les notifications collab portent des
  `receiver_thread_ids` (`collab_receiver_thread_ids`). Une mort inattendue de
  subagent déclenche un failover vers le thread primaire — sauf si l'arrêt était
  intentionnel (état thread-scopé, pas un bool global).

- **Plateformes.** Audio voix via `cpal` **hors Linux** (stub `VoiceCapture`
  sur Linux) ; presse-papier via `arboard` **hors Android** ; chemins Windows
  spécifiques (named pipe IDE, virtual terminal processing, sandbox prompts).
  Le suspend/resume (`tui/job_control.rs`) est Unix-only.

- **Tests par snapshot massifs.** `src/snapshots/` contient des centaines de
  fichiers `.snap`/`.snap.new` (insta) — rendus attendus de diffs, markdown,
  pickers, status, keymap. Les fichiers `*_tests.rs` (app, chatwidget, history,
  status, markdown) représentent une part majeure des LOC mais ne font pas
  partie de l'API. Les `.snap.new` non commités sont des résultats de tests à
  réviser, pas des sources.

- **Dette/transition observée.** Coexistence de snapshots `coder_tui__*` et
  `codex_tui__*` dans `src/snapshots/` (rebranding en cours codex → coder).
  Le bus `AppEvent` et le champ-fleuve de `ChatWidget` (~80 champs) sont les
  points de complexité à surveiller pour tout refactor.
