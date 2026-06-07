# coder-hooks

> Moteur d'exécution des hooks utilisateur et plugin : découverte, sélection,
> dispatch des commandes shell, parsing des sorties, et gestion de l'état de
> confiance. Implémente les 10 événements du cycle de vie agent (PreToolUse,
> PermissionRequest, PostToolUse, PreCompact, PostCompact, SessionStart,
> UserPromptSubmit, SubagentStart, SubagentStop, Stop).

| | |
|---|---|
| **Couche** | 9 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-hooks` est la couche d'orchestration complète du système de hooks.
Elle expose :

- **La façade `Hooks`** : point d'entrée unique pour preview et exécution de
  tous les événements hook. Construit à partir d'un `HooksConfig` au démarrage
  de session, puis utilisé de façon `Clone`able par les couches supérieures.
- **Le moteur `ClaudeHooksEngine`** (privé) : découverte au démarrage des
  handlers configurés (`config.toml` TOML, `hooks.json` JSON, plugins, managed
  requirements), puis exécution parallèle via `execute_handlers` avec timeout
  configurable (par défaut 600 s).
- **Les événements** (module `events`) : chaque type d'événement définit ses
  propres structs `*Request` / `*Outcome` et sa logique de parsing de la
  sortie du processus (exit code, stdout JSON, stderr).
- **La découverte** (`engine::discovery`) : parcours des couches de config dans
  l'ordre de précédence, validation des matchers regex, calcul du hash de
  confiance, fusion de l'état activé/désactivé.
- **Le parsing de sortie** (`engine::output_parser`) : désérialisation du JSON
  stdout des commandes hook vers des structs internes par événement.
- **Le schéma JSON** (`schema`) : types wire sérialisés en stdin de chaque
  commande et en JSON Schema pour les fixtures générées dans `schema/generated/`.
- **Le déversement de sortie** (`output_spill`) : les contextes additionnels
  dépassant 2 500 tokens sont écrits sur disque (`$TMPDIR/hook_outputs/`) et
  remplacés par un aperçu tête/queue avec chemin vers le fichier complet.
- **La notification legacy** (`legacy_notify`) : compatibilité avec la config
  `notify` pré-hooks via un `Hook` `AfterAgent` qui appelle un argv en fire-and-forget.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas les politiques de sandbox ni les approbations
  (domaine de `coder-protocol` et `coder-sandboxing`).
- Elle n'expose pas de routes HTTP.
- Elle ne persiste pas l'état des hooks (délégué à `coder-config`).

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-config` — `ConfigLayerStack`, `HookEventsToml`, `HookHandlerConfig`,
    `MatcherGroup`, `HookStateToml`, `version_for_toml`.
  - `coder-plugin` — `PluginHookSource`, `PluginId`.
  - `coder-protocol` — `ThreadId`, `HookEventName`, `HookRunSummary`,
    `HookCompletedEvent`, `HookSource`, `HookTrustStatus`, `HookPromptFragment`,
    types d'items et de protocole.
  - `coder-utils-absolute-path` — `AbsolutePathBuf`.
  - `coder-utils-output-truncation` — `TruncationPolicy`, `approx_token_count`,
    `formatted_truncate_text`.
- **Dépendances externes notables** :
  - `anyhow` — résultat de `write_schema_fixtures`.
  - `chrono` — timestamps dans les résumés de run (`started_at`, `completed_at`).
  - `futures` — `FuturesUnordered` pour l'exécution parallèle des handlers.
  - `regex` — validation et matching des matchers.
  - `schemars` — génération de JSON Schema pour les fixtures.
  - `serde` / `serde_json` — sérialisation du stdin et parsing du stdout.
  - `tokio` — exécution asynchrone, fs (spill), process, timeout.
  - `tracing` — `warn!` lors des échecs d'écriture sur disque.
  - `uuid` (v4) — noms de fichiers uniques pour les déversements.
