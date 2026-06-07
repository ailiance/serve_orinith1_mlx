# coder-cli

> Binaire principal `ailiance_coder` — point d'entrée du workspace, dispatch des
> sous-commandes clap, orchestration du TUI interactif et de tous les modes
> non-interactifs (exec, review, mcp-server, app-server, sandbox, doctor…).

| | |
|---|---|
| **Couche** | 25 |
| **Type** | bin (`ailiance_coder`) + lib (`coder_cli`) |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-cli` est le **point d'entrée du binaire `ailiance_coder`**. Sa responsabilité
est d'analyser la ligne de commande via `clap`, de choisir le mode d'exécution
approprié, puis de déléguer à la crate spécialisée correspondante.

Concrètement, la crate assure :

- **Dispatch des sous-commandes** : analyse `MultitoolCli` (struct racine clap),
  sélectionne la bonne variante de `Subcommand` et invoque la crate tierce
  (`coder-exec`, `coder-tui`, `coder-app-server`, `coder-mcp-server`, etc.).
- **Mode interactif TUI** : lancement de la session interactive via
  `coder_tui::run_main`, avec gestion de la reprise (`resume`), du fork, de
  l'archivage et de l'endpoint distant (`--remote`).
- **Mode sandbox** : exécution d'une commande arbitraire sous seatbelt (macOS),
  Landlock (Linux) ou Windows restricted-token, en chargeant le profil de
  permissions depuis la configuration.
- **Gestion de l'authentification** : sous-commandes `login` (ChatGPT, API key,
  access token, device code) et `logout` via `coder-login`.
- **Gestion des serveurs MCP** : sous-commandes `mcp add/remove/list/get/login/logout`
  via `coder-mcp` et `coder-rmcp-client`.
- **Gestion des plugins** : sous-commandes `plugin add/remove/list` et
  `plugin marketplace add/list/upgrade/remove` via `coder-core-plugins`.
- **Diagnostic** : sous-commande `doctor` — rapport complet avec ~14 catégories
  de vérifications (système, installation, authentification, réseau, sandbox,
  terminal, MCP, git, threads, app-server…).
- **Utilitaires** : `completion`, `update`, `features`, `debug`, `apply`, `cloud`,
  `exec-server`, `remote-control`, `app-server daemon/proxy/generate-ts`.
- **Récupération de la base de données locale** : module `state_db_recovery` —
  guide l'utilisateur en cas de base SQLite endommagée au démarrage du TUI.
- **WSL** : normalisation des chemins Windows ↔ WSL au moment de lancer les mises
  à jour ou les sandboxes.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas la logique d'agent ni de session (délégué à `coder-core`
  / `coder-tui`).
- Elle n'expose aucune API publique large : la lib exporte uniquement les commandes
  sandbox et les fonctions de login nécessaires à `main.rs`.
- Elle ne contient pas de handlers HTTP ni de serveurs réseau (délégué à
  `coder-app-server`, `coder-mcp-server`, `coder-exec-server`).

---

## 2. Position architecturale

### Dépendances internes (INT-DEPS)

| Crate | Rôle dans coder-cli |
|-------|---------------------|
| `coder-app-server` | Démarrage de l'app-server (transport, auth, runtime options) |
| `coder-app-server-daemon` | Gestion du daemon : bootstrap, start/stop/restart, remote-control |
| `coder-app-server-protocol` | Génération TypeScript / JSON Schema pour le protocole app-server |
| `coder-app-server-test-client` | Commande de debug `debug app-server send-message-v2` |
| `coder-arg0` | Dispatch selon le nom de l'exécutable (arg0) |
| `coder-api` | Vérifications réseau WebSocket dans `doctor` |
| `coder-chatgpt` | Sous-commande `apply` (applique un diff agent) |
| `coder-cloud-tasks` | Sous-commande `cloud` / `cloud-tasks` |
| `coder-config` | `LoaderOverrides`, constantes de config |
| `coder-core` | `ConfigBuilder`, `ConfigOverrides`, `build_models_manager`, `build_prompt_input` |
| `coder-core-plugins` | `PluginsManager`, `PluginInstallRequest`, marketplaces |
| `coder-exec` | Sous-commande `exec` et `review` |
| `coder-exec-server` | Sous-commande `exec-server` (standalone ou remote) |
| `coder-execpolicy` | Sous-commande `execpolicy check` |
| `coder-features` | `FEATURES`, `Stage`, `is_known_feature_key` |
| `coder-git-utils` | Vérification git dans `doctor` |
| `coder-install-context` | `InstallContext`, `InstallMethod`, `CoderPackageLayout` dans `doctor` |
| `coder-login` | `CoderAuth`, `AuthManager`, `run_login_server`, `run_device_code_login` |
| `coder-mcp` | `oauth_login_support`, `compute_auth_statuses`, `perform_oauth_login` |
| `coder-mcp-server` | Sous-commande `mcp-server` (MCP stdio) |
| `coder-memories-write` | `clear_memory_roots_contents` dans `debug clear-memories` |
| `coder-model-provider` | `create_model_provider`, `auth_provider_from_auth` |
| `coder-models-manager` | `bundled_models_response`, `RefreshStrategy` |
| `coder-plugin` | `PluginId`, `validate_plugin_segment` |
| `coder-protocol` | `AskForApproval`, `UserInput`, `SessionSource` |
| `coder-responses-api-proxy` | Sous-commande interne `responses-api-proxy` |
| `coder-rmcp-client` | `perform_oauth_login`, `delete_oauth_tokens` |
| `coder-rollout` | — |
| `coder-rollout-trace` | `replay_bundle`, `REDUCED_STATE_FILE_NAME` dans `debug trace-reduce` |
| `coder-sandboxing` | Création des arguments sandbox (Landlock, seatbelt, Windows) |
| `coder-state` | `StateRuntime`, `memories_db_path` |
| `coder-stdio-to-uds` | Sous-commande interne `stdio-to-uds` |
| `coder-terminal-detection` | `TerminalName`, `terminal_info` dans `doctor` et TUI |
| `coder-tui` | `TuiCli`, `run_main`, `AppExitInfo`, `ExitReason`, `UpdateAction` |
| `coder-utils-absolute-path` | `AbsolutePathBuf` |
| `coder-utils-cli` | `CliConfigOverrides`, `SharedCliOptions`, `ProfileV2Name`, `resume_hint` |
| `coder-utils-path` | `is_wsl` |

### Dépendances externes notables

| Crate | Usage |
|-------|-------|
| `clap` (features `derive`) | Parsing de la CLI — `#[derive(Parser)]` sur toutes les structs |
| `clap_complete` | Génération de scripts de complétion shell |
| `tokio` | Runtime async multi-thread (io-std, net, process, signal, time) |
| `tracing` + `tracing-appender` + `tracing-subscriber` | Logging fichier pour `coder login` |
| `serde` + `serde_json` | Sérialisation des sorties JSON (doctor, mcp list, debug) |
| `anyhow` | Propagation d'erreurs dans toutes les sous-commandes |
| `owo-colors` | Coloration de la commande `resume` dans le message de sortie |
| `supports-color` | Détection de la couleur terminal |
| `crossterm` | — |
| `url` | Validation des URL pour `exec-server --remote` |
| `tempfile` | Répertoire socket temporaire pour `remote-control` en foreground |
| `toml` | Lecture/écriture `config.toml` dans `doctor` et `features` |
| `which` | Recherche d'exécutables dans `doctor` |
| `os_info` | Infos système dans `doctor` |
| `regex-lite` | Expressions régulières dans `doctor` |
| `sys-locale` | Locale pour formatage numérique |
| `unicode-segmentation` | Segmentation de texte |
| `windows-sys` (Windows) | Console Win32 |
| `coder_windows_sandbox` (Windows) | Sandbox Windows restricted-token |

