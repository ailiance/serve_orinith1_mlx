# coder-cloud-tasks

> Sous-commande `coder cloud` : interface complète (TUI ratatui + commandes CLI
> non-interactives) pour créer, consulter, appliquer et naviguer les tâches
> d'exécution distante Coder Cloud (environnements ChatGPT/Coder).

| | |
|---|---|
| **Couche** | 27 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-cloud-tasks` fournit **l'intégralité de la logique** de la commande
`coder cloud` : TUI ratatui avec rendu réactif et sous-commandes non-interactives
(`exec`, `status`, `list`, `diff`, `apply`). La crate :

- initialise le backend HTTP (ChatGPT ou Coder API selon l'URL configurée) avec
  authentification et user-agent ;
- orchestre les chargements asynchrones via un canal d'événements `AppEvent`
  permettant à la boucle TUI de rester réactive (spinner, affichage anticipé) ;
- gère la détection automatique d'environnement cloud à partir des origines git
  locales (GitHub SSH et HTTPS) ;
- affiche et applique les diffs de tâches (best-of-N, multi-tentatives, préflights
  de conflits) ;
- exposes un `ComposerInput` (coder-tui) pour la saisie de nouvelles tâches.

**Ce que la crate ne fait PAS** :
- Elle n'implémente pas le protocole réseau Coder Cloud (délégué à
  `coder-cloud-tasks-client` / `coder-cloud-tasks-mock-client`).
- Elle ne fait pas de rendu TUI en dehors des commandes `coder cloud`.
- Elle n'exécute pas l'agent : elle soumet des tâches et consomme les résultats.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-client` — constructeur de client reqwest avec CA personnalisée.
  - `coder-cloud-tasks-client` — trait `CloudBackend` + types (`TaskId`,
    `TaskSummary`, `DiffSummary`, `TaskStatus`, `AttemptStatus`, `TaskText`,
    `TurnAttempt`, `CreatedTask`, `ApplyOutcome`, `ApplyStatus`…).
  - `coder-cloud-tasks-mock-client` — `MockClient` (utilisé dans les tests et
    en mode `AILIANCE_CODER_CLOUD_TASKS_MODE=mock` en debug).
  - `coder-core` — `config::Config`, `AuthManager` (via `coder-login`).
  - `coder-git-utils` — `current_branch_name`, `default_branch_name`.
  - `coder-login` — `AuthManager`, `default_client::get_coder_user_agent`,
    `USER_AGENT_SUFFIX`.
  - `coder-model-provider` — `auth_provider_from_auth` pour les en-têtes
    d'authentification.
  - `coder-tui` — `ComposerInput`, `ComposerAction`, `render_markdown_text`.
  - `coder-utils-cli` — `CliConfigOverrides`.