- **Crates dépendantes** :
  - `coder-app-server` — construit `HooksConfig` à partir de la config serveur.
  - `coder-core` — intègre `Hooks` dans le contexte d'exécution agent.
  - `coder-core-plugins` — fournit les `PluginHookSource` au moteur.
  - `coder-external-agent-migration` — utilise les déclarations de hooks plugin.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` | — | Façade `pub use`, constantes `HOOK_EVENT_NAMES`, fonctions utilitaires `hook_key` / `hook_event_key_label`. |
| `registry` | privé (`pub use` sélectif) | Structs `Hooks`, `HooksConfig`, `HookListOutcome` ; fonctions `list_hooks` et `command_from_argv`. |
| `engine/mod` | privé (`pub use HookListEntry`) | `ClaudeHooksEngine` et `CommandShell` ; orchestre découverte au démarrage et dispatch par événement avec spill. |
| `engine/discovery` | privé | `discover_handlers` : parcours des couches config (JSON, TOML, plugins, managed requirements), validation, calcul hash confiance. |
| `engine/dispatcher` | privé | `select_handlers` / `select_handlers_for_matcher_inputs` ; `execute_handlers` (parallèle, `FuturesUnordered`) ; `running_summary` / `completed_summary`. |
| `engine/command_runner` | privé | `run_command` : spawn processus shell, écriture stdin JSON, attente avec timeout, collecte stdout/stderr. |
| `engine/output_parser` | privé | `parse_*` par événement ; structs internes `*Output` ; `looks_like_json`. |
| `engine/schema_loader` | privé | Chargement paresseux des schémas JSON générés au démarrage (validation des fixtures). |
| `engine/mod_tests` | privé (`#[cfg(test)]`) | Tests d'intégration du moteur. |
| `events/mod` | privé | Réexporte les sous-modules événements. |
| `events/common` | `pub(crate)` | `SubagentHookContext`, helpers partagés (`matches_matcher`, `matcher_inputs`, `append_additional_context`, `serialization_failure_hook_events*`). |
| `events/pre_tool_use` | `pub` (via lib) | `PreToolUseRequest` / `PreToolUseOutcome` ; logique de rewriting d'input et de block. |
| `events/post_tool_use` | `pub` (via lib) | `PostToolUseRequest` / `PostToolUseOutcome` ; logique de stop et feedback. |
| `events/permission_request` | `pub` (via lib) | `PermissionRequestRequest` / `PermissionRequestOutcome` ; résolution conservatrice deny-wins. |
| `events/session_start` | `pub` (via lib) | `SessionStartRequest` / `SessionStartOutcome` / `SessionStartSource` / `StartHookTarget` ; couvre aussi SubagentStart. |
| `events/stop` | `pub` (via lib) | `StopRequest` / `StopOutcome` / `StopHookTarget` ; couvre aussi SubagentStop et `continuation_fragments`. |
| `events/compact` | `pub` (via lib) | `PreCompactRequest` / `PreCompactOutcome` / `PostCompactRequest` / `StatelessHookOutcome`. |
| `events/user_prompt_submit` | `pub` (via lib) | `UserPromptSubmitRequest` / `UserPromptSubmitOutcome`. |
| `config_rules` | privé (`pub use hook_states_from_stack`) | Lecture et fusion des états hook depuis les couches user/session-flags de la config. |
| `declarations` | privé (`pub use` sélectif) | `PluginHookDeclaration`, `plugin_hook_declarations` : métadonnées statiques des hooks plugin. |
| `schema` | privé (`pub use write_schema_fixtures`) | Structs wire command input/output avec `JsonSchema` ; `write_schema_fixtures`. |
| `legacy_notify` | privé (`pub use` sélectif) | `notify_hook`, `legacy_notify_json` : compatibilité config `notify` legacy. |
| `output_spill` | privé | `HookOutputSpiller` : gestion des contextes dépassant 2 500 tokens. |
| `output_spill_tests` | privé (`#[cfg(test)]`, `#[path]`) | Tests du déversement. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types par module