### Crates dépendantes

`coder-cli` est le binaire final — aucune crate du workspace ne dépend de lui
en tant que lib. Cependant, `coder-tui` présente une **dépendance croisée**
notable : `coder-cli` consomme `coder-tui::TuiCli` et `coder-tui::run_main`
pour lancer le TUI, tandis que `coder-tui` délègue la récupération de la base
de données locale à `coder-cli::state_db_recovery` (via le type
`coder-tui::LocalStateDbStartupError` remonté dans la boucle `run_interactive_tui`).

---

## 3. Structure interne (modules)

| Module / fichier | Visibilité | Responsabilité |
|-----------------|-----------|----------------|
| `main.rs` | — (binaire) | Point d'entrée `main` → `arg0_dispatch_or_else` → `cli_main`. Déclare `MultitoolCli` et tous les types clap, implémente le dispatch complet via `match subcommand`. |
| `lib.rs` | **pub** | Façade de la lib : réexporte les commandes sandbox et les fonctions de login. Déclare `SeatbeltCommand`, `LandlockCommand`, `WindowsCommand`. |
| `login.rs` | pub(crate) | Implémentation des flux de login (ChatGPT, API key, access token, device code, status, logout) avec logging fichier `coder-login.log`. |
| `debug_sandbox.rs` | pub(crate) | Implémentation de `coder sandbox` : `run_command_under_seatbelt`, `run_command_under_landlock`, `run_command_under_windows_sandbox`. Chargement de la config, démarrage du proxy réseau, spawn du child sous sandbox. Module `windows_stdio_bridge` pour le relais stdin/stdout/stderr. |
| `debug_sandbox/seatbelt.rs` | privé | `DenialLogger` — capture les refus macOS Seatbelt via `log stream` et les affiche après la sortie du child. |
| `debug_sandbox/pid_tracker.rs` | privé (macOS) | Suivi du PID du processus `log stream` pour le `DenialLogger`. |
| `doctor.rs` | pub(crate) | Commande `coder doctor` : `DoctorCommand`, `DoctorReport`, `DoctorCheck`, `DoctorIssue`. Orchestre ~14 vérifications en parallèle (`tokio::join!`), produit une sortie humaine ou `--json`. |
| `doctor/system.rs` | privé | Vérification système (OS, CPU, mémoire). |
| `doctor/runtime.rs` | privé | Vérification runtime (Node, npm, git…) et `search_check` (ripgrep). |
| `doctor/git.rs` | privé | Vérification de l'état git du répertoire courant. |
| `doctor/background.rs` | privé | Vérification du background server (app-server local). |
| `doctor/thread_inventory.rs` | privé | Inventaire des threads locaux depuis la base SQLite. |
| `doctor/updates.rs` | privé | Vérification de la disponibilité de mises à jour. |
| `doctor/title.rs` | privé | Vérification du titre terminal. |
| `doctor/output.rs` | privé | Rendu humain du rapport doctor (`render_human_report`, `redact_detail`). |
| `doctor/output/detail.rs` | privé | Formatage des lignes de détail. |
| `doctor/progress.rs` | privé | Trait `DoctorProgress` + implémentations (tty vs JSON-silenced). |
| `mcp_cmd.rs` | privé | Sous-commande `mcp` : `McpCli`, `McpSubcommand` (List/Get/Add/Remove/Login/Logout), implémentation OAuth avec retry. |
| `plugin_cmd.rs` | privé | Sous-commande `plugin` : `PluginCli`, `PluginSubcommand` (Add/List/Marketplace/Remove), `run_plugin_add/list/remove`. |
| `marketplace_cmd.rs` | privé | Sous-commande `plugin marketplace` : `MarketplaceCli`, `MarketplaceSubcommand` (Add/List/Upgrade/Remove). |
| `remote_control_cmd.rs` | privé | Sous-commande `remote-control` : démarrage en foreground ou daemon, output JSON/humain, gestion Ctrl-C. |
| `app_cmd.rs` | privé (macOS/Windows) | Sous-commande `app` : ouvre Coder Desktop ou installe l'app. |
| `desktop_app/mod.rs` | privé (macOS/Windows) | Détection et lancement de Coder Desktop. |
| `desktop_app/mac.rs` | privé (macOS) | Implémentation macOS de `run_app_open_or_install`. |
| `desktop_app/windows.rs` | privé (Windows) | Implémentation Windows de `run_app_open_or_install`. |
| `sandbox_setup.rs` | privé (Windows) | Sous-commande `sandbox setup` (Windows uniquement). |
| `state_db_recovery.rs` | privé | Récupération de la base SQLite locale : détection d'erreur de démarrage, confirmation utilisateur, backup + reconstruction. |
| `exit_status.rs` | privé | `handle_exit_status` — mappe un `ExitStatus` Unix/Windows vers `std::process::exit` (signal → 128+N). |
| `wsl_paths.rs` | privé (non-Windows) | Normalisation des chemins Windows ↔ WSL pour les commandes de mise à jour. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Sous-commandes clap (`Subcommand`)

