# coder-protocol

> Crate pivot du workspace : définit le protocole de session client ↔ agent
> (modèle SQ/EQ avec `Op` et `EventMsg`) et tous les types partagés (items de
> conversation, sandbox/permissions, modèles, MCP, approbations, erreurs,
> encodage de sortie d'exécution, voix temps-réel).

| | |
|---|---|
| **Couche** | 3 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-protocol` est le **contrat partagé** entre le client (CLI, TUI, app-server)
et l'agent. Il expose :

- **Le protocole SQ/EQ** : `Submission` (requête client → agent via la file SQ)
  avec l'enum `Op` et `Event` (réponse agent → client via la file EQ) avec
  l'enum `EventMsg`.
- **Les politiques de sandbox** : `SandboxPolicy` (legacy haute-niveau) et
  `FileSystemSandboxPolicy` + `NetworkSandboxPolicy` (politique fine-granularité)
  avec résolution de chemins spéciaux (`:root`, `:workspace_roots`, `:tmpdir`…).
- **Les types de conversation** : items de tour (`TurnItem`), entrées utilisateur
  (`UserInput`), contenu de messages, citations mémoire, raisonnement.
- **Les identifiants** : `SessionId`, `ThreadId`, `AgentPath`, `ToolName` (tous
  basés sur `uuid::Uuid` v7).
- **Les erreurs** : `CoderErr` (enum thiserror exhaustif), `SandboxErr`,
  `UsageLimitReachedError`, messages UI tronqués.
- **L'encodage de sortie** : détection automatique d'encodage (`chardetng` +
  `encoding_rs`) pour les sorties shell Windows non-UTF-8.
- **Les types de configuration** : `config_types` (modes, personnalité, raison-
  nement), `openai_models`, `approvals`, `mcp`, `dynamic_tools`, `plan_tool`.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas la logique de session ni les outils.
- Elle n'effectue pas d'I/O réseau (sauf via `reqwest::StatusCode` dans les
  types d'erreur).
- Elle ne contient pas de handlers HTTP ni de CLI.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-async-utils` — `CancelErr` → `CoderErr::TurnAborted`.
  - `coder-execpolicy` — types de politique d'exécution référencés dans `approvals`.
  - `coder-network-proxy` — types de proxy réseau référencés dans `config_types`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf` omniprésent dans les types.
  - `coder-utils-image` — chargement d'images pour `UserInput::LocalImage`.
  - `coder-utils-string` — troncature de messages d'erreur UI.
- **Dépendances externes notables** :
  - `chardetng` + `encoding_rs` — détection et décodage d'encodage shell.
  - `chrono` — timestamps dans `UsageLimitReachedError`, `TokenUsage`.
  - `globset` — compilation de patterns glob dans `FileSystemSandboxPolicy`.
  - `icu_decimal`, `icu_locale_core`, `icu_provider`, `sys-locale` — formatage
    numérique localisé (`num_format`).
  - `quick-xml` — sérialisation/désérialisation des fragments `HookPrompt`.
  - `reqwest` — `StatusCode` dans les erreurs HTTP.
  - `schemars`, `serde`, `serde_json`, `serde_with` — sérialisation et schémas JSON.
  - `strum`, `strum_macros` — `Display` et `EnumIter` sur les enums.
  - `thiserror` — dérivation de `std::error::Error` sur `CoderErr`.
  - `tokio` — `JoinError` dans `CoderErr`.
  - `ts-rs` — génération de types TypeScript.
  - `uuid` (features `v4`, `v7`, `serde`) — `SessionId`, `ThreadId`.
  - `wildmatch` — matching de patterns dans `config_types`.
  - `landlock`, `seccompiler` (Linux uniquement) — variantes de `SandboxErr`.
- **Crates dépendantes** : pratiquement tout le workspace de haut niveau :
  `coder-core`, `coder-cli`, `coder-tui`, `coder-config`, `coder-app-server`,
  `coder-app-server-protocol`, `coder-app-server-client`, `coder-context-fragments`,
  `coder-tools`, `coder-exec`, `coder-hooks`, `coder-sandboxing`,
  `coder-linux-sandbox`, `coder-mcp-server`, `coder-otel`, `coder-analytics`,
  `coder-agent-identity`, `coder-cloud-config`, `coder-code-mode`,
  `coder-skills`, `coder-memories-read`, `coder-memories-write`,
  `coder-rollout`, et d'autres (~55 crates).

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare et réexporte tous les modules. |
| `protocol` | **pub** | Protocole SQ/EQ : `Submission`, `Op`, `Event`, `EventMsg`, constantes de tags, types de session temps-réel, `SandboxPolicy`, `WritableRoot`, `AskForApproval`, `ThreadSettingsOverrides`. |
| `permissions` | **pub** | Politique FS fine-granularité : `FileSystemSandboxPolicy`, `FileSystemPath`, `FileSystemSandboxEntry`, `ReadDenyMatcher`, fonctions de résolution. |
| `items` | **pub** | Items de tour structurés : `TurnItem` et ses variantes (`UserMessageItem`, `AgentMessageItem`, `FileChangeItem`, `McpToolCallItem`, etc.). |
| `error` | **pub** | Erreurs : `CoderErr`, `SandboxErr`, `Result<T>`, types d'erreur HTTP, `get_error_message_ui`. |
| `models` | **pub** | Permissions par commande : `SandboxPermissions`, `FileSystemPermissions`, `PermissionProfile`, `ResponseItem`, `ContentItem`, `ImageDetail`, etc. |
| `config_types` | **pub** | Types de configuration : `ModeKind`, `CollaborationMode`, `Personality`, `ReasoningSummary`, `Verbosity`, `ApprovalsReviewer`, `WindowsSandboxLevel`, etc. |
| `approvals` | **pub** | Types d'approbation : `ExecApprovalRequestEvent`, `ApplyPatchApprovalRequestEvent`, `GuardianAssessmentEvent`, `ElicitationRequestEvent`, `ExecPolicyAmendment`, etc. |
| `mcp` | **pub** | Types MCP : `RequestId`, `McpServerInfo`, `Tool`, `Resource`, `CallToolResult`, `ResourceContent`, etc. |
| `mcp_approval_meta` | **pub** | Métadonnées d'approbation MCP. |
| `dynamic_tools` | **pub** | Outils dynamiques : `DynamicToolSpec`, `DynamicToolCallRequest`, `DynamicToolResponse`, `DynamicToolCallOutputContentItem`. |
| `exec_output` | **pub** | Sortie d'exécution : `ExecToolCallOutput`, `StreamOutput`, `bytes_to_string_smart` (détection d'encodage). |
| `memory_citation` | **pub** | Citation de mémoires dans les messages agent. |
| `network_policy` | **pub** | Décision de politique réseau : `NetworkPolicyDecisionPayload`. |
| `num_format` | **pub** | Formatage numérique localisé : `format_with_separators`, `format_si_suffix`. |
| `openai_models` | **pub** | Types OpenAI : `ReasoningEffort`. |
| `parse_command` | **pub** | Commandes parsées : `ParsedCommand`. |
| `plan_tool` | **pub** | Types de l'outil de planification : `UpdatePlanArgs`. |
| `request_permissions` | **pub** | Demande de permissions : `RequestPermissionsEvent`, `RequestPermissionsArgs`, `RequestPermissionsResponse`. |
| `request_user_input` | **pub** | Demande d'entrée utilisateur : `RequestUserInputEvent`, `RequestUserInputResponse`. |
| `shell_environment` | **pub** | Variables d'environnement shell. |
| `user_input` | **pub** | Entrée utilisateur : `UserInput`, `TextElement`, `ByteRange`. |
| `account` | **pub** | Types de compte utilisateur. |
| `auth` | **pub** | Types d'authentification : `KnownPlan`, `PlanType`, `RefreshTokenFailedError`. |
| `agent_path` | privé (`pub use AgentPath`) | Chemin d'agent hiérarchique validé. |
| `session_id` | privé (`pub use SessionId`) | Identifiant de session UUID v7. |
| `thread_id` | privé (`pub use ThreadId`) | Identifiant de thread UUID v7. |
| `tool_name` | privé (`pub use ToolName`) | Nom d'outil avec namespace optionnel. |
| `error_tests`, `exec_output_tests` | privé (`#[cfg(test)]`) | Tests des modules `error` et `exec_output`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types sélectionnés par module (structs / enums / traits)

**`protocol`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Submission` | pub | Entrée de file SQ : `id`, `op: Op`, `client_user_message_id?`, `trace?`. |
| `enum Op` | pub | 25+ variantes : `UserInput`, `ThreadSettings`, `ExecApproval`, `PatchApproval`, `ResolveElicitation`, `UserInputAnswer`, `RequestPermissionsResponse`, `DynamicToolResponse`, `RefreshMcpServers`, `Compact`, `SetThreadMemoryMode`, `ThreadRollback`, `Review`, `Shutdown`, `RunUserShellCommand`, `RealtimeConversation*`… |
| `struct Event` | pub | Entrée de file EQ : `id`, `msg: EventMsg`. |
| `enum EventMsg` | pub | 60+ variantes : `TurnStarted`, `TurnComplete`, `AgentMessage`, `ExecCommandBegin/End`, `PatchApply*`, `McpToolCall*`, `GuardianAssessment`, `HookStarted/Completed`, `Collab*`, `Realtime*`… |
| `enum SandboxPolicy` | pub | `DangerFullAccess`, `ReadOnly`, `ExternalSandbox`, `WorkspaceWrite`. |
| `struct WritableRoot` | pub | Racine inscriptible + sous-chemins en lecture seule + noms de métadonnées protégés. |
| `enum AskForApproval` | pub | `UnlessTrusted`, `OnFailure`, `OnRequest` (défaut), `Granular(GranularApprovalConfig)`, `Never`. |
| `struct GranularApprovalConfig` | pub | `sandbox_approval`, `rules`, `skill_approval`, `request_permissions`, `mcp_elicitations`. |
| `enum NetworkAccess` | pub | `Restricted` (défaut), `Enabled`. |
| `struct ThreadSettingsOverrides` | pub | Overrides persistants de session (cwd, sandbox, modèle, effort, mode collaboration…). |
| `struct TurnEnvironmentSelection` | pub | `environment_id`, `cwd`. |
| `struct GitSha(String)` | pub | SHA Git newtype. |
| `struct W3cTraceContext` | pub | `traceparent?`, `tracestate?` (propagation W3C). |
| `enum RealtimeVoice` | pub | 19 voix : `Alloy`, `Ash`, `Ballad`, `Coral`, `Cove`, `Echo`… |
| `struct RealtimeVoicesList` | pub | Listes v1/v2 + voix par défaut. |
| `enum RealtimeEvent` | pub | Événements temps-réel (audio, transcription, handoff…). |
| `enum HookEventName` | pub | `PreToolUse`, `PermissionRequest`, `PostToolUse`, `PreCompact`, `PostCompact`, `SessionStart`, `UserPromptSubmit`, `SubagentStart/Stop`, `Stop`… |
| `struct HookRunSummary` | pub | Résumé d'exécution d'un hook (statut, durée, entrées). |
| `enum CoderErrorInfo` | pub | Classification d'erreur côté protocole (code-gen TS). |
| `struct TokenUsageInfo` | pub | Agrégat de tokens (total + dernier tour). |
| `struct TokenUsage` | pub | `input_tokens`, `output_tokens`, `cached_input_tokens`, `context_window_tokens?`. |
| `enum InitialHistory` | pub | Historique initial d'un thread (rollout, événements legacy). |
| `enum AgentStatus` | pub | Statut de l'agent pour le UI. |
| `struct AdditionalContextEntry` | pub | Contexte client supplémentaire typé (`Untrusted`/`Application`). |
| `enum ThreadMemoryMode` | pub | `Enabled`, `Disabled`. |
| `struct InterAgentCommunication` | pub | Message inter-agents (auteur, destinataire, contenu, `trigger_turn`). |

**`permissions`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct FileSystemSandboxPolicy` | pub | Politique FS : `kind`, `glob_scan_max_depth?`, `entries`. |
| `enum FileSystemSandboxKind` | pub | `Restricted` (défaut), `Unrestricted`, `ExternalSandbox`. |
| `struct FileSystemSandboxEntry` | pub | `path: FileSystemPath`, `access: FileSystemAccessMode`. |
| `enum FileSystemPath` | pub | `Path { path }`, `GlobPattern { pattern }`, `Special { value }`. |
| `enum FileSystemSpecialPath` | pub | `Root`, `Minimal`, `ProjectRoots { subpath? }`, `Tmpdir`, `SlashTmp`, `Unknown`. |
| `enum FileSystemAccessMode` | pub | `Read`, `Write`, `Deny` (alias `none`). Ord: `Deny > Write > Read`. |
| `enum NetworkSandboxPolicy` | pub | `Restricted` (défaut), `Enabled`. |
| `struct ReadDenyMatcher` | pub | Matcher runtime pour entrées `Deny` (exactes + glob). |
| `const PROTECTED_METADATA_PATH_NAMES` | pub | `[".git", ".agents", ".ailiance_coder"]`. |

**`items`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum TurnItem` | pub | `UserMessage`, `HookPrompt`, `AgentMessage`, `Plan`, `Reasoning`, `WebSearch`, `ImageView`, `ImageGeneration`, `FileChange`, `McpToolCall`, `ContextCompaction`. |
| `struct UserMessageItem` | pub | `id`, `client_id?`, `content: Vec<UserInput>`. |
| `struct AgentMessageItem` | pub | `id`, `content: Vec<AgentMessageContent>`, `phase?`, `memory_citation?`. |
| `struct FileChangeItem` | pub | `id`, `changes: HashMap<PathBuf, FileChange>`, `status?`, `auto_approved?`, `stdout?`, `stderr?`. |
| `struct McpToolCallItem` | pub | `id`, `server`, `tool`, `arguments`, `status`, `result?`, `error?`, `duration?`. |
| `struct HookPromptItem` | pub | `id`, `fragments: Vec<HookPromptFragment>`. |

**`error`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum CoderErr` | pub | ~25 variantes : `TurnAborted`, `Stream`, `ContextWindowExceeded`, `Sandbox(SandboxErr)`, `UsageLimitReached`, `RetryLimit`, `RefreshTokenFailed`, `ConnectionFailed`, `ResponseStreamFailed`, `Fatal`, `Io`, `Json`, `TokioJoin`… |
| `enum SandboxErr` | pub | `Denied`, `Timeout`, `Signal(i32)`, `LandlockRestrict`; `SeccompInstall`/`SeccompBackend` (Linux); `LandlockRuleset`/`LandlockPathFd` (Linux). |
| `type Result<T>` | pub | `std::result::Result<T, CoderErr>`. |
| `struct UsageLimitReachedError` | pub | `plan_type?`, `resets_at?`, `rate_limits?`, `promo_message?`, `rate_limit_reached_type?`. |
| `struct UnexpectedResponseError` | pub | `status`, `body`, `url?`, `cf_ray?`, `request_id?`, erreurs d'identité. |
| `struct RetryLimitReachedError` | pub | `status`, `request_id?`. |
| `struct ConnectionFailedError` | pub | `source: reqwest::Error`. |
| `struct ResponseStreamFailed` | pub | `source: reqwest::Error`, `request_id?`. |
| `struct EnvVarError` | pub | `var`, `instructions?`. |
| `fn get_error_message_ui(e: &CoderErr) -> String` | pub | Message UI tronqué (2 Ko max). |

**`exec_output`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ExecToolCallOutput` | pub | `exit_code`, `stdout`, `stderr`, `aggregated_output`, `duration`, `timed_out`. |
| `struct StreamOutput<T>` | pub | `text: T`, `truncated_after_lines?`. |
| `fn bytes_to_string_smart(bytes: &[u8]) -> String` | pub | Détection + décodage automatique (UTF-8 → chardetng → encoding_rs → lossy). |
| `const WINDOWS_1252_PUNCT_BYTES: [u8; 8]` | privé | Octets de ponctuation Win-1252 (0x91–0x99). |

**Identifiants**

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct SessionId { uuid: Uuid }` | pub | `session_id` | UUID v7, sérialisé en String. Convertible depuis/vers `ThreadId`. |
| `struct ThreadId { uuid: Uuid }` | pub | `thread_id` | UUID v7, sérialisé en String. |
| `struct AgentPath(String)` | pub | `agent_path` | Chemin hiérarchique validé (`/root`, `/root/child`, `/morpheus`). |
| `struct ToolName { name, namespace? }` | pub | `tool_name` | Nom d'outil avec namespace optionnel, `Ord` par (namespace, name). |

**`user_input`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum UserInput` | pub | `Text { text, text_elements, … }`, `Image { image_url, detail? }`, `LocalImage { path, detail? }`. |
| `struct TextElement` | pub | `byte_range: ByteRange`, `placeholder?`. |
| `struct ByteRange` | pub | `start: usize`, `end: usize`. |
| `const MAX_USER_INPUT_TEXT_CHARS: usize` | pub | `1 << 20` (1 Mio). |

**`mcp`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum RequestId` | pub | `String(String)`, `Number(i64)`. |
| `struct McpServerInfo` | pub | Informations sur un serveur MCP. |
| `struct Tool` | pub | Spécification d'outil MCP. |
| `struct CallToolResult` | pub | Résultat d'appel d'outil MCP. |
| `enum ResourceContent` | pub | Contenu d'une ressource MCP. |

**`dynamic_tools`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct DynamicToolSpec` | pub | Spécification d'outil dynamique (non-MCP). |
| `struct DynamicToolCallRequest` | pub | Requête d'appel d'outil dynamique. |
| `struct DynamicToolResponse` | pub | Réponse à un appel d'outil dynamique. |
| `enum DynamicToolCallOutputContentItem` | pub | Item de sortie d'outil dynamique. |

### 4.2 Fonctions sélectionnées

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `SandboxPolicy::get_writable_roots_with_cwd(&self, cwd: &Path) -> Vec<WritableRoot>` | pub | `protocol` | Résout les racines inscriptibles (cwd, /tmp, $TMPDIR) avec sous-chemins protégés. |
| `SandboxPolicy::has_full_disk_write_access(&self) -> bool` | pub | `protocol` | Vrai pour `DangerFullAccess` et `ExternalSandbox`. |
| `WritableRoot::is_path_writable(&self, path: &Path) -> bool` | pub | `protocol` | Vérifie qu'un chemin est sous la racine et non dans un sous-chemin protégé. |
| `InterAgentCommunication::to_response_input_item(&self) -> ResponseInputItem` | pub | `protocol` | Sérialise un message inter-agents comme item assistant (phase `Commentary`). |
| `Op::kind(&self) -> &'static str` | pub | `protocol` | Nom de variante pour logging/métriques. |
| `FileSystemSandboxPolicy::get_writable_roots_with_cwd(&self, cwd: &Path) -> Vec<WritableRoot>` | pub | `permissions` | Résolution complète avec carve-outs lire-seul et noms de métadonnées protégés. |
| `FileSystemSandboxPolicy::to_legacy_sandbox_policy(&self, …) -> io::Result<SandboxPolicy>` | pub | `permissions` | Conversion vers l'ancien modèle pour les runtimes ne supportant pas encore la politique FS directe. |
| `FileSystemSandboxPolicy::needs_direct_runtime_enforcement(&self, …) -> bool` | pub | `permissions` | Détecte si la politique requiert un enforcement direct (non couvrable par legacy). |
| `ReadDenyMatcher::is_read_denied(&self, path: &Path) -> bool` | pub | `permissions` | Vérifie un chemin contre les entrées `Deny` exactes + patterns glob. |
| `is_protected_metadata_name(name: &OsStr) -> bool` | pub | `permissions` | Vérifie si le nom est `.git`, `.agents` ou `.ailiance_coder`. |
| `bytes_to_string_smart(bytes: &[u8]) -> String` | pub | `exec_output` | Détection chardetng + décodage encoding_rs, avec correctif IBM866→Win-1252. |
| `format_with_separators(n: i64) -> String` | pub | `num_format` | Formatage numérique localisé (séparateurs de milliers via ICU). |
| `format_si_suffix(n: i64) -> String` | pub | `num_format` | Suffixe SI (K, M, G…). |
| `get_error_message_ui(e: &CoderErr) -> String` | pub | `error` | Message tronqué (2 Ko) adapté à l'affichage UI. |
| `CoderErr::is_retryable(&self) -> bool` | pub | `error` | Classification retry vs fatal. |
| `CoderErr::to_coder_protocol_error(&self) -> CoderErrorInfo` | pub | `error` | Traduit vers le code d'erreur protocole (TS code-gen). |
| `AgentPath::join(&self, agent_name: &str) -> Result<Self, String>` | pub | `agent_path` | Construit un chemin enfant validé. |
| `AgentPath::resolve(&self, reference: &str) -> Result<Self, String>` | pub | `agent_path` | Résout un chemin relatif ou absolu depuis `self`. |
| `build_hook_prompt_message(fragments: &[HookPromptFragment]) -> Option<ResponseItem>` | pub | `items` | Sérialise des fragments de prompt hook en XML dans un `ResponseItem::Message`. |
| `parse_hook_prompt_message(…) -> Option<HookPromptItem>` | pub | `items` | Parse un `ResponseItem::Message` en `HookPromptItem` (désérialisation XML). |
| `project_roots_glob_pattern(subpath: &Path) -> String` | pub | `permissions` | Construit une URL de pattern glob projet-racine (`coder-project-roots://…`). |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `USER_INSTRUCTIONS_OPEN_TAG` | pub `const &str` | `protocol` | `"<user_instructions>"` |
| `USER_INSTRUCTIONS_CLOSE_TAG` | pub `const &str` | `protocol` | `"</user_instructions>"` |
| `ENVIRONMENT_CONTEXT_OPEN_TAG` | pub `const &str` | `protocol` | `"<environment_context>"` |
| `ENVIRONMENT_CONTEXT_CLOSE_TAG` | pub `const &str` | `protocol` | `"</environment_context>"` |
| `APPS_INSTRUCTIONS_OPEN_TAG` | pub `const &str` | `protocol` | `"<apps_instructions>"` |
| `SKILLS_INSTRUCTIONS_OPEN_TAG` | pub `const &str` | `protocol` | `"<skills_instructions>"` |
| `PLUGINS_INSTRUCTIONS_OPEN_TAG` | pub `const &str` | `protocol` | `"<plugins_instructions>"` |
| `COLLABORATION_MODE_OPEN_TAG` | pub `const &str` | `protocol` | `"<collaboration_mode>"` |
| `REALTIME_CONVERSATION_OPEN_TAG` | pub `const &str` | `protocol` | `"<realtime_conversation>"` |
| `USER_MESSAGE_BEGIN` | pub `const &str` | `protocol` | `"## My request for Coder:"` |
| `PROTECTED_METADATA_PATH_NAMES` | pub `const &[&str]` | `permissions` | `[".git", ".agents", ".ailiance_coder"]` |
| `MAX_USER_INPUT_TEXT_CHARS` | pub `const usize` | `user_input` | `1 << 20` (limite de texte utilisateur) |
| `PROJECT_ROOTS_GLOB_PATTERN_PREFIX` | privé `const &str` | `permissions` | `"coder-project-roots://"` |
| `ERROR_MESSAGE_UI_MAX_BYTES` | privé `const usize` | `error` | `2 * 1024` (taille max message UI) |
| `WINDOWS_1252_PUNCT_BYTES` | privé `const [u8; 8]` | `exec_output` | Octets de ponctuation Win-1252 (0x91–0x99) |
| `CLOUDFLARE_BLOCKED_MESSAGE` | privé `const &str` | `error` | Message d'accès bloqué Cloudflare |
| `UNEXPECTED_RESPONSE_BODY_MAX_BYTES` | privé `const usize` | `error` | `1000` |

### 4.4 API publique exportée (`pub use`)

Depuis `lib.rs` (réexports via `protocol.rs`) :

| Réexport | Source |
|----------|--------|
| `AgentPath` | `agent_path::AgentPath` |
| `SessionId` | `session_id::SessionId` |
| `ThreadId` | `thread_id::ThreadId` |
| `ToolName` | `tool_name::ToolName` |
| `ApplyPatchApprovalRequestEvent` | `approvals` |
| `ElicitationAction` | `approvals` |
| `ExecApprovalRequestEvent` | `approvals` |
| `ExecPolicyAmendment` | `approvals` |
| `GuardianAssessmentEvent` | `approvals` |
| `NetworkPolicyAmendment` | `approvals` |
| `FileSystemAccessMode` | `permissions` |
| `FileSystemPath` | `permissions` |
| `FileSystemSandboxEntry` | `permissions` |
| `FileSystemSandboxKind` | `permissions` |
| `FileSystemSandboxPolicy` | `permissions` |
| `FileSystemSpecialPath` | `permissions` |
| `NetworkSandboxPolicy` | `permissions` |
| `RequestPermissionsArgs` | `request_permissions` |
| `RequestUserInputEvent` | `request_user_input` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_protocol"]
        LIB["lib.rs\n(façade pub use)"]

        subgraph sq["Protocole SQ/EQ"]
            PROTO["protocol.rs\nOp · EventMsg · Submission · Event\nSandboxPolicy · WritableRoot\nAskForApproval · ThreadSettingsOverrides\nHook* · Realtime* · TokenUsage"]
        end

        subgraph perm["Permissions"]
            PERMS["permissions.rs\nFileSystemSandboxPolicy\nFileSystemPath · FileSystemSandboxEntry\nReadDenyMatcher · NetworkSandboxPolicy"]
        end

        subgraph items_mod["Items de tour"]
            ITEMS["items.rs\nTurnItem · UserMessageItem\nAgentMessageItem · FileChangeItem\nMcpToolCallItem · HookPromptItem"]
        end

        subgraph ids["Identifiants"]
            SESSION["session_id.rs\nSessionId (UUID v7)"]
            THREAD["thread_id.rs\nThreadId (UUID v7)"]
            AGENT["agent_path.rs\nAgentPath (hiérarchique)"]
            TOOL["tool_name.rs\nToolName (namespace+name)"]
        end

        subgraph err["Erreurs"]
            ERR["error.rs\nCoderErr · SandboxErr\nUsageLimitReachedError\nget_error_message_ui"]
        end

        subgraph exec["Sortie d'exécution"]
            EXEC["exec_output.rs\nExecToolCallOutput · StreamOutput\nbytes_to_string_smart"]
        end

        subgraph other["Autres modules"]
            MODELS["models.rs\nSandboxPermissions\nFileSystemPermissions\nPermissionProfile · ContentItem"]
            CONFIG["config_types.rs\nModeKind · CollaborationMode\nPersonality · ReasoningSummary"]
            APPROVALS["approvals.rs\nGuardianAssessmentEvent\nExecApprovalRequestEvent"]
            MCP["mcp.rs\nRequestId · Tool\nCallToolResult"]
            DYNTOOLS["dynamic_tools.rs\nDynamicToolSpec"]
            USERINPUT["user_input.rs\nUserInput · TextElement"]
            ACCOUNT["account.rs"]
            AUTH["auth.rs\nKnownPlan · PlanType"]
        end
    end

    LIB --> PROTO & PERMS & ITEMS & ids & err & exec & other

    PROTO -->|"uses"| PERMS
    PROTO -->|"uses"| ITEMS
    PROTO -->|"uses"| MODELS
    PROTO -->|"uses"| CONFIG
    PROTO -->|"uses"| APPROVALS
    PROTO -->|"uses"| MCP
    PROTO -->|"uses"| DYNTOOLS
    PROTO -->|"uses"| USERINPUT
    ERR -->|"uses"| AUTH

    crate -.->|"AbsolutePathBuf"| APB["coder-utils-absolute-path"]
    crate -.->|"bytes_to_string_smart"| CHARDET["chardetng + encoding_rs"]
    crate -.->|"num_format"| ICU["icu_decimal + sys-locale"]
    crate -.->|"glob matching"| GLOBSET["globset"]
    crate -.->|"hook XML"| XML["quick-xml"]
```

## 6. Diagramme de flux (cycle de vie d'un tour client ↔ agent)

```mermaid
flowchart TD
    A["Client"] -->|"Submission { id, op: Op::UserInput }"| SQ["File SQ"]
    SQ --> B["Agent — traite la soumission"]
    B --> C["Event { id, msg: EventMsg::TurnStarted }"]
    C --> EQ["File EQ → Client"]

    B --> D{"Approbation requise ?"}
    D -->|"oui"| E["EventMsg::ExecApprovalRequest\nou ApplyPatchApprovalRequest"]
    E --> EQ
    A -->|"Op::ExecApproval { decision }"| SQ

    D -->|"non / approuvé"| F["Exécution outil"]
    F --> G["EventMsg::ExecCommandBegin\nExecCommandOutputDelta*\nExecCommandEnd"]
    G --> EQ

    B --> H["EventMsg::AgentMessage\n(réponse texte)"]
    H --> EQ

    B --> I["EventMsg::TurnComplete\n(TokenCountEvent inclus)"]
    I --> EQ

    B -->|"erreur"| J["EventMsg::Error(ErrorEvent)"]
    J --> EQ
```

## 7. Diagramme de séquence (résolution d'un chemin FS dans `FileSystemSandboxPolicy`)

```mermaid
sequenceDiagram
    participant Caller as "coder-sandboxing ou coder-tools"
    participant Policy as "FileSystemSandboxPolicy"
    participant Resolver as "resolve_entry_path / resolve_file_system_special_path"
    participant Matcher as "ReadDenyMatcher"

    Caller->>Policy: can_write_path_with_cwd(path, cwd)
    Policy->>Policy: resolve_access_with_cwd(path, cwd)
    Policy->>Resolver: resolved_entries_with_cwd(cwd)
    loop "pour chaque entrée"
        Resolver->>Resolver: résoudre FileSystemPath\n(Path | Special | GlobPattern)
        note right of Resolver: ProjectRoots → cwd\nTmpdir → $TMPDIR\nSlashTmp → /tmp\nRoot → racine FS
    end
    Resolver-->>Policy: Vec(ResolvedFileSystemEntry)
    Policy->>Policy: max_by_key(specificité, access)\n→ FileSystemAccessMode

    alt "access.can_write()"
        Policy->>Policy: is_metadata_write_denied(path, cwd)
        Policy->>Policy: metadata_child_of_writable_root(...)
        alt "chemin sous métadonnée protégée"
            Policy->>Policy: has_explicit_write_entry_for_metadata_path(...)
            Policy-->>Caller: false (écriture bloquée)
        else "pas de protection"
            Policy-->>Caller: true (écriture autorisée)
        end
    else "access.can_read() ou Deny"
        Policy-->>Caller: false
    end

    Caller->>Matcher: ReadDenyMatcher::new(policy, cwd)
    Caller->>Matcher: is_read_denied(path)
    Matcher->>Matcher: normalized_and_canonical_candidates(path)
    Matcher->>Matcher: vérif. exact roots + glob matchers
    Matcher-->>Caller: bool
```

## 8. Points d'attention

- **`protocol.rs` est très dense (~5 600 lignes)** : il concentre à la fois le
  protocole SQ/EQ, toutes les structs d'événements, les politiques legacy de
  sandbox, les types hooks, le temps-réel et les rollouts. C'est volontaire
  (contrat unique) mais rend la navigation difficile.

- **Deux modèles de sandbox coexistent** : `SandboxPolicy` (legacy,
  `WorkspaceWrite`/`ReadOnly`/`DangerFullAccess`) et `FileSystemSandboxPolicy`
  (fine-granularité avec entrées, globs, tokens spéciaux). La migration n'est
  pas complète : `needs_direct_runtime_enforcement` détecte les cas où la
  politique FS nécessite un runtime qui ne supporte plus l'ancien modèle.

- **Tokens spéciaux `FileSystemSpecialPath::Unknown`** : introduit pour la
  compatibilité ascendante — les runtimes anciens ne doivent pas rejeter des
  tokens de config produits par une version plus récente. Cf. commentaire in-code.

- **Correctif IBM866 → Windows-1252** : `bytes_to_string_smart` contient un
  heuristique ciblé (octets 0x80–0x9F + texte ASCII adjacent) pour éviter que
  `chardetng` interprète des guillemets Windows comme du cyrillique dans les
  sorties shell VS Code.

- **`AgentPath` valide la hiérarchie** : seuls `/root`, `/root/<segments>` et
  `/morpheus` sont acceptés. Les noms de segments sont restreints à
  `[a-z0-9_]+` et `root`, `.`, `..` sont réservés.

- **`SessionId` ↔ `ThreadId` interconvertibles** : ils partagent la même
  représentation UUID interne et peuvent être convertis via `From`. La
  distinction est sémantique (session = connexion cliente, thread = fil de
  conversation).

- **`EventMsg` est `#[non_exhaustive]` via `Op`** : `Op` est marqué
  `#[non_exhaustive]` ; `EventMsg` ne l'est pas mais les variantes sont
  nombreuses et en croissance. Les clients doivent avoir un bras `_` dans leurs
  `match`.

- **`GranularApprovalConfig::allows_*` sont `const fn`** : optimisation
  permettant les vérifications d'approbation dans des contextes `const`.

- **Pas de doctests** (`doctest = false`) : les tests sont dans `error_tests.rs`
  et `exec_output_tests.rs` (modules `#[path = "…"]`), plus des `mod tests`
  inline dans `agent_path.rs`, `session_id.rs`, `thread_id.rs`, `items.rs`.