**`types` (via `lib.rs`)**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `type HookFn` | pub | `Arc<dyn Fn(&HookPayload) -> BoxFuture<HookResult> + Send + Sync>` |
| `enum HookResult` | pub | `Success`, `FailedContinue(Box<dyn Error>)`, `FailedAbort(Box<dyn Error>)` |
| `struct HookResponse` | pub | `hook_name: String`, `result: HookResult` |
| `struct Hook` | pub | `name: String`, `func: HookFn` ; méthode `execute(&self, payload) -> HookResponse` |
| `struct HookPayload` | pub | `session_id: ThreadId`, `cwd: AbsolutePathBuf`, `client?`, `triggered_at: DateTime<Utc>`, `hook_event: HookEvent` |
| `struct HookEventAfterAgent` | pub | `thread_id`, `turn_id`, `input_messages`, `last_assistant_message?` |
| `enum HookEvent` | pub | `AfterAgent { event: HookEventAfterAgent }` — utilisé par le chemin legacy `notify` |

**`registry`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct HooksConfig` | pub | Configuration d'initialisation : `legacy_notify_argv?`, `feature_enabled`, `bypass_hook_trust`, `config_layer_stack?`, `plugin_hook_sources`, `plugin_hook_load_warnings`, `shell_program?`, `shell_args` |
| `struct HookListOutcome` | pub | `hooks: Vec<HookListEntry>`, `warnings: Vec<String>` |
| `struct Hooks` | pub | Façade principale : `after_agent: Vec<Hook>` (legacy), `engine: ClaudeHooksEngine`. |

**`engine/mod`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct HookListEntry` | pub | Entrée découverte : `key`, `event_name`, `handler_type`, `matcher?`, `command?`, `timeout_sec`, `status_message?`, `source_path`, `source`, `plugin_id?`, `display_order`, `enabled`, `is_managed`, `current_hash`, `trust_status` |
| `struct CommandShell` | `pub(crate)` | `program: String`, `args: Vec<String>` ; shell utilisé pour les commandes hook |
| `struct ConfiguredHandler` | `pub(crate)` | Handler actif : `event_name`, `matcher?`, `command`, `timeout_sec`, `status_message?`, `source_path`, `source`, `display_order`, `env: HashMap<String,String>` |
| `struct ClaudeHooksEngine` | `pub(crate)` | `handlers`, `warnings`, `shell`, `output_spiller` ; opérations `preview_*` + `run_*` |

**`engine/dispatcher`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ParsedHandler<T>` | `pub(crate)` | `completed: HookCompletedEvent`, `data: T`, `completion_order: usize` |

**`engine/command_runner`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct CommandRunResult` | `pub(crate)` | `started_at`, `completed_at`, `duration_ms`, `exit_code?`, `stdout`, `stderr`, `error?` |

**`engine/output_parser`** — structs internes de parsing

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct UniversalOutput` | `pub(crate)` | `continue_processing`, `stop_reason?`, `suppress_output`, `system_message?` |
| `struct SessionStartOutput` | `pub(crate)` | `universal`, `additional_context?` |
| `struct PreToolUseOutput` | `pub(crate)` | `universal`, `block_reason?`, `additional_context?`, `updated_input?`, `invalid_reason?` |
| `enum PermissionRequestDecision` | `pub(crate)` | `Allow`, `Deny { message }` |
| `struct PermissionRequestOutput` | `pub(crate)` | `universal`, `decision?`, `invalid_reason?` |
| `struct PostToolUseOutput` | `pub(crate)` | `universal`, `should_block`, `reason?`, `invalid_block_reason?`, `additional_context?`, `invalid_reason?` |
| `struct UserPromptSubmitOutput` | `pub(crate)` | `universal`, `should_block`, `reason?`, `invalid_block_reason?`, `additional_context?` |
| `struct StopOutput` | `pub(crate)` | `universal`, `should_block`, `reason?`, `invalid_block_reason?` |
| `struct PreCompactOutput` | `pub(crate)` | `universal`, `invalid_reason?` |
| `struct StatelessHookOutput` | `pub(crate)` | `universal`, `invalid_reason?` |

**`events/common`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SubagentHookContext` | pub | `agent_id: String`, `agent_type: String` |