| Variante | Alias | OS | Délégation principale | Rôle |
|----------|-------|----|-----------------------|------|
| `Exec(ExecCli)` | `e` | tous | `coder_exec::run_main` | Mode non-interactif (prompt en argument) |
| `Review(ReviewCommand)` | — | tous | `coder_exec::run_main` (command=Review) | Code review non-interactif |
| `Login(LoginCommand)` | — | tous | `coder_cli::login::*` | Authentification (ChatGPT / API key / access token / device code) |
| `Logout(LogoutCommand)` | — | tous | `coder_cli::login::run_logout` | Suppression des credentials stockés |
| `Mcp(McpCli)` | — | tous | `mcp_cmd` | Gestion des serveurs MCP externes |
| `Plugin(PluginCli)` | — | tous | `plugin_cmd` | Gestion des plugins |
| `McpServer(McpServerCommand)` | — | tous | `coder_mcp_server::run_main` | Démarrage du serveur MCP en stdio |
| `AppServer(AppServerCommand)` | — | tous | `coder_app_server::run_main_with_transport_options` | App-server + daemon + génération de schémas |
| `RemoteControl(RemoteControlCommand)` | — | tous | `remote_control_cmd::run` | Contrôle distant de l'app-server |
| `App(AppCommand)` | — | macOS/Windows | `app_cmd::run_app` | Lancement/installation de Coder Desktop |
| `Completion(CompletionCommand)` | — | tous | `clap_complete::generate` | Génération de scripts de complétion shell |
| `Update` | — | tous | `coder_tui::get_update_action` | Mise à jour du binaire |
| `Doctor(DoctorCommand)` | — | tous | `doctor::run_doctor` | Rapport de diagnostic local |
| `Sandbox(HostSandboxArgs)` | — | tous | `debug_sandbox::run_command_under_*` | Exécution sous sandbox système |
| `Debug(DebugCommand)` | — | tous | voir ci-dessous | Outils de debug |
| `Execpolicy(ExecpolicyCommand)` | — | tous | `coder_execpolicy::ExecPolicyCheckCommand::run` | Vérification des politiques d'exécution |
| `Apply(ApplyCommand)` | `a` | tous | `coder_chatgpt::run_apply_command` | Application du dernier diff agent via `git apply` |
| `Resume(ResumeCommand)` | — | tous | TUI via `run_interactive_tui` | Reprise d'une session précédente (picker ou `--last`) |
| `Archive(SessionArchiveCommand)` | — | tous | `coder_tui::run_session_archive_command` | Archivage d'une session |
| `Unarchive(SessionArchiveCommand)` | — | tous | `coder_tui::run_session_archive_command` | Désarchivage d'une session |
| `Fork(ForkCommand)` | — | tous | TUI via `run_interactive_tui` | Fork d'une session précédente |
| `Cloud(CloudTasksCli)` | `cloud-tasks` | tous | `coder_cloud_tasks::run_main` | Tâches Coder Cloud |
| `ResponsesApiProxy(ResponsesApiProxyArgs)` | — | tous (caché) | `coder_responses_api_proxy::run_main` | Proxy interne Responses API |
| `StdioToUds(StdioToUdsCommand)` | — | tous (caché) | `coder_stdio_to_uds::run` | Relais stdio → Unix domain socket |
| `ExecServer(ExecServerCommand)` | — | tous | `coder_exec_server::run_main` / `run_remote_environment` | Serveur d'exécution standalone |
| `Features(FeaturesCli)` | — | tous | config direct | Inspection/activation/désactivation des feature flags |

#### Sous-commandes `Debug`

| Variante | Rôle |
|----------|------|
| `Models(DebugModelsCommand)` | Catalogue des modèles en JSON (online ou bundled) |
| `AppServer(DebugAppServerCommand)` → `SendMessageV2` | Envoi d'un message à l'app-server V2 |
| `PromptInput(DebugPromptInputCommand)` | Rendu JSON du prompt model-visible |
| `TraceReduce(DebugTraceReduceCommand)` | Rejoue un bundle de rollout trace → JSON d'état réduit |
| `ClearMemories` | Réinitialise la base de données de mémoires et les répertoires |

#### Sous-commandes `AppServer`