- **Dépendances externes notables** :
  - `ratatui` + `crossterm` — rendu TUI et gestion des événements terminal.
  - `tokio` (macros, rt-multi-thread) — runtime async + `select!`, canaux.
  - `tokio-stream` — `EventStream` pour les événements crossterm.
  - `owo-colors` + `supports-color` — colorisation ANSI conditionnelle (CLI).
  - `chrono` (features `serde`) — horodatages relatifs.
  - `clap` (features `derive`) — parsing CLI.
  - `reqwest` (features `json`) — requêtes HTTP (detection d'environnements).
  - `serde` + `serde_json` — sérialisation JSON (sortie `--json` de `list`).
  - `unicode-width` — calcul de largeur de colonnes pour le wrapping.
  - `tracing` + `tracing-subscriber` — logs de débogage vers `error.log`.
  - `async-trait` — trait `GitInfoProvider` injectable.
- **Crates dépendantes** :
  - `coder-cli` — consomme `Cli` et appelle `run_main`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Point d'entrée `run_main`, logique des sous-commandes CLI, boucle d'événements TUI, fonctions helpers `lib`-internes. |
| `app` | privé (`mod`) | Modèle d'état TUI : `App`, `DiffOverlay`, `AttemptView`, `AppEvent`, modaux, `load_tasks`. |
| `cli` | privé (`mod`) | Types clap : `Cli`, `Command`, `ExecCommand`, `StatusCommand`, `ListCommand`, `ApplyCommand`, `DiffCommand`. |
| `env_detect` | pub(crate) | Détection automatique d'environnement cloud : `autodetect_environment_id`, `list_environments`, parsing d'origines GitHub. |
| `new_task` | privé (`mod`) | Page de création de tâche : `NewTaskPage` (wrapper `ComposerInput` + env + best-of-N). |
| `scrollable_diff` | pub(crate) | Vue scrollable à wrapping unicode : `ScrollableDiff`, `ScrollViewState`. |
| `ui` | privé (`mod`) | Fonctions de rendu ratatui : `draw`, overlays, modaux, coloration de diff/conversation. |
| `util` | pub(crate) | Utilitaires partagés : `append_error_log`, `normalize_base_url`, `task_url`, `format_relative_time`, `build_chatgpt_headers`, `load_auth_manager`. |
| `tests` (inline `lib.rs`) | privé | Tests unitaires : résolution de ref git, formatage de tâches, parsing d'ID, `collect_attempt_diffs`. |
| `tests/env_filter.rs` | privé | Test d'intégration du mock backend. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

**`lib.rs` (racine)**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ApplyJob` | privé | `lib.rs` | Données d'un apply en attente : `task_id`, `diff_override?`. |
| `struct BackendContext` | privé | `lib.rs` | Backend HTTP + URL de base résolue. |
| `trait GitInfoProvider` | privé | `lib.rs` | Abstraction injectable pour les infos git (testable). |
| `struct RealGitInfo` | privé | `lib.rs` | Implémentation réelle de `GitInfoProvider` via `coder-git-utils`. |
| `struct AttemptDiffData` | privé | `lib.rs` | Diff d'une tentative : `placement?`, `created_at?`, `diff`. |
| `struct StubGitInfo` (test) | privé | `lib.rs` | Stub injectble pour les tests de `resolve_git_ref_with_git_info`. |

**`app`**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct EnvironmentRow` | pub | `app` | Ligne d'environnement cloud : `id`, `label?`, `is_pinned`, `repo_hints?`. |
| `struct EnvModalState` | pub | `app` | État du modal de sélection d'environnement : `query`, `selected`. |
| `struct BestOfModalState` | pub | `app` | État du modal best-of-N : `selected` (0-3). |
| `enum ApplyResultLevel` | pub | `app` | `Success`, `Partial`, `Error`. |
| `struct ApplyModalState` | pub | `app` | État du modal d'apply : `task_id`, `title`, `result_message?`, `result_level?`, `skipped_paths`, `conflict_paths`, `diff_override?`. |
| `struct App` | pub | `app` | État global TUI : tâches, sélection, overlays, modaux, filtres, spinners, best-of-N. |
| `struct DiffOverlay` | pub | `app` | Overlay de détails/diff : `title`, `task_id`, `sd: ScrollableDiff`, tentatives, vue courante, turn IDs. |
| `struct AttemptView` | pub | `app` | Vue d'une tentative : `turn_id?`, `status`, `attempt_placement?`, `diff_lines`, `text_lines`, `prompt?`, `diff_raw?`. |
| `enum DetailView` | pub | `app` | Vue active : `Diff`, `Prompt`. |
| `enum AppEvent` | pub | `app` | Événements de fond : `TasksLoaded`, `EnvironmentAutodetected`, `EnvironmentsLoaded`, `DetailsDiffLoaded`, `DetailsMessagesLoaded`, `DetailsFailed`, `AttemptsLoaded`, `NewTaskSubmitted`, `ApplyPreflightFinished`, `ApplyFinished`. |
| `struct FakeBackend` (test) | privé | `app` | Faux backend par env pour les tests de `load_tasks`. |

**`cli`**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct Cli` | pub | `cli` | Racine clap : `config_overrides: CliConfigOverrides`, `command: Option<Command>`. |
| `enum Command` | pub | `cli` | Sous-commandes : `Exec`, `Status`, `List`, `Apply`, `Diff`. |
| `struct ExecCommand` | pub | `cli` | `query?`, `environment`, `attempts` (1-4), `branch?`. |
| `struct StatusCommand` | pub | `cli` | `task_id`. |
| `struct ListCommand` | pub | `cli` | `environment?`, `limit` (1-20), `cursor?`, `json`. |
| `struct ApplyCommand` | pub | `cli` | `task_id`, `attempt?` (1-4). |
| `struct DiffCommand` | pub | `cli` | `task_id`, `attempt?` (1-4). |

**`env_detect`**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct CodeEnvironment` | privé | `env_detect` | Désérialisation JSON d'un environnement cloud : `id`, `label?`, `is_pinned?`, `task_count?`. |
| `struct AutodetectSelection` | pub | `env_detect` | Résultat de détection auto : `id`, `label?`. |

**`new_task`**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct NewTaskPage` | pub | `new_task` | Page de saisie de tâche : `composer: ComposerInput`, `submitting`, `env_id?`, `best_of_n`. |

**`scrollable_diff`**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ScrollViewState` | pub | `scrollable_diff` | Géométrie de scroll : `scroll`, `viewport_h`, `content_h`. |
| `struct ScrollableDiff` | pub | `scrollable_diff` | Vue scrollable avec wrapping unicode : raw lines, wrapped lines, indices source, état de scroll. |

**`ui`**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum ConversationSpeaker` | privé | `ui` | `User`, `Assistant` — locuteur courant pour le rendu de conversation. |
| `static ROUNDED: OnceLock<bool>` | privé | `ui` | Cache du flag `AILIANCE_CODER_TUI_ROUNDED` (bords arrondis). |

### 4.2 Fonctions et méthodes

**`lib.rs`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `pub async fn run_main(cli: Cli, _coder_linux_sandbox_exe: Option<PathBuf>) -> anyhow::Result<()>` | pub | `lib.rs` | Point d'entrée : dispatche vers sous-commandes ou démarre le TUI complet. |
| `async fn init_backend(user_agent_suffix: &str) -> anyhow::Result<BackendContext>` | privé | `lib.rs` | Initialise le backend HTTP avec auth ChatGPT, ou mock en debug. |
| `async fn resolve_git_ref(branch_override: Option<&String>) -> String` | privé | `lib.rs` | Résout la branche git (override → courante → défaut → "main"). |
| `async fn resolve_git_ref_with_git_info(branch_override: Option<&String>, git_info: &impl GitInfoProvider) -> String` | privé | `lib.rs` | Version injectable pour les tests. |
| `async fn run_exec_command(args: ExecCommand) -> anyhow::Result<()>` | privé | `lib.rs` | Crée une tâche et affiche son URL (non-interactif). |
| `async fn resolve_environment_id(ctx: &BackendContext, requested: &str) -> anyhow::Result<String>` | privé | `lib.rs` | Résout un id ou label d'environnement (exact, insensible à la casse, ambigu → erreur). |
| `fn resolve_query_input(query_arg: Option<String>) -> anyhow::Result<String>` | privé | `lib.rs` | Lit le prompt depuis l'argument ou stdin (avec détection TTY). |
| `fn parse_task_id(raw: &str) -> anyhow::Result<TaskId>` | privé | `lib.rs` | Extrait l'ID depuis une chaîne brute ou une URL (strip fragment/query/path). |
| `fn cmp_attempt(lhs: &AttemptDiffData, rhs: &AttemptDiffData) -> Ordering` | privé | `lib.rs` | Trie par `placement`, puis `created_at`. |
| `async fn collect_attempt_diffs(backend: &dyn CloudBackend, task_id: &TaskId) -> anyhow::Result<Vec<AttemptDiffData>>` | privé | `lib.rs` | Récupère le diff principal + diffs des tentatives siblings. |
| `fn select_attempt(attempts: &[AttemptDiffData], attempt: Option<usize>) -> anyhow::Result<&AttemptDiffData>` | privé | `lib.rs` | Sélectionne la tentative 1-based, valide les bornes. |
| `fn task_status_label(status: &TaskStatus) -> &'static str` | privé | `lib.rs` | "PENDING" / "READY" / "APPLIED" / "ERROR". |
| `fn summary_line(summary: &DiffSummary, colorize: bool) -> String` | privé | `lib.rs` | Ligne résumé diff "+N/-M • K files" avec couleurs optionnelles. |
| `fn format_task_status_lines(task: &TaskSummary, now: DateTime<Utc>, colorize: bool) -> Vec<String>` | privé | `lib.rs` | 3 lignes de statut d'une tâche (status+title, meta, diff). |
| `fn format_task_list_lines(tasks: &[TaskSummary], base_url: &str, now: DateTime<Utc>, colorize: bool) -> Vec<String>` | privé | `lib.rs` | Liste formatée avec URLs pour la sortie `list` non-interactive. |
| `async fn run_status_command(args: StatusCommand) -> anyhow::Result<()>` | privé | `lib.rs` | Affiche le statut d'une tâche, exit code 1 si non-READY. |
| `async fn run_list_command(args: ListCommand) -> anyhow::Result<()>` | privé | `lib.rs` | Liste les tâches (JSON ou texte) avec pagination. |
| `async fn run_diff_command(args: DiffCommand) -> anyhow::Result<()>` | privé | `lib.rs` | Affiche le diff unifié d'une tentative. |
| `async fn run_apply_command(args: ApplyCommand) -> anyhow::Result<()>` | privé | `lib.rs` | Applique le diff d'une tentative localement. |
| `fn level_from_status(status: ApplyStatus) -> ApplyResultLevel` | privé | `lib.rs` | Conversion `ApplyStatus` → `ApplyResultLevel`. |
| `fn spawn_preflight(app: &mut App, backend: &Arc<dyn CloudBackend>, tx: &UnboundedSender<AppEvent>, frame_tx: &UnboundedSender<Instant>, title: String, job: ApplyJob) -> bool` | privé | `lib.rs` | Démarre un preflight en tâche de fond ; retourne `false` si un autre est déjà en cours. |
| `fn spawn_apply(app: &mut App, backend: &Arc<dyn CloudBackend>, tx: &UnboundedSender<AppEvent>, frame_tx: &UnboundedSender<Instant>, job: ApplyJob) -> bool` | privé | `lib.rs` | Démarre un apply en tâche de fond ; retourne `false` si un autre est déjà en cours. |
| `fn conversation_lines(prompt: Option<String>, messages: &[String]) -> Vec<String>` | privé | `lib.rs` | Formate les lignes "user: / assistant:" pour l'overlay de détails. |
| `fn pretty_lines_from_error(raw: &str) -> Vec<String>` | privé | `lib.rs` | Convertit une erreur HTTP verbose en lignes lisibles (parse le JSON body si disponible). |

**`app`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `App::new() -> Self` | pub | `app` | Construit l'état initial TUI. |
| `App::next(&mut self)` | pub | `app` | Avance la sélection dans la liste. |
| `App::prev(&mut self)` | pub | `app` | Recule la sélection dans la liste. |
| `pub async fn load_tasks(backend: &dyn CloudBackend, env: Option<&str>) -> anyhow::Result<Vec<TaskSummary>>` | pub | `app` | Charge les tâches (timeout 5 s, filtre `is_review`). |
| `DiffOverlay::new(task_id: TaskId, title: String, attempt_total_hint: Option<usize>) -> Self` | pub | `app` | Crée un overlay vide avec un `AttemptView` par défaut. |
| `DiffOverlay::current_attempt(&self) -> Option<&AttemptView>` | pub | `app` | Retourne la tentative sélectionnée. |
| `DiffOverlay::base_attempt_mut(&mut self) -> &mut AttemptView` | pub | `app` | Référence mutable sur la tentative de base (index 0). |
| `DiffOverlay::set_view(&mut self, view: DetailView)` | pub | `app` | Change la vue et synchronise `ScrollableDiff`. |
| `DiffOverlay::expected_attempts(&self) -> Option<usize>` | pub | `app` | Nombre total attendu (hint ou taille réelle). |
| `DiffOverlay::attempt_count(&self) -> usize` | pub | `app` | Nombre de tentatives chargées. |
| `DiffOverlay::attempt_display_total(&self) -> usize` | pub | `app` | Nombre affiché (hint ou count, min 1). |
| `DiffOverlay::step_attempt(&mut self, delta: isize) -> bool` | pub | `app` | Avance/recule parmi les tentatives (wrap circulaire). |
| `DiffOverlay::current_can_apply(&self) -> bool` | pub | `app` | Vrai si la vue Diff a un diff non-vide applicable. |
| `DiffOverlay::apply_selection_to_fields(&mut self)` | pub | `app` | Synchronise `diff_lines`/`text_lines`/`prompt` et `ScrollableDiff` selon la sélection. |
| `AttemptView::has_diff(&self) -> bool` | pub | `app` | `!diff_lines.is_empty()`. |
| `AttemptView::has_text(&self) -> bool` | pub | `app` | `!text_lines.is_empty() || prompt.is_some()`. |

**`env_detect`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `pub async fn autodetect_environment_id(base_url: &str, headers: &HeaderMap, desired_label: Option<String>) -> anyhow::Result<AutodetectSelection>` | pub | `env_detect` | Détecte l'environnement par repo GitHub, puis par liste globale. |
| `pub async fn list_environments(base_url: &str, headers: &HeaderMap) -> anyhow::Result<Vec<EnvironmentRow>>` | pub | `env_detect` | Liste et déduplique les environnements (by-repo + global), triés par pinned/label/id. |
| `fn pick_environment_row(envs: &[CodeEnvironment], desired_label: Option<&str>) -> Option<CodeEnvironment>` | privé | `env_detect` | Sélectionne : par label désiré → unique → pinned → max task_count → premier. |
| `async fn get_json<T: DeserializeOwned>(url: &str, headers: &HeaderMap) -> anyhow::Result<T>` | privé | `env_detect` | Requête GET JSON avec client CA personnalisée. |
| `fn get_git_origins() -> Vec<String>` | privé | `env_detect` | Lit les URLs remote via `git config --get-regexp` puis `git remote -v`. |
| `fn uniq(v: Vec<String>) -> Vec<String>` | privé | `env_detect` | Déduplication (sort + dedup). |
| `fn parse_owner_repo(url: &str) -> Option<(String, String)>` | privé | `env_detect` | Parse une URL GitHub (SSH `git@github.com:`, HTTPS, git://) → `(owner, repo)`. |

**`new_task`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `NewTaskPage::new(env_id: Option<String>, best_of_n: usize) -> Self` | pub | `new_task` | Crée la page avec le `ComposerInput` et ses hints clavier. |

**`scrollable_diff`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `ScrollViewState::clamp(&mut self)` | pub | `scrollable_diff` | Clamp `scroll` au maximum valide. |
| `ScrollableDiff::new() -> Self` | pub | `scrollable_diff` | Crée un diff scrollable vide. |
| `ScrollableDiff::set_content(&mut self, lines: Vec<String>)` | pub | `scrollable_diff` | Remplace les lignes brutes et invalide le cache wrapping. |
| `ScrollableDiff::set_width(&mut self, width: u16)` | pub | `scrollable_diff` | Recalcule le wrapping si la largeur change. |
| `ScrollableDiff::set_viewport(&mut self, height: u16)` | pub | `scrollable_diff` | Met à jour la hauteur visible et clamp. |
| `ScrollableDiff::wrapped_lines(&self) -> &[String]` | pub | `scrollable_diff` | Retourne les lignes enveloppées. |
| `ScrollableDiff::wrapped_src_indices(&self) -> &[usize]` | pub | `scrollable_diff` | Indices de ligne source pour chaque ligne enveloppée. |
| `ScrollableDiff::raw_line_at(&self, idx: usize) -> &str` | pub | `scrollable_diff` | Accès à une ligne brute par index. |
| `ScrollableDiff::scroll_by(&mut self, delta: i16)` | pub | `scrollable_diff` | Scroll signé clampé. |
| `ScrollableDiff::page_by(&mut self, delta: i16)` | pub | `scrollable_diff` | Page (alias de `scroll_by`). |
| `ScrollableDiff::scroll_to_top(&mut self)` | pub | `scrollable_diff` | Scroll à 0. |
| `ScrollableDiff::scroll_to_bottom(&mut self)` | pub | `scrollable_diff` | Scroll au maximum. |
| `ScrollableDiff::percent_scrolled(&self) -> Option<u8>` | pub | `scrollable_diff` | Pourcentage visible (None si géométrie inconnue ou contenu tient dans la vue). |
| `ScrollableDiff::max_scroll(&self) -> u16` | privé | `scrollable_diff` | `content_h - viewport_h` (saturating). |
| `ScrollableDiff::rewrap(&mut self, width: u16)` | privé | `scrollable_diff` | Recalcule les lignes enveloppées (tabs → 4 espaces, soft-wrap aux séparateurs). |

**`ui`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `pub fn draw(frame: &mut Frame, app: &mut App)` | pub | `ui` | Point d'entrée de rendu : dispatche liste, footer, overlays, modaux. |
| `pub fn draw_new_task_page(frame: &mut Frame, area: Rect, app: &mut App)` | pub | `ui` | Page de saisie de nouvelle tâche (ComposerInput ancré en bas). |
| `pub fn draw_apply_modal(frame: &mut Frame, area: Rect, app: &mut App)` | pub | `ui` | Modal de confirmation d'apply (Y / P / N). |
| `pub fn draw_env_modal(frame: &mut Frame, area: Rect, app: &mut App)` | pub | `ui` | Modal de sélection d'environnement (liste filtrée). |
| `pub fn draw_best_of_modal(frame: &mut Frame, area: Rect, app: &mut App)` | pub | `ui` | Modal de sélection du nombre de tentatives (1-4). |
| `fn draw_list(frame: &mut Frame, area: Rect, app: &mut App)` | privé | `ui` | Liste des tâches avec spinner de chargement. |
| `fn draw_footer(frame: &mut Frame, area: Rect, app: &mut App)` | privé | `ui` | Aide clavier (2 lignes) + spinner inline. |
| `fn draw_diff_overlay(frame: &mut Frame, area: Rect, app: &mut App)` | privé | `ui` | Overlay de détails/diff avec barre de vue et navigation tentatives. |
| `fn style_diff_line(raw: &str) -> Line<'static>` | privé | `ui` | Coloration d'une ligne de diff unifié (`@@`, `+++/---`, `+`, `-`). |
| `fn style_conversation_lines(sd: &ScrollableDiff, attempt: Option<&AttemptView>) -> Vec<Line<'static>>` | privé | `ui` | Rendu de conversation avec gouttière colorée, markdown, code inline. |
| `fn conversation_header_line(speaker: ConversationSpeaker, attempt: Option<&AttemptView>) -> Line<'static>` | privé | `ui` | En-tête "╭ User prompt" / "╭ Assistant response". |
| `fn conversation_gutter_span(speaker: ConversationSpeaker) -> Span<'static>` | privé | `ui` | "│ " coloré (cyan pour user, magenta pour assistant). |
| `fn conversation_text_spans(display: &str, in_code: bool, is_new_raw: bool, bullet_indent: Option<usize>) -> Vec<Span<'static>>` | privé | `ui` | Spans pour une ligne de texte (code, bullets, markdown, titres). |
| `fn attempt_status_span(status: AttemptStatus) -> Option<Span<'static>>` | privé | `ui` | Label coloré de statut de tentative. |
| `fn render_task_item(_app: &App, t: &TaskSummary) -> ListItem<'static>` | privé | `ui` | Item de liste : status, titre, meta (env + age), diff summary. |
| `fn draw_inline_spinner(frame: &mut Frame, area: Rect, spinner_start: &mut Option<Instant>, label: &str)` | privé | `ui` | Spinner "•/◦" clignotant inline (600 ms). |
| `fn draw_centered_spinner(frame: &mut Frame, area: Rect, spinner_start: &mut Option<Instant>, label: &str)` | privé | `ui` | Spinner centré dans une zone. |
| `fn overlay_outer(area: Rect) -> Rect` | privé | `ui` | Rectangle 80 % centré pour les overlays. |
| `fn overlay_block() -> Block<'static>` | privé | `ui` | Bloc d'overlay avec bordures (arrondies si ROUNDED), padding 2/2/1/1. |
| `fn overlay_content(area: Rect) -> Rect` | privé | `ui` | Rect intérieur du bloc d'overlay. |
| `fn rounded_enabled() -> bool` | privé | `ui` | Lit `AILIANCE_CODER_TUI_ROUNDED` (défaut `true`). |

**`util`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `pub fn set_user_agent_suffix(suffix: &str)` | pub | `util` | Écrit dans `USER_AGENT_SUFFIX` du client de login. |
| `pub fn append_error_log(message: impl AsRef<str>)` | pub | `util` | Ajoute une ligne horodatée dans `error.log` (cwd). |
| `pub fn normalize_base_url(input: &str) -> String` | pub | `util` | Normalise l'URL (trailing slash, ajout `/backend-api` pour chatgpt.com). |
| `pub async fn load_auth_manager(chatgpt_base_url: Option<String>) -> Option<AuthManager>` | pub | `util` | Charge la config et crée un `AuthManager`. |
| `pub async fn build_chatgpt_headers() -> HeaderMap` | pub | `util` | Construit les en-têtes User-Agent + Authorization + ChatGPT-Account-Id. |
| `pub fn task_url(base_url: &str, task_id: &str) -> String` | pub | `util` | Construit l'URL browser d'une tâche (strip `/backend-api` ou `/api/coder`). |
| `pub fn format_relative_time(reference: DateTime<Utc>, ts: DateTime<Utc>) -> String` | pub | `util` | Formate un âge relatif : Ns / Nm / Nh / date locale. |
| `pub fn format_relative_time_now(ts: DateTime<Utc>) -> String` | pub | `util` | Alias avec `Utc::now()` comme référence. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `ROUNDED: OnceLock<bool>` | privé static | `ui` | Cache du flag d'activation des bordures arrondies. |
| Timeout `5 s` dans `load_tasks` | privé (inline) | `app` | `tokio::time::timeout(Duration::from_secs(5), …)` |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `pub use cli::Cli` | `cli::Cli` — exposé pour `coder-cli` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_cloud_tasks"]
        LIB["lib.rs\nrun_main · init_backend\nrun_*_command\nspawn_preflight/apply\nboucle TUI"]

        APP["app.rs\nApp · DiffOverlay · AttemptView\nAppEvent · load_tasks"]
        CLI_MOD["cli.rs\nCli · Command\nExecCommand · ListCommand\nApplyCommand · DiffCommand"]
        ENV["env_detect.rs\nautodetect_environment_id\nlist_environments\nparse_owner_repo"]
        NT["new_task.rs\nNewTaskPage"]
        SD["scrollable_diff.rs\nScrollableDiff · ScrollViewState"]
        UI["ui.rs\ndraw · overlays · modaux\nstyle_diff_line\nstyle_conversation_lines"]
        UTIL["util.rs\nappend_error_log\nnormalize_base_url\ntask_url\nbuild_chatgpt_headers"]
    end

    LIB --> APP
    LIB --> CLI_MOD
    LIB --> ENV
    LIB --> NT
    LIB --> UI
    LIB --> UTIL
    APP --> SD
    UI --> SD
    UI --> APP

    LIB -.->|"CloudBackend trait"| CCT["coder-cloud-tasks-client"]
    LIB -.->|"MockClient (debug)"| MOCK["coder-cloud-tasks-mock-client"]
    LIB -.->|"AuthManager"| LOGIN["coder-login"]
    LIB -.->|"auth_provider_from_auth"| MP["coder-model-provider"]
    LIB -.->|"current/default branch"| GIT["coder-git-utils"]
    NT -.->|"ComposerInput"| TUI["coder-tui"]
    UI -.->|"render_markdown_text"| TUI
    UTIL -.->|"Config"| CORE["coder-core"]
    ENV -.->|"reqwest + CA"| CLIENT["coder-client"]
```

## 6. Diagramme de flux (cycle de vie d'une session TUI)

```mermaid
flowchart TD
    A["coder cloud\n(sans sous-commande)"] --> B["init_backend\n(auth ChatGPT)"]
    B --> C["Ouvre le terminal\n(crossterm raw mode\nAlternateScreen)"]
    C --> D["App::new()\nspinner chargement"]
    D --> E1["spawn: load_tasks → None"]
    D --> E2["spawn: list_environments"]
    D --> E3["spawn: autodetect_environment_id"]

    E1 & E2 & E3 -->|"AppEvent::*"| RX["rx: mpsc unbounded"]

    RX --> SEL["tokio::select!\nredraw_rx · rx · events"]

    SEL -->|"AppEvent::TasksLoaded"| F["app.tasks = tasks\nneeds_redraw = true"]
    SEL -->|"AppEvent::EnvironmentAutodetected"| G["app.env_filter = sel.id\nrelance load_tasks"]
    SEL -->|"KeyEvent Enter"| H["spawn: get_task_diff\nget_task_text\nouvre DiffOverlay"]
    SEL -->|"KeyEvent a"| I["spawn_preflight\n→ ApplyPreflightFinished\n→ ApplyModalState"]
    I -->|"Y"| J["spawn_apply\n→ ApplyFinished"]
    SEL -->|"KeyEvent n"| K["NewTaskPage\n→ submit\n→ NewTaskSubmitted"]
    SEL -->|"q / Ctrl+C"| Z["Quitte\n(restore terminal)"]
    F & G & H & J & K --> SEL
```

## 7. Diagramme de séquence (création et application d'une tâche via la TUI)

```mermaid
sequenceDiagram
    participant User as "Utilisateur"
    participant TUI as "Boucle TUI (lib.rs)"
    participant Backend as "CloudBackend (HTTP)"
    participant App as "App (app.rs)"

    User->>TUI: Touche 'n' (New Task)
    TUI->>App: new_task = Some(NewTaskPage)
    User->>TUI: Saisit prompt + Enter
    TUI->>Backend: create_task(env_id, prompt, git_ref, best_of_n)
    Backend-->>TUI: AppEvent::NewTaskSubmitted(Ok(created))
    TUI->>App: status = "Submitted as <id> — refreshing…"
    TUI->>Backend: list_tasks(env_filter)
    Backend-->>TUI: AppEvent::TasksLoaded(tasks)
    TUI->>App: app.tasks = tasks

    User->>TUI: Sélectionne la tâche + Enter
    TUI->>Backend: get_task_diff(task_id)
    Backend-->>TUI: AppEvent::DetailsDiffLoaded(diff)
    TUI->>App: diff_overlay = DiffOverlay avec diff

    User->>TUI: Touche 'a' (Apply)
    TUI->>Backend: apply_task_preflight(task_id, diff_override)
    Backend-->>TUI: AppEvent::ApplyPreflightFinished(message, level, conflicts)
    TUI->>App: apply_modal = ApplyModalState
    User->>TUI: Touche 'Y'
    TUI->>Backend: apply_task(task_id, diff_override)
    Backend-->>TUI: AppEvent::ApplyFinished(Ok(outcome))
    TUI->>App: apply_modal = None, rafraîchit la liste
```

## 8. Points d'attention

- **`lib.rs` très dense (~2 400 lignes)** : toute la boucle TUI (`tokio::select!`
  de ~1 000 lignes), les cinq sous-commandes CLI et les helpers de conversion sont
  dans un seul fichier. La boucle principale n'est pas testée unitairement (tests
  uniquement sur les fonctions pures de formatage).

- **`coder-cloud-tasks-mock-client` en dépendance non-dev** : le `Cargo.toml`
  contient un commentaire `# TODO: coder-cloud-tasks-mock-client should be in
  dev-dependencies` — le mock est actuellement dans les dépendances normales car
  il est utilisé conditionnellement en debug via `#[cfg(debug_assertions)]`.

- **URL ChatGPT câblée** : la valeur par défaut `https://chatgpt.com/backend-api`
  est codée en dur à plusieurs endroits dans `lib.rs` et `env_detect.rs` (et non
  extraite dans `util::normalize_base_url`). La variable d'environnement
  `AILIANCE_CODER_CLOUD_TASKS_BASE_URL` permet de la surcharger.

- **Heuristique de détection d'environnement** : `autodetect_environment_id`
  fait des appels HTTP lors de l'initialisation du TUI. En cas d'échec silencieux,
  le filtre "All" est conservé. `list_environments` combine les résultats
  by-repo et la liste globale avec déduplication par `id`.

- **Stratégie de rendu réactif** : le TUI utilise un scheduler de frame
  minimal (canal `frame_tx: UnboundedSender<Instant>`) plutôt qu'un tick fixe,
  avec coalescence dans une tâche Tokio dédiée. Le rendu n'a lieu que quand
  `needs_redraw` est vrai et qu'un deadline est atteint.

- **Gestion du backpressure absent** : contrairement à `coder-app-server-client`,
  ce TUI n'a pas de stratégie de backpressure lossless/best-effort — le canal
  `rx: UnboundedReceiver<AppEvent>` est non-borné, ce qui peut entraîner une
  croissance mémoire si les événements de fond s'accumulent plus vite qu'ils
  ne sont consommés.

- **`parse_attempts` / `parse_limit`** sont privés (`fn`) dans `cli.rs` malgré
  leur utilisation comme `value_parser` clap — c'est intentionnel (clap accepte
  les fonctions privées comme parseurs).

- **Keyboard Enhancement Flags** : le TUI active
  `PushKeyboardEnhancementFlags` (Shift+Enter distinguishable) sur les terminaux
  qui le supportent, et ignore silencieusement les erreurs d'activation.