**`events/pre_tool_use`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct PreToolUseRequest` | pub | `session_id`, `turn_id`, `subagent?`, `cwd`, `transcript_path?`, `model`, `permission_mode`, `tool_name`, `matcher_aliases`, `tool_use_id`, `tool_input: Value` |
| `struct PreToolUseOutcome` | pub | `hook_events`, `should_block`, `block_reason?`, `additional_contexts`, `updated_input?` |

**`events/post_tool_use`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct PostToolUseRequest` | pub | Idem + `tool_response: Value` |
| `struct PostToolUseOutcome` | pub | `hook_events`, `should_stop`, `stop_reason?`, `additional_contexts`, `feedback_message?` |

**`events/permission_request`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct PermissionRequestRequest` | pub | `session_id`, `turn_id`, `subagent?`, `cwd`, `transcript_path?`, `model`, `permission_mode`, `tool_name`, `matcher_aliases`, `run_id_suffix`, `tool_input` |
| `enum PermissionRequestDecision` | pub | `Allow`, `Deny { message: String }` |
| `struct PermissionRequestOutcome` | pub | `hook_events`, `decision?` |

**`events/session_start`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum SessionStartSource` | pub | `Startup`, `Resume`, `Clear`, `Compact` ; méthode `as_str` |
| `struct SessionStartRequest` | pub | `session_id`, `cwd`, `transcript_path?`, `model`, `permission_mode`, `target: StartHookTarget` |
| `enum StartHookTarget` | pub | `SessionStart { source }`, `SubagentStart { turn_id, agent_id, agent_type }` |
| `struct SessionStartOutcome` | pub | `hook_events`, `should_stop`, `stop_reason?`, `additional_contexts` |

**`events/stop`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct StopRequest` | pub | `session_id`, `turn_id`, `cwd`, `transcript_path?`, `model`, `permission_mode`, `stop_hook_active`, `last_assistant_message?`, `target: StopHookTarget` |
| `enum StopHookTarget` | pub | `Stop`, `SubagentStop { agent_id, agent_type, agent_transcript_path? }` |
| `struct StopOutcome` | pub | `hook_events`, `should_stop`, `stop_reason?`, `should_block`, `block_reason?`, `continuation_fragments: Vec<HookPromptFragment>` |

**`events/compact`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct PreCompactRequest` | pub | `session_id`, `turn_id`, `subagent?`, `cwd`, `transcript_path?`, `model`, `trigger: String` |
| `struct PostCompactRequest` | pub | Idem |
| `struct PreCompactOutcome` | pub | `hook_events`, `should_stop`, `stop_reason?` |
| `struct StatelessHookOutcome` | pub | `hook_events`, `should_stop`, `stop_reason?` |

**`events/user_prompt_submit`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct UserPromptSubmitRequest` | pub | `session_id`, `turn_id`, `subagent?`, `cwd`, `transcript_path?`, `model`, `permission_mode`, `prompt: String` |
| `struct UserPromptSubmitOutcome` | pub | `hook_events`, `should_stop`, `stop_reason?`, `additional_contexts` |

**`config_rules`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `fn hook_states_from_stack` | pub | Fusionne champ par champ les états hook depuis les couches user + session-flags |

**`declarations`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct PluginHookDeclaration` | pub | `key: String`, `event_name: HookEventName` |
| `fn plugin_hook_declarations` | pub | Produit les déclarations statiques depuis `&[PluginHookSource]` |

**`schema`** — structs wire `pub(crate)` (sélection des plus importantes)