| Variante | Rôle |
|----------|------|
| `Daemon` → `Bootstrap` / `Start` / `Stop` / `Restart` / `EnableRemoteControl` / `DisableRemoteControl` / `Version` / `PidUpdateLoop` | Gestion du daemon local app-server |
| `Proxy` | Relaie stdio vers le socket de contrôle app-server |
| `GenerateTs` | Génère les bindings TypeScript du protocole app-server |
| `GenerateJsonSchema` | Génère le JSON Schema du protocole app-server |
| `GenerateInternalJsonSchema` | Génère les artefacts JSON Schema internes |

### 4.2 Structs et enums clap (module `main.rs`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct MultitoolCli` | privé | Struct racine clap. Contient `config_overrides`, `feature_toggles`, `remote`, `interactive: TuiCli`, `subcommand`. |
| `enum Subcommand` | privé | 26 variantes de sous-commandes (voir tableau §4.1). |
| `struct FeatureToggles` | privé | `--enable FEATURE` / `--disable FEATURE` globaux ; convertis en overrides `-c features.X=true/false`. |
| `struct InteractiveRemoteOptions` | privé | `--remote ADDR` et `--remote-auth-token-env ENV_VAR` pour le TUI et les commandes session. |
| `struct ReviewCommand` | privé | `--strict-config` + `ReviewArgs` de `coder-exec`. |
| `struct McpServerCommand` | privé | `--strict-config` pour le serveur MCP. |
| `struct AppServerCommand` | privé | `--listen`, `--stdio`, `--remote-control`, `--analytics-default-enabled`, auth + sous-commande optionnelle. |
| `struct ExecServerCommand` | privé | `--listen`, `--remote`, `--environment-id`, `--name`, `--use-agent-identity-auth`. |
| `struct LoginCommand` | privé | `--with-api-key`, `--with-access-token`, `--device-auth`, `--experimental_issuer`, `--experimental_client-id` + sous-commande `Status`. |
| `struct LogoutCommand` | privé | Wrappeur simple autour de `CliConfigOverrides`. |
| `struct ResumeCommand` | privé | `SESSION_ID?`, `--last`, `--all`, `--include-non-interactive`, remote, config_overrides. |
| `struct ForkCommand` | privé | `SESSION_ID?`, `--last`, `--all`, remote, config_overrides. |
| `struct SessionArchiveCommand` | privé | `SESSION` (cible), remote, `SessionArchiveConfigOverrides`. |
| `struct CompletionCommand` | privé | `shell: Shell` (valeur enum, défaut `bash`). |
| `struct DebugCommand` | privé | Sous-commande `DebugSubcommand`. |
| `struct DebugAppServerCommand` | privé | Sous-commande `DebugAppServerSubcommand`. |
| `struct DebugModelsCommand` | privé | `--bundled` pour ignorer le refresh. |
| `struct DebugPromptInputCommand` | privé | `PROMPT?`, `--image FILE,...`. |
| `struct DebugTraceReduceCommand` | privé | `TRACE_BUNDLE`, `--output FILE`. |
| `struct StdioToUdsCommand` | privé | `SOCKET_PATH`. |
| `struct FeaturesCli` | privé | Sous-commande `FeaturesSubcommand`. |
| `enum FeaturesSubcommand` | privé | `List`, `Enable(FeatureSetArgs)`, `Disable(FeatureSetArgs)`. |
| `struct FeatureSetArgs` | privé | `feature: String`. |
| `struct AppServerDaemonCommand` | privé | Sous-commande `AppServerDaemonSubcommand`. |
| `struct AppServerProxyCommand` | privé | `--sock SOCKET_PATH`. |
| `struct AppServerBootstrapCommand` | privé | `--remote-control`. |
| `struct GenerateTsCommand` | privé | `--out DIR`, `--prettier BIN?`, `--experimental`. |
| `struct GenerateJsonSchemaCommand` | privé | `--out DIR`, `--experimental`. |
| `struct GenerateInternalJsonSchemaCommand` | privé | `--out DIR`. |
| `type HostSandboxArgs` | privé | Alias de type conditionnel : `SeatbeltCommand` (macOS), `LandlockCommand` (Linux), `WindowsCommand` (Windows). |

### 4.3 Structs et enums de la lib (`lib.rs`)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SeatbeltCommand` | **pub** | Commande sandbox macOS : `--permissions-profile`, `--profile`, `--cd`, `--include-managed-config`, `--allow-unix-socket`, `--log-denials`, `command`. |
| `struct LandlockCommand` | **pub** | Commande sandbox Linux : `--permissions-profile`, `--profile`, `--cd`, `--include-managed-config`, `command`. |
| `struct WindowsCommand` | **pub** | Commande sandbox Windows : `--permissions-profile`, `--profile`, `--cd`, `--include-managed-config`, `command`. |

### 4.4 Fonctions publiques de la lib (`login.rs` réexportées)

| Signature | Rôle |
|-----------|------|
| `pub fn read_api_key_from_stdin() -> String` | Lit la clé API depuis stdin (mode non-TTY) |
| `pub fn read_access_token_from_stdin() -> String` | Lit l'access token depuis stdin (mode non-TTY) |
| `pub async fn run_login_status(cli_config_overrides: CliConfigOverrides) -> !` | Affiche le statut de connexion et quitte |
| `pub async fn run_login_with_access_token(…, access_token: String) -> !` | Login par access token, respecte `forced_login_method` |
| `pub async fn run_login_with_api_key(…, api_key: String) -> !` | Login par API key |
| `pub async fn run_login_with_chatgpt(cli_config_overrides: CliConfigOverrides) -> !` | Login via serveur OAuth local (ouvre le navigateur) |
| `pub async fn run_login_with_device_code(…, issuer_base_url, client_id) -> !` | Login via OAuth device code flow |
| `pub async fn run_login_with_device_code_fallback_to_browser(…) -> !` | Device code avec fallback navigateur si non supporté |
| `pub async fn run_logout(cli_config_overrides: CliConfigOverrides) -> !` | Logout avec révocation du token |