| Symbole | Rôle |
|---------|------|
| `struct NullableString` | Wrapper `Option<String>` sérialisé transparent avec `JsonSchema` |
| `struct SubagentCommandInputFields` | `agent_id?`, `agent_type?` ; `From<Option<&SubagentHookContext>>` |
| `struct HookUniversalOutputWire` | Sortie universelle camelCase : `continue`, `stopReason?`, `suppressOutput`, `systemMessage?` |
| `struct PreToolUseCommandOutputWire` | Sortie PreToolUse : `universal`, `decision?`, `reason?`, `hookSpecificOutput?` |
| `struct PostToolUseCommandOutputWire` | Sortie PostToolUse : `universal`, `decision?`, `reason?`, `hookSpecificOutput?` |
| `struct PermissionRequestCommandOutputWire` | Sortie PermissionRequest : `universal`, `hookSpecificOutput?` |
| `struct PreCompactCommandOutputWire` / `PostCompactCommandOutputWire` | Sortie compact : `universal` uniquement |
| `struct SessionStartCommandOutputWire` / `SubagentStartCommandOutputWire` | Sortie session/subagent start : `universal`, `hookSpecificOutput?` |
| `struct StopCommandOutputWire` / `SubagentStopCommandOutputWire` | Sortie stop : `universal`, `decision?`, `reason?` |
| `struct UserPromptSubmitCommandOutputWire` | Sortie UserPromptSubmit : `universal`, `decision?`, `reason?`, `hookSpecificOutput?` |
| `struct PreToolUseCommandInput` | stdin PreToolUse : `session_id`, `turn_id`, `cwd`, `hook_event_name`, `model`, `permission_mode`, `tool_name`, `tool_input`, `tool_use_id` + champs subagent optionnels |
| `struct PostToolUseCommandInput` | stdin PostToolUse : idem + `tool_response` |
| `struct PermissionRequestCommandInput` | stdin PermissionRequest |
| `struct PreCompactCommandInput` / `PostCompactCommandInput` | stdin compact : `trigger` à la place de `tool_name` |
| `struct SessionStartCommandInput` | stdin SessionStart : `source` (startup/resume/clear/compact) |
| `struct SubagentStartCommandInput` | stdin SubagentStart : `agent_id`, `agent_type` |
| `struct StopCommandInput` | stdin Stop : `stop_hook_active`, `last_assistant_message?` |
| `struct SubagentStopCommandInput` | stdin SubagentStop : idem + `agent_transcript_path?` |
| `struct UserPromptSubmitCommandInput` | stdin UserPromptSubmit : `prompt` |

**`output_spill`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct HookOutputSpiller` | `pub(crate)` | `output_dir: AbsolutePathBuf` ; `maybe_spill_text`, `maybe_spill_texts`, `maybe_spill_prompt_fragments` |

**`legacy_notify`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `fn notify_hook(argv: Vec<String>) -> Hook` | pub | Crée un `Hook` `AfterAgent` fire-and-forget avec payload JSON en dernier argument argv |
| `fn legacy_notify_json(payload: &HookPayload) -> Result<String>` | pub | Sérialise un `HookPayload` en JSON `agent-turn-complete` legacy |

### 4.2 Fonctions publiques clés

| Signature | Module | Rôle |
|-----------|--------|------|
| `Hooks::new(config: HooksConfig) -> Self` | `registry` | Construit la façade : initialise le moteur et le hook legacy optionnel |
| `Hooks::dispatch(&self, payload: HookPayload) -> Vec<HookResponse>` | `registry` | Exécute les hooks legacy `AfterAgent` (séquentiellement, avec abort) |
| `Hooks::preview_*(&self, request) -> Vec<HookRunSummary>` | `registry` | Prévisualise les handlers sans les exécuter (pour rendu UI) |
| `Hooks::run_*(&self, request) -> *Outcome` | `registry` | Exécute les handlers et retourne l'outcome consolidé |
| `list_hooks(config: HooksConfig) -> HookListOutcome` | `registry` | Découverte sans exécution pour la commande `/hooks` |
| `command_from_argv(argv: &[String]) -> Option<Command>` | `registry` | Construit un `tokio::process::Command` depuis un argv |
| `hook_key(key_source, event_name, group_index, handler_index) -> String` | `lib` | Clé persistée `<source>:<event>:<group>:<handler>` |
| `hook_event_key_label(event_name: HookEventName) -> &'static str` | `lib` | Label snake_case d'un événement (`pre_tool_use`, etc.) |
| `hook_states_from_stack(stack: Option<&ConfigLayerStack>) -> HashMap<String, HookStateToml>` | `config_rules` | Fusion champ-par-champ des états depuis user + session-flags |
| `plugin_hook_declarations(sources: &[PluginHookSource]) -> Vec<PluginHookDeclaration>` | `declarations` | Métadonnées statiques des handlers plugin (sans état runtime) |
| `write_schema_fixtures(schema_root: &Path) -> anyhow::Result<()>` | `schema` | Régénère les JSON Schemas dans `schema/generated/` |
| `run_command(shell, handler, input_json, cwd) -> CommandRunResult` | `engine/command_runner` | Spawn + stdin JSON + wait avec timeout |
| `execute_handlers(shell, handlers, input_json, cwd, turn_id, parse) -> Vec<ParsedHandler<T>>` | `engine/dispatcher` | Exécution parallèle (`FuturesUnordered`) puis re-tri par ordre de configuration |
| `select_handlers(handlers, event_name, matcher_input) -> Vec<ConfiguredHandler>` | `engine/dispatcher` | Filtre par nom d'événement et matching du matcher (regex ou exact) |
| `select_handlers_for_matcher_inputs(handlers, event_name, inputs) -> Vec<ConfiguredHandler>` | `engine/dispatcher` | Idem pour plusieurs inputs (déduplication : un handler sélectionné au plus une fois) |
| `discover_handlers(config_layer_stack, plugin_sources, warnings, bypass_trust) -> DiscoveryResult` | `engine/discovery` | Découverte complète : layers config + plugins + managed requirements |

### 4.3 Constantes

| Symbole | Valeur / Rôle |
|---------|---------------|
| `HOOK_EVENT_NAMES: [&str; 10]` | Noms canoniques des 10 événements tels qu'ils apparaissent dans la config |
| `HOOK_EVENT_NAMES_WITH_MATCHERS: [&str; 8]` | Événements dont le champ `matcher` est interprété lors du dispatch |
| `HOOK_OUTPUTS_DIR: &str` _(privé)_ | `"hook_outputs"` — sous-dossier dans `$TMPDIR` pour les déversements |
| `HOOK_OUTPUT_TOKEN_LIMIT: usize` _(privé)_ | `2_500` — seuil de déversement en tokens approximatifs |

## 5. Diagramme d'architecture (modules et relations)

```mermaid
graph TD
    subgraph crate["crate coder_hooks"]
        LIB["lib.rs\nhook_key · hook_event_key_label\nHOOK_EVENT_NAMES"]

        subgraph facade["Façade publique"]
            HOOKS["registry.rs\nHooks · HooksConfig\nHookListOutcome\nlist_hooks · command_from_argv"]
        end

        subgraph engine_grp["Moteur (privé)"]
            ENG["engine/mod.rs\nClaudeHooksEngine\nCommandShell · HookListEntry"]
            DISC["engine/discovery.rs\ndiscover_handlers\nConfiguredHandler"]
            DISP["engine/dispatcher.rs\nexecute_handlers\nselect_handlers\nParsedHandler"]
            RUN["engine/command_runner.rs\nrun_command\nCommandRunResult"]
            PARSE["engine/output_parser.rs\nparse_pre_tool_use\nparse_permission_request\nparse_post_tool_use\n... (8 parse_* fn)"]
            SCHEMA_L["engine/schema_loader.rs\nchargement paresseux"]
        end

        subgraph events_grp["Événements (pub via lib)"]
            COMMON["events/common.rs\nSubagentHookContext\nmatches_matcher\nmatcher_inputs"]
            PRE["events/pre_tool_use.rs\nPreToolUseRequest\nPreToolUseOutcome"]
            POST["events/post_tool_use.rs\nPostToolUseRequest\nPostToolUseOutcome"]
            PERM["events/permission_request.rs\nPermissionRequestRequest\nPermissionRequestOutcome"]
            SESS["events/session_start.rs\nSessionStartRequest\nStartHookTarget"]
            STOP["events/stop.rs\nStopRequest · StopHookTarget\nStopOutcome"]
            COMPACT["events/compact.rs\nPreCompact/PostCompact"]
            UPS["events/user_prompt_submit.rs\nUserPromptSubmitRequest"]
        end

        subgraph support["Support"]
            CFGRULES["config_rules.rs\nhook_states_from_stack"]
            DECL["declarations.rs\nPluginHookDeclaration"]
            SCHEMA["schema.rs\nwire types + write_schema_fixtures"]
            SPILL["output_spill.rs\nHookOutputSpiller"]
            LEGACY["legacy_notify.rs\nnotify_hook · legacy_notify_json"]
            TYPES["types.rs\nHook · HookPayload · HookResult\nHookEvent · HookFn"]
        end
    end

    LIB --> HOOKS & TYPES & LEGACY & DECL & SCHEMA & CFGRULES
    HOOKS --> ENG
    ENG --> DISC & DISP & SPILL
    DISC --> CFGRULES
    DISP --> RUN & PARSE & COMMON
    PRE & POST & PERM & SESS & STOP & COMPACT & UPS --> COMMON
    PRE & POST & PERM & SESS & STOP & COMPACT & UPS --> DISP
    ENG --> PRE & POST & PERM & SESS & STOP & COMPACT & UPS
    PARSE --> SCHEMA
    SCHEMA --> SCHEMA_L

    crate -.->|"ConfigLayerStack\nHookEventsToml"| CFGEXT["coder-config"]
    crate -.->|"PluginHookSource"| PLUGEXT["coder-plugin"]
    crate -.->|"ThreadId · HookEventName\nHookCompletedEvent"| PROTOEXT["coder-protocol"]
    crate -.->|"AbsolutePathBuf"| PATHEXT["coder-utils-absolute-path"]
    crate -.->|"TruncationPolicy\napprox_token_count"| TRUNCEXT["coder-utils-output-truncation"]
```