### 4.5 Fonctions publiques de la lib (`debug_sandbox.rs` réexportées)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `pub async fn run_command_under_seatbelt(command: SeatbeltCommand, coder_linux_sandbox_exe: Option<PathBuf>, loader_overrides: LoaderOverrides) -> anyhow::Result<()>` | **pub** | Lance une commande sous macOS seatbelt |
| `pub async fn run_command_under_landlock(command: LandlockCommand, …) -> anyhow::Result<()>` | **pub** | Lance une commande sous Linux Landlock |
| `pub async fn run_command_under_windows_sandbox(command: WindowsCommand, …) -> anyhow::Result<()>` | **pub** | Lance une commande sous Windows restricted-token |

### 4.6 Fonctions privées notables (`main.rs`)

| Signature | Rôle |
|-----------|------|
| `fn main() -> anyhow::Result<()>` | Point d'entrée : `arg0_dispatch_or_else` → `cli_main` |
| `async fn cli_main(arg0_paths: Arg0DispatchPaths) -> anyhow::Result<()>` | Dispatch principal : parse `MultitoolCli`, sélectionne et exécute la sous-commande |
| `async fn run_interactive_tui(interactive, remote, remote_auth_token_env, arg0_paths) -> std::io::Result<AppExitInfo>` | Démarre le TUI avec boucle de récupération SQLite |
| `fn handle_app_exit(exit_info: AppExitInfo) -> anyhow::Result<()>` | Affiche le résumé de sortie (tokens, hint de reprise, update action) |
| `fn run_update_action(action: UpdateAction) -> anyhow::Result<()>` | Exécute la commande de mise à jour (npm/standalone/bun) |
| `fn run_update_command() -> anyhow::Result<()>` | Lance la mise à jour (builds release uniquement) |
| `fn format_exit_messages(exit_info: AppExitInfo, color_enabled: bool) -> Vec<String>` | Formate les lignes de sortie (usage tokens + hint `coder resume`) |
| `fn finalize_resume_interactive(…) -> TuiCli` | Construit le `TuiCli` final pour `coder resume` |
| `fn finalize_fork_interactive(…) -> TuiCli` | Construit le `TuiCli` final pour `coder fork` |
| `fn finalize_session_archive_interactive(…) -> TuiCli` | Construit le `TuiCli` final pour `archive`/`unarchive` |
| `fn merge_interactive_cli_flags(interactive: &mut TuiCli, subcommand_cli: TuiCli)` | Fusionne les flags de sous-commande dans le TUI principal |
| `fn prepend_config_flags(subcommand_config_overrides: &mut CliConfigOverrides, cli_config_overrides: CliConfigOverrides)` | Propage les overrides racine avec priorité inférieure |
| `fn reject_remote_mode_for_subcommand(remote, remote_auth_token_env, subcommand) -> anyhow::Result<()>` | Refuse `--remote` sur les sous-commandes non-TUI |
| `fn resolve_remote_endpoint(remote, remote_auth_token_env) -> std::io::Result<Option<RemoteAppServerEndpoint>>` | Résout et valide l'endpoint distant + bearer token |
| `fn loader_overrides_for_profile(profile_v2) -> anyhow::Result<LoaderOverrides>` | Construit `LoaderOverrides` à partir du profil v2 |
| `async fn run_debug_models_command(…)` | Dumpé le catalogue des modèles en JSON |
| `async fn run_debug_clear_memories_command(…)` | Vide la DB de mémoires et les répertoires |
| `async fn run_debug_trace_reduce_command(…)` | Rejoue et réduit un bundle de trace |
| `async fn run_debug_prompt_input_command(…)` | Dump le prompt model-visible en JSON |
| `async fn run_exec_server_command(…)` | Lance l'exec-server local ou enregistrement distant |
| `async fn enable_feature_in_config(feature: &str) -> anyhow::Result<()>` | Écrit `feature=true` dans `config.toml` |
| `async fn disable_feature_in_config(feature: &str) -> anyhow::Result<()>` | Écrit `feature=false` dans `config.toml` |
| `fn print_completion(cmd: CompletionCommand)` | Génère le script de complétion shell sur stdout |
| `fn confirm(prompt: &str) -> std::io::Result<bool>` | Invite de confirmation [y/N] sur stdin |

### 4.7 Types et fonctions du module `doctor`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct DoctorCommand` | **pub(crate)** | `--json`, `--summary`, `--all`, `--no-color`, `--ascii` |
| `struct DoctorReport` | privé | Rapport machine : `schema_version`, `generated_at`, `overall_status`, `coder_version`, `checks`. |
| `struct DoctorCheck` | privé | Un résultat : `id`, `category`, `status`, `summary`, `details`, `issues`, `remediation`, `duration_ms`. |
| `struct DoctorIssue` | privé | Cause/remède structuré : `severity`, `cause`, `measured?`, `expected?`, `remedy?`, `fields`. |
| `enum CheckStatus` | privé | `Ok`, `Warning`, `Fail` (Ord). |
| `struct JsonDoctorReport` | privé | Version JSON redactée du rapport (checks indexés par id). |
| `pub async fn run_doctor(command, root_config_overrides, interactive, arg0_paths)` | **pub(crate)** | Point d'entrée CLI de la commande doctor. |
| `fn run_sync_check(label, progress, f)` | privé | Exécute une vérification synchrone avec timing. |
| `async fn run_async_check(label, progress, future)` | privé | Exécute une vérification asynchrone avec heartbeat de progression. |

### 4.8 Types et fonctions du module `mcp_cmd`