## 6. Diagramme de flux (exécution d'un événement hook)

```mermaid
flowchart TD
    A["Appelant\n(ex: coder-core\napres un appel d'outil)"] -->|"run_pre_tool_use(PreToolUseRequest)"| B["Hooks::run_pre_tool_use"]
    B --> C["ClaudeHooksEngine::run_pre_tool_use"]
    C --> D["events/pre_tool_use::run(handlers, shell, request)"]
    D --> D1["select_handlers_for_matcher_inputs\n(filtre par event + matcher regex/exact)"]
    D1 -->|"aucun handler"| Z1["PreToolUseOutcome vide"]
    D1 -->|"handlers selectionnes"| D2["command_input_json\n(serialise PreToolUseCommandInput en stdin JSON)"]
    D2 -->|"erreur serialisation"| Z2["serialization_failure_outcome\n(HookRunStatus::Failed)"]
    D2 -->|"OK"| D3["execute_handlers (FuturesUnordered)\npour chaque handler en parallele"]
    D3 --> D4["run_command\n(spawn shell, stdin JSON, timeout)"]
    D4 --> D5["parse_completed\n(exit_code, stdout, stderr)"]
    D5 -->|"code 0 + JSON valide"| D6["parse_pre_tool_use\n(output_parser)"]
    D5 -->|"code 2 + stderr"| D7["should_block=true\nblock_reason=stderr"]
    D5 -->|"autre code"| D8["HookRunStatus::Failed"]
    D6 -->|"permissionDecision:deny"| D9["should_block=true"]
    D6 -->|"permissionDecision:allow\n+ updatedInput"| D10["updated_input = stdout JSON"]
    D6 -->|"invalid_reason"| D11["HookRunStatus::Failed"]
    D9 & D7 & D10 & D11 & D8 --> E["consolidation des resultats\n(should_block = any, latest updated_input)"]
    E --> F["maybe_spill_texts\n(HookOutputSpiller si > 2500 tokens)"]
    F --> G["PreToolUseOutcome\nhook_events · should_block · additional_contexts · updated_input"]
    G --> A
```

## 7. Diagramme de séquence (découverte des handlers au démarrage)

```mermaid
sequenceDiagram
    participant App as "Appelant (app-server / core)"
    participant Hooks as "Hooks::new(HooksConfig)"
    participant Engine as "ClaudeHooksEngine::new"
    participant Disc as "discovery::discover_handlers"
    participant Cfg as "config_rules::hook_states_from_stack"

    App->>Hooks: new(HooksConfig { config_layer_stack, plugin_hook_sources, ... })
    Hooks->>Engine: new(enabled, bypass_trust, config_layer_stack, plugins, shell)
    Engine->>Disc: discover_handlers(stack, plugins, warnings, bypass_trust)
    Disc->>Cfg: hook_states_from_stack(stack)
    Cfg-->>Disc: HashMap[key -> HookStateToml]
    loop "chaque couche (LowestPrecedenceFirst)"
        Disc->>Disc: load_hooks_json(hooks_config_folder)\n+ load_toml_hooks_from_layer(layer)
        note right of Disc: avertit si JSON + TOML present simultanement
        loop "chaque evenement + groupe"
            Disc->>Disc: matcher_pattern_for_event\n+ validate_matcher_pattern
            Disc->>Disc: command_hook_hash (hash normalise)\nhook_trust_status (Managed/Trusted/Modified/Untrusted)\nhook_enabled (managed || state != false)
            Disc->>Disc: si enabled && (bypass_trust || Managed/Trusted)\n→ push ConfiguredHandler\ntoujours push HookListEntry
        end
    end
    loop "chaque PluginHookSource"
        Disc->>Disc: inject PLUGIN_ROOT / PLUGIN_DATA env vars\nappend_hook_events(source=Plugin, is_managed=false)
    end
    Disc-->>Engine: DiscoveryResult { handlers, hook_entries, warnings }
    Engine-->>Hooks: ClaudeHooksEngine { handlers, warnings, shell, output_spiller }
    Hooks-->>App: Hooks { after_agent, engine }
```

## 8. Points d'attention

- **Deux chemins d'exécution coexistent** : le chemin legacy (`after_agent`,
  `HookEvent::AfterAgent`, dispatch séquentiel via `Hooks::dispatch`) et le
  chemin moderne (`ClaudeHooksEngine`, 10 événements, exécution parallèle,
  stdin JSON structuré). Le chemin legacy n'a pas de preview, pas de timeout,
  pas de spill — il est conservé uniquement pour la compatibilité config `notify`.

- **Trust model à quatre niveaux** : `Managed` (toujours actif), `Trusted`
  (hash connu), `Modified` (hash changé depuis la confiance), `Untrusted`
  (jamais approuvé). Seuls `Managed` et `Trusted` sont exécutés, sauf si
  `bypass_hook_trust` est vrai. L'état est persité dans la couche user config
  (`hooks.state.<key>.trusted_hash`), jamais dans les couches managed, project
  ou plugin.

- **Exécution parallèle mais résultat déterministe** : `execute_handlers` lance
  tous les handlers via `FuturesUnordered` (parallèle), mais retrie le tableau
  résultant par `configured_order` (index de déclaration). La sémantique
  `updated_input` utilise le `completion_order` pour résoudre les conflits —
  la commande qui se termine en dernier gagne.

- **Exit code 2 = signal sémantique** : pour `PreToolUse`, code 2 + stderr →
  block. Pour `PostToolUse`, code 2 + stderr → feedback modèle sans stop. Pour
  `Stop`/`SubagentStop`, code 2 + stderr → continuation_prompt (re-trigger de
  tour). Ce comportement diffère selon l'événement et doit être documenté côté
  utilisateur.

- **`PermissionRequest` : deny-wins** : si plusieurs handlers s'expriment,
  tout `Deny` court-circuite les `Allow` suivants. Un seul `Allow` sans aucun
  `Deny` retourne `Allow`. Champs `updatedInput`, `updatedPermissions` et
  `interrupt` dans la sortie `PermissionRequest` sont réservés et font échouer
  le handler.

- **Matchers à trois modes** : vide ou `"*"` → match-all ; chaîne
  alphanumérique + `_` + `|` → exact (split sur `|`) ; tout autre chaîne →
  regex compilé. Un matcher invalide est ignoré (avec warning) pour
  `UserPromptSubmit` et `Stop` ; il est rejeté (handler ignoré, warning)
  pour les autres événements.

- **JSON Schema générés** : les 11 paires input/output de `schema/generated/`
  sont produites par `write_schema_fixtures` (binaire `write_hooks_schema_fixtures`).
  Ces fichiers sont versionnés pour garantir la stabilité du contrat wire entre
  versions. `schema_loader::generated_hook_schemas()` les charge paresseusement
  au démarrage du moteur pour validation optionnelle.

- **`SubagentStart` ignore `continue:false`** : contrairement à `SessionStart`,
  un hook `SubagentStart` qui retourne `continue:false` est silencieusement
  traité comme un contexte additionnel. Le comportement est volontaire et testé
  (`subagent_start_continue_false_is_ignored`).