| Symbole | Rôle |
|---------|------|
| `struct McpCli` | CLI principale : `config_overrides` + `McpSubcommand`. |
| `enum McpSubcommand` | `List(ListArgs)`, `Get(GetArgs)`, `Add(AddArgs)`, `Remove(RemoveArgs)`, `Login(LoginArgs)`, `Logout(LogoutArgs)`. |
| `struct AddArgs` / `AddMcpTransportArgs` / `AddMcpStdioArgs` / `AddMcpStreamableHttpArgs` | Parsing des arguments d'ajout (stdio ou HTTP streamable + OAuth). |
| `async fn McpCli::run(self, loader_overrides)` | Dispatch vers `run_list/get/add/remove/login/logout`. |
| `async fn perform_oauth_login_retry_without_scopes(…)` | Login OAuth avec retry sans scopes en cas de rejet. |
| `fn validate_server_name(name)` | Valide `[a-zA-Z0-9\-_]+`. |

### 4.9 Types et fonctions du module `plugin_cmd`

| Symbole | Rôle |
|---------|------|
| `struct PluginCli` | CLI principale : `config_overrides` + `PluginSubcommand`. |
| `enum PluginSubcommand` | `Add`, `List`, `Marketplace`, `Remove`. |
| `struct AddPluginArgs` | `PLUGIN[@MARKETPLACE]`, `--marketplace`. |
| `struct ListPluginsArgs` | `--marketplace`, `--json`, `--available`. |
| `struct RemovePluginArgs` | `PLUGIN[@MARKETPLACE]`, `--marketplace`. |
| `pub async fn run_plugin_add(overrides, args)` | Installe un plugin depuis un marketplace. |
| `pub async fn run_plugin_list(overrides, args)` | Liste les plugins installés / disponibles. |
| `pub async fn run_plugin_remove(overrides, args)` | Désinstalle un plugin. |
| `struct JsonPluginListOutput` / `JsonPluginListEntry` / `JsonPluginSource` | Sortie JSON structurée pour `plugin list --json`. |
| `pub(crate) fn configured_marketplace_snapshot_issues(…)` | Vérifie la cohérence des snapshots de marketplace configurés. |

### 4.10 Types du module `remote_control_cmd`

| Symbole | Rôle |
|---------|------|
| `struct RemoteControlCommand` | `--json` + `RemoteControlSubcommand?`. |
| `enum RemoteControlSubcommand` | `Start`, `Stop`. |
| `struct RemoteControlStartJsonOutput` | Sérialisation JSON du résultat (`mode`, `status`, `serverName`, `environmentId`, `timedOut`, `daemon?`). |
| `enum RemoteControlModeJson` | `Foreground`, `Daemon`. |
| `enum ForegroundStartupResult` | `Ready`, `Stopped`, `ReadyFailed`, `AppServerExited`. |
| `pub(crate) async fn run(command, arg0_paths, root_config_overrides)` | Dispatch start/stop/foreground. |

### 4.11 Module `debug_sandbox` (types internes)

| Symbole | Rôle |
|---------|------|
| `enum SandboxType` | `Seatbelt` (macOS), `Landlock`, `Windows`. |
| `struct DebugSandboxConfigOptions` | `permissions_profile?`, `cwd?`, `managed_requirements_mode`, `loader_overrides`. |
| `enum ManagedRequirementsMode` | `Include`, `Ignore` — contrôle si les requirements managés sont chargés. |
| `mod windows_stdio_bridge` | (Windows) `spawn_input_forwarder`, `spawn_output_forwarder` — relais stdin/stdout/stderr vers la session sandbox Windows. |

### 4.12 Module `state_db_recovery`

| Symbole | Rôle |
|---------|------|
| `pub(crate) fn startup_error(err: &std::io::Error) -> Option<&LocalStateDbStartupError>` | Extrait l'erreur de démarrage SQLite depuis une `io::Error`. |
| `pub(crate) fn is_locked(detail: &str) -> bool` | Détecte "database is locked" / "database is busy". |
| `pub(crate) fn confirm_repair(startup_error) -> std::io::Result<bool>` | Demande confirmation à l'utilisateur avant réparation. |
| `pub(crate) async fn repair_files(startup_error) -> std::io::Result<Vec<PathBuf>>` | Sauvegarde et supprime les fichiers SQLite endommagés. |
| `pub(crate) fn print_repair_backups(backups)` | Affiche les chemins de sauvegarde. |
| `pub(crate) fn print_locked_guidance(startup_error)` | Message d'orientation pour base verrouillée. |
| `pub(crate) fn print_diagnostic_guidance(startup_error)` | Message d'orientation pour base endommagée non réparable automatiquement. |

### 4.13 Constantes / statiques

| Symbole | Module | Valeur / Rôle |
|---------|--------|---------------|
| `CHATGPT_LOGIN_DISABLED_MESSAGE` | `login` | Message affiché quand le login ChatGPT est désactivé par policy. |
| `API_KEY_LOGIN_DISABLED_MESSAGE` | `login` | Message affiché quand le login API key est désactivé. |
| `ACCESS_TOKEN_LOGIN_DISABLED_MESSAGE` | `login` | Message affiché quand le login access token est désactivé. |
| `LOGIN_SUCCESS_MESSAGE` | `login` | `"Successfully logged in"` |
| `OPENAI_BETA_HEADER` | `doctor` | `"OpenAI-Beta"` |
| `RESPONSES_WEBSOCKETS_V2_BETA_HEADER_VALUE` | `doctor` | `"responses_websockets=2026-02-06"` |
| `SLOW_CHECK_PROGRESS_THRESHOLD` | `doctor` | `Duration::from_secs(2)` |
| `SLOW_CHECK_PROGRESS_INTERVAL` | `doctor` | `Duration::from_secs(1)` |
| `NARROW_TERMINAL_COLUMNS` | `doctor` | `80` |
| `NARROW_TERMINAL_ROWS` | `doctor` | `24` |
| `FOREGROUND_SOCKET_CONNECT_TIMEOUT` | `remote_control_cmd` | `Duration::from_secs(10)` |
| `FOREGROUND_APP_SERVER_ABORT_TIMEOUT` | `remote_control_cmd` | `Duration::from_secs(1)` |

---

## 5. Diagramme d'architecture (modules et sous-commandes)

```mermaid
graph TD
    subgraph bin["binaire ailiance_coder"]
        MAIN["main.rs\nMultitoolCli · Subcommand\ncli_main · run_interactive_tui"]
        LIB["lib.rs\nSeatbeltCommand\nLandlockCommand\nWindowsCommand"]
    end

    subgraph cmds["modules de sous-commandes"]
        LOGIN["login.rs\nrun_login_with_chatgpt\nrun_login_with_api_key\nrun_login_with_device_code\nrun_logout · run_login_status"]
        SANDBOX["debug_sandbox.rs\nrun_command_under_seatbelt\nrun_command_under_landlock\nrun_command_under_windows_sandbox\nwindows_stdio_bridge"]
        DOCTOR["doctor.rs\nDoctorCommand · DoctorReport\nDoctorCheck · run_doctor\n~14 vérifications parallèles"]
        MCP["mcp_cmd.rs\nMcpCli · McpSubcommand\nAdd/Remove/List/Get\nLogin/Logout OAuth"]
        PLUGIN["plugin_cmd.rs\nPluginCli · PluginSubcommand\nAdd/List/Remove\nmarketplace_cmd.rs"]
        RCTRL["remote_control_cmd.rs\nRemoteControlCommand\nforeground · daemon"]
        APP["app_cmd.rs (macOS/Win)\nAppCommand\ndesktop_app/"]
        RECOVERY["state_db_recovery.rs\nstartup_error\nrepair_files"]
        EXIT["exit_status.rs\nhandle_exit_status"]
        WSL["wsl_paths.rs\nnormalize_for_wsl"]
    end

    subgraph delegated["crates déléguées"]
        TUI["coder-tui\nrun_main · TuiCli"]
        EXEC["coder-exec\nrun_main"]
        APPSRV["coder-app-server\nrun_main_with_transport_options"]
        MCPSRV["coder-mcp-server\nrun_main"]
        EXECSRV["coder-exec-server\nrun_main / run_remote_environment"]
        CLOUD["coder-cloud-tasks\nrun_main"]
        APPLY["coder-chatgpt\nrun_apply_command"]
        LOGINCRATE["coder-login\nrun_login_server\nrun_device_code_login"]
    end

    MAIN --> LOGIN & SANDBOX & DOCTOR & MCP & PLUGIN & RCTRL & RECOVERY
    MAIN -->|"None (TUI)"| TUI
    MAIN -->|"Exec / Review"| EXEC
    MAIN -->|"AppServer"| APPSRV
    MAIN -->|"McpServer"| MCPSRV
    MAIN -->|"ExecServer"| EXECSRV
    MAIN -->|"Cloud"| CLOUD
    MAIN -->|"Apply"| APPLY
    MAIN --> APP
    LIB --> SANDBOX
    LOGIN --> LOGINCRATE
    SANDBOX -->|"seatbelt/landlock/windows"| EXIT
```

---

## 6. Diagramme de démarrage et dispatch de sous-commande

```mermaid
flowchart TD
    A["main()"] -->|"arg0_dispatch_or_else"| B["cli_main(arg0_paths)"]
    B --> C["MultitoolCli::parse()"]
    C --> D{"subcommand?"}

    D -->|"None"| E["run_interactive_tui(TuiCli, remote?, …)"]
    E --> F["coder_tui::run_main"]
    F -->|"Ok(AppExitInfo)"| G["handle_app_exit"]
    G -->|"update_action?"| H["run_update_action"]
    F -->|"Err(LocalStateDbStartupError)"| I["state_db_recovery\nconfirm_repair → repair_files\n→ retry TUI"]

    D -->|"Exec"| J["coder_exec::run_main(ExecCli)"]
    D -->|"Review"| J
    D -->|"Resume / Fork"| K["finalize_*_interactive\n→ run_interactive_tui"]
    D -->|"Archive / Unarchive"| L["coder_tui::run_session_archive_command"]
    D -->|"Login"| M["login.rs — run_login_with_*"]
    D -->|"Logout"| N["login.rs — run_logout"]
    D -->|"Mcp"| O["mcp_cmd::McpCli::run"]
    D -->|"Plugin"| P["plugin_cmd::run_plugin_*"]
    D -->|"McpServer"| Q["coder_mcp_server::run_main"]
    D -->|"AppServer None"| R["coder_app_server::run_main_with_transport_options"]
    D -->|"AppServer Daemon"| S["coder_app_server_daemon::run/bootstrap/…"]
    D -->|"RemoteControl"| T["remote_control_cmd::run"]
    D -->|"Doctor"| U["doctor::run_doctor"]
    D -->|"Sandbox"| V["debug_sandbox::run_command_under_*"]
    D -->|"Debug"| W["run_debug_*_command"]
    D -->|"Cloud"| X["coder_cloud_tasks::run_main"]
    D -->|"Apply"| Y["coder_chatgpt::run_apply_command"]
    D -->|"ExecServer"| Z["coder_exec_server::run_main\nou run_remote_environment"]
    D -->|"Features"| AA["enable/disable_feature_in_config\nou liste FEATURES"]
    D -->|"Update"| BB["run_update_command → run_update_action"]
    D -->|"Completion"| CC["clap_complete::generate"]
```

---

## 7. Diagramme de séquence : session interactive (cli → TUI → app-server)

```mermaid
sequenceDiagram
    participant User as "utilisateur (terminal)"
    participant Main as "main.rs / cli_main"
    participant TUI as "coder-tui run_main"
    participant AppSrv as "coder-app-server"
    participant StateDB as "coder-state (SQLite)"

    User->>Main: ailiance_coder [--remote ws://...] [PROMPT]
    Main->>Main: MultitoolCli::parse()
    Main->>Main: resolve_remote_endpoint()
    Main->>TUI: run_main(TuiCli, arg0_paths, LoaderOverrides, remote_endpoint?)

    TUI->>StateDB: ouvrir base SQLite locale
    alt "Erreur SQLite"
        StateDB-->>TUI: LocalStateDbStartupError
        TUI-->>Main: Err(io::Error wrapping LocalStateDbStartupError)
        Main->>User: "Coder couldn't start – database damaged"
        Main->>User: "Repair now? [y/N]"
        User->>Main: "y"
        Main->>Main: state_db_recovery::repair_files()
        Main->>TUI: run_main() (2e tentative)
    end

    TUI->>AppSrv: démarrer app-server interne (ou connexion distante)
    AppSrv-->>TUI: prêt (SessionId)
    TUI->>User: rendu TUI (ratatui)

    alt "Prompt passé en argument"
        TUI->>AppSrv: Op::UserInput(prompt)
        AppSrv-->>TUI: EventMsg::TurnStarted
        AppSrv-->>TUI: EventMsg::AgentMessage / ExecCommandBegin/End / PatchApply…
        AppSrv-->>TUI: EventMsg::TurnComplete (TokenUsage)
    else "Mode interactif"
        loop "chaque message utilisateur"
            User->>TUI: entrée clavier
            TUI->>AppSrv: Op::UserInput
            AppSrv-->>TUI: EventMsg::* (streaming)
            TUI->>User: rendu TUI mis à jour
        end
    end

    User->>TUI: Ctrl-C / exit
    TUI-->>Main: Ok(AppExitInfo { exit_reason, token_usage, thread_id, update_action? })
    Main->>Main: handle_app_exit()
    Main->>User: "To continue this session, run ailiance_coder resume ..."
    alt "update_action présente"
        Main->>Main: run_update_action()
        Main->>User: "Updating Coder via ..."
    end
```

---

## 8. Points d'attention

- **`main.rs` est très dense (~3 773 lignes)** : il concentre la déclaration de
  l'intégralité des types clap (26 variantes de sous-commandes, ~20 structs
  d'arguments), la logique de dispatch et une série de fonctions helpers. La
  navigation nécessite de chercher par variante (`Subcommand::*`).

- **Dépendance croisée cli ↔ tui** : `coder-cli` consomme `TuiCli` et
  `coder_tui::run_main` ; `coder-tui` remonte `LocalStateDbStartupError` que
  `coder-cli` intercepte pour proposer une réparation automatique. Les deux
  crates sont donc couplées dans la boucle de démarrage TUI.

- **`HostSandboxArgs` est un alias de type conditionnel** : selon la plateforme
  cible (`cfg`), `Sandbox` pointe vers `SeatbeltCommand`, `LandlockCommand` ou
  `WindowsCommand`. Clap parse la même sous-commande `sandbox` mais avec des
  flags légèrement différents par OS.

- **`--strict-config` n'est pas universel** : il est syntaxiquement accepté au
  niveau racine (pour le TUI et `exec`), mais post-parse rejeté explicitement
  pour la plupart des sous-commandes de configuration
  (`unsupported_subcommand_name_for_strict_config`).

- **`--profile` est limité aux commandes runtime** : `profile_v2_for_subcommand`
  valide que `--profile` n'est passé qu'à `exec`, `review`, `resume`, `fork`,
  `archive`, `mcp`, `sandbox` et `debug prompt-input`. Les commandes de gestion
  de configuration comme `features` ou `login` le rejettent explicitement.

- **OAuth MCP avec retry sans scopes** : `perform_oauth_login_retry_without_scopes`
  implémente un pattern de compatibilité ascendante — si le provider MCP rejette
  une requête avec des scopes découverts, la fonction relance le flow OAuth sans
  scopes. Ce comportement préserve la compatibilité avec les vieux providers.

- **Récupération SQLite au démarrage** : la boucle `run_interactive_tui` intercepte
  les erreurs `LocalStateDbStartupError`, distingue le cas de base verrouillée
  (lock contention → guidance sans réparation) du cas de base endommagée
  (proposer backup + reconstruction). Un maximum d'une tentative de réparation
  automatique est fait (`attempted_repair`).

- **Sandbox Windows** : la sous-commande `sandbox` sur Windows détecte d'abord si
  les arguments correspondent à `sandbox setup` (parsing custom dans
  `sandbox_setup::parse_setup_command`) avant de tomber dans le flux sandbox
  standard. Le mode Windows utilise un stdio bridge thread-based dédié
  (`windows_stdio_bridge`) pour éviter les problèmes de blocage sur les canaux
  Tokio.

- **Sécurité exec-server remote** : `validate_api_key_remote_host` restreint
  l'authentification par API key pour `exec-server --remote` aux domaines HTTPS
  `openai.com`/`openai.org` et aux hôtes loopback HTTP, protégeant contre les
  exfiltrations de clé vers des hôtes tiers.

- **Logging login isolé** : `init_login_file_logging` installe un subscriber
  tracing distinct, ciblé uniquement sur `coder_cli`, `coder_core` et
  `coder_login`, écrivant dans `$AILIANCE_CODER_HOME/logs/coder-login.log` avec
  droits `0o600` (Unix). Ceci évite de coupler le logging de la commande `coder login`
  à la pile TUI complète.
