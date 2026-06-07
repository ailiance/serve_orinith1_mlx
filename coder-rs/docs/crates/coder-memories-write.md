# coder-memories-write

> Pipeline d'écriture des mémoires Coder : extraction Phase 1 (résumé par rollout via LLM léger),
> consolidation Phase 2 (agent LLM réécrivant le workspace fichier de mémoires), gestion du
> workspace git-baseline, extensions et contrôle de débit.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-memories-write` implémente le **chemin d'écriture** du système de mémoires persistantes
de Coder. À chaque démarrage d'une session racine (non-éphémère, feature `MemoryTool` activée),
la crate déclenche en arrière-plan un pipeline en deux phases :

- **Phase 1 — Extraction** : pour chaque rollout (session passée) éligible, un modèle léger
  (`gpt-5.4-mini`, concurrence ≤ 8) analyse la conversation filtrée et produit un
  `raw_memory` Markdown + un `rollout_summary` + un `rollout_slug` optionnel. Les résultats
  sont persistés en base via `coder-state`.
- **Phase 2 — Consolidation** : un verrou global est acquis, le workspace mémoire (répertoire
  git-baseline) est synchronisé avec les sorties Phase 1, un diff git est produit, puis un
  sous-agent (`gpt-5.4`) est spawné avec un prompt détaillé pour réécrire `MEMORY.md`,
  `memory_summary.md` et les `skills/`. Le baseline git est ensuite réinitialisé.

**Ce que la crate ne fait PAS** :

- Elle ne lit pas les mémoires à l'exécution (c'est `coder-memories-read`).
- Elle ne gère pas le stockage SQL des rollouts ni les schémas DB (c'est `coder-state`).
- Elle n'expose pas d'API HTTP ni de CLI.
- Elle ne contient pas la logique de session elle-même (`coder-core`).

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-backend-client` — interrogation des rate-limits API backend.
  - `coder-config` — `MemoriesConfig`, `Constrained`, configuration globale.
  - `coder-core` — `CoderThread`, `ThreadManager`, `ModelClient`, `Prompt`, `RolloutRecorder`,
    `resolve_installation_id`, `build_turn_metadata_header`.
  - `coder-features` — `Feature::MemoryTool`, `Feature::SpawnCsv`, `Feature::Collab`, etc.
  - `coder-git-utils` — `ensure_git_baseline_repository`, `diff_since_latest_init`,
    `reset_git_repository`, `GitBaselineDiff`.
  - `coder-login` — `AuthManager`, `CoderAuth`, `originator`, `collect_auth_env_telemetry`.
  - `coder-otel` — `SessionTelemetry`, `Timer`, `TelemetryAuthMode`.
  - `coder-protocol` — `ThreadId`, `SessionId`, `TokenUsage`, `ReasoningEffort`, `ModelInfo`,
    `SandboxPolicy`, `AskForApproval`, `Op`, `UserInput`, `ResponseItem`, `ContentItem`,
    `RateLimitSnapshot`, `RateLimitWindow`, `AgentStatus`.
  - `coder-rollout` — `INTERACTIVE_SESSION_SOURCES`, `should_persist_response_item_for_memories`.
  - `coder-rollout-trace` — `InferenceTraceContext`.
  - `coder-secrets` — `redact_secrets` (appliqué avant tout envoi au modèle).
  - `coder-state` — `StateRuntime`, `Stage1JobClaim`, `Stage1Output`, `Stage1StartupClaimParams`,
    `Phase2JobClaimOutcome`.
  - `coder-terminal-detection` — `user_agent`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf`.
  - `coder-utils-output-truncation` — `truncate_text`, `TruncationPolicy`.
  - `coder-utils-template` — `Template` (rendu Mustache des prompts embarqués).
- **Dépendances externes notables** :
  - `anyhow` — propagation d'erreurs.
  - `chrono` — timestamps, calcul de rétention.
  - `futures` — `StreamExt`, `buffer_unordered` (parallélisme Phase 1).
  - `serde` / `serde_json` — sérialisation des sorties LLM et des rollout items.
  - `tokio` — runtime async, `fs`, `sync`, `time`.
  - `tracing` — logs structurés.
  - `uuid` — génération de `short_hash` dans les noms de fichiers.
- **Dépendances externes dev** :
  - `coder-models-manager`, `core_test_support`, `pretty_assertions`, `tempfile`, `wiremock`.
- **Crates dépendantes** : `coder-app-server`, `coder-cli`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les modules, réexporte l'API publique, définit les constantes internes (`artifacts`, `extension_resources`, `guard_limits`, `prompt_blocks`, `stage_one`, `stage_two`, `workspace_diff`), fonctions de chemin. |
| `control` | `pub(crate)` via réexport pub | Nettoyage du contenu des répertoires mémoire (commande "clear"). |
| `extensions/mod` | privé | Délégue à `ad_hoc` et réexporte `prune_old_extension_resources`. |
| `extensions/ad_hoc` | privé | Crée `memories/extensions/ad_hoc/instructions.md` si absent (seed). |
| `extensions/prune` | `pub` via réexport | Supprime les ressources d'extensions plus vieilles que 7 jours. |
| `guard` | `pub(crate)` | Vérifie les rate-limits backend avant de lancer la pipeline. |
| `metrics` | `pub(crate)` | Constantes de noms de métriques OTEL. |
| `phase1` | privé | Orchestration Phase 1 : claim jobs, sampling parallèle, persist résultats, purge stale. |
| `phase2` | privé | Orchestration Phase 2 : claim verrou global, sync workspace, diff, spawn agent, heartbeat, reset baseline. |
| `prompts` | `pub` via réexport | Rendu Mustache des templates embarqués (`consolidation.md`, `stage_one_input.md`). |
| `runtime` | `pub(crate)` | Contextes d'exécution : `MemoryStartupContext` (thread courant + telemetry + DB), `StageOneRequestContext` (paramètres de sampling), `SpawnedConsolidationAgent`. |
| `start` | `pub` via réexport | Point d'entrée : `start_memories_startup_task` — vérifie les conditions et lance le tokio task. |
| `storage` | `pub` via réexport | Reconstruction de `raw_memories.md` et synchronisation des fichiers `rollout_summaries/*.md`. |
| `workspace` | **`pub`** | Workspace git-baseline : `prepare_memory_workspace`, `memory_workspace_diff`, `write_workspace_diff`, `reset_memory_workspace_baseline`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `JobResult` | privé | `phase1` | Résultat d'un job Phase 1 : `JobOutcome` + `Option<TokenUsage>`. |
| `JobOutcome` | privé (`#[derive(Clone, Copy, Debug, Eq, PartialEq)]`) | `phase1` | `SucceededWithOutput`, `SucceededNoOutput`, `Failed`. |
| `Stats` | privé | `phase1` | Agrégat de compteurs pour les métriques Phase 1. |
| `StageOneOutput` | privé (`#[derive(Debug, Clone, Deserialize)]`) | `phase1` | Payload JSON du modèle Phase 1 : `raw_memory`, `rollout_summary`, `rollout_slug`. |
| `Claim` | privé (`#[derive(Debug, Clone, Default)]`) | `phase2` | Token d'ownership + watermark du job Phase 2. |
| `Counters` | privé (`#[derive(Debug, Clone, Default)]`) | `phase2` | Compteur `input` pour les métriques Phase 2. |
| `SpawnedConsolidationAgent` | `pub(crate)` | `runtime` | Handle sur l'agent de consolidation spawné : `thread_id` + `thread: Arc<CoderThread>`. |
| `StageOneRequestContext` | `pub(crate)` (`#[derive(Clone, Debug)]`) | `runtime` | Paramètres de sampling Phase 1 : `model_info`, `session_telemetry`, `reasoning_effort`, `reasoning_summary`, `service_tier`, `turn_metadata_header`. |
| `MemoryStartupContext` | `pub(crate)` | `runtime` | Contexte partagé de la pipeline startup : thread courant, `ThreadManager`, `AuthManager`, telemetry. |

### 4.2 Fonctions et méthodes

#### Publiques (réexportées depuis `lib.rs`)

| Signature | Module source | Rôle |
|-----------|---------------|------|
| `pub async fn clear_memory_roots_contents(coder_home: &Path) -> std::io::Result<()>` | `control` | Vide les répertoires `memories/` et `memories_extensions/` (refuse les symlinks). |
| `pub async fn prune_old_extension_resources(memory_root: &Path)` | `extensions/prune` | Supprime les fichiers `extensions/<name>/resources/*.md` antérieurs à 7 jours. |
| `pub fn build_consolidation_prompt(memory_root: &Path) -> String` | `prompts` | Rend le template `consolidation.md` avec les chemins et blocs d'extensions. |
| `pub fn build_stage_one_input_message(model_info: &ModelInfo, rollout_path: &Path, rollout_cwd: &Path, rollout_contents: &str) -> anyhow::Result<String>` | `prompts` | Rend le template `stage_one_input.md` avec troncature à 70 % de la fenêtre de contexte. |
| `pub fn start_memories_startup_task(thread_manager, auth_manager, thread_id, thread, config, source)` | `start` | Lance le tokio::spawn de la pipeline complète (Phase 1 + Phase 2). |
| `pub async fn rebuild_raw_memories_file_from_memories(root, memories, max) -> std::io::Result<()>` | `storage` | Reconstruit `raw_memories.md` depuis les sorties Phase 1 en base. |
| `pub fn rollout_summary_file_stem(memory: &Stage1Output) -> String` | `storage` | Calcule le stem de fichier `YYYY-MM-DDTHH-MM-SS-XXXX[-slug]` pour un rollout. |
| `pub async fn sync_rollout_summaries_from_memories(root, memories, max) -> std::io::Result<()>` | `storage` | Synchronise les fichiers `rollout_summaries/*.md` depuis les sorties Phase 1. |
| `pub fn memory_root(coder_home: &AbsolutePathBuf) -> AbsolutePathBuf` | `lib.rs` | Retourne `<coder_home>/memories`. |
| `pub fn rollout_summaries_dir(root: &Path) -> PathBuf` | `lib.rs` | Retourne `<root>/rollout_summaries`. |
| `pub fn memory_extensions_root(root: &Path) -> PathBuf` | `lib.rs` | Retourne `<root>/extensions`. |
| `pub fn raw_memories_file(root: &Path) -> PathBuf` | `lib.rs` | Retourne `<root>/raw_memories.md`. |
| `pub async fn ensure_layout(root: &Path) -> std::io::Result<()>` | `lib.rs` | Crée `rollout_summaries/` si absent. |

#### Module `workspace` (public)

| Signature | Rôle |
|-----------|------|
| `pub async fn prepare_memory_workspace(root: &Path) -> anyhow::Result<()>` | Initialise ou préserve le dépôt git-baseline ; supprime le diff précédent. |
| `pub async fn memory_workspace_diff(root: &Path) -> anyhow::Result<GitBaselineDiff>` | Supprime le diff stale et retourne le diff courant. |
| `pub async fn write_workspace_diff(root: &Path, diff: &GitBaselineDiff) -> anyhow::Result<()>` | Écrit `phase2_workspace_diff.md` avec le diff borné à 4 MiB. |
| `pub async fn reset_memory_workspace_baseline(root: &Path) -> anyhow::Result<()>` | Supprime le diff puis appelle `reset_git_repository`. |
| `pub(super) async fn remove_workspace_diff(root: &Path) -> anyhow::Result<()>` | Supprime `phase2_workspace_diff.md` (idempotent). |

#### `MemoryStartupContext` (pub(crate))

| Signature | Rôle |
|-----------|------|
| `pub(crate) fn new(thread_manager, auth_manager, thread_id, thread, config, source) -> Self` | Construit le contexte et initialise la `SessionTelemetry`. |
| `pub(crate) fn thread_id(&self) -> ThreadId` | Retourne l'id du thread courant. |
| `pub(crate) fn state_db(&self) -> Option<Arc<StateRuntime>>` | Retourne la DB d'état si disponible. |
| `pub(crate) fn counter(&self, name, inc, tags)` | Incrémente un compteur OTEL. |
| `pub(crate) fn histogram(&self, name, value, tags)` | Enregistre une valeur dans un histogramme OTEL. |
| `pub(crate) fn start_timer(&self, name) -> Option<coder_otel::Timer>` | Démarre un timer OTEL. |
| `pub(crate) async fn stage_one_request_context(&self, config, model_name, reasoning_effort) -> StageOneRequestContext` | Construit le contexte de sampling Phase 1 (résolution modèle + metadata). |
| `pub(crate) async fn stream_stage_one_prompt(&self, config, prompt, context) -> anyhow::Result<(String, Option<TokenUsage>)>` | Envoie le prompt au modèle Phase 1 et collecte la réponse en streaming. |
| `pub(crate) async fn spawn_consolidation_agent(&self, config, prompt) -> anyhow::Result<SpawnedConsolidationAgent>` | Crée un sous-thread de consolidation et lui soumet le prompt. |
| `pub(crate) async fn shutdown_consolidation_agent(&self, agent) -> anyhow::Result<()>` | Arrête proprement le thread de consolidation (timeout 10 s). |

#### `StageOneRequestContext` (pub(crate))

| Signature | Rôle |
|-----------|------|
| `pub(crate) fn start_timer(&self, name) -> Option<coder_otel::Timer>` | Délègue à `session_telemetry`. |
| `pub(crate) fn counter(&self, name, inc, tags)` | Idem. |
| `pub(crate) fn histogram(&self, name, value, tags)` | Idem. |

#### `phase1` (privé)

| Signature | Rôle |
|-----------|------|
| `pub async fn run(context: Arc<MemoryStartupContext>, config: Arc<Config>)` | Orchestre l'extraction Phase 1. |
| `pub async fn prune(context: &MemoryStartupContext, config: &Config)` | Purge les sorties Phase 1 obsolètes selon `max_unused_days`. |
| `pub fn output_schema() -> Value` | Retourne le schéma JSON strict pour la sortie du modèle Phase 1. |
| `async fn claim_startup_jobs(context, memories_config) -> Option<Vec<Stage1JobClaim>>` | Réclame les jobs éligibles depuis la DB. |
| `async fn build_request_context(context, config) -> StageOneRequestContext` | Construit le contexte de sampling. |
| `async fn run_jobs(context, config, claimed, stage_one_context) -> Vec<JobResult>` | Lance les jobs en parallèle (`buffer_unordered`). |
| `fn aggregate_stats(outcomes) -> Stats` | Agrège les résultats et l'usage de tokens. |
| `fn emit_metrics(context, counts)` | Émet les métriques OTEL Phase 1. |
| `mod job::run(context, config, claim, context) -> JobResult` | Exécute un job Phase 1 individuel. |
| `mod job::sample(...) -> anyhow::Result<(StageOneOutput, Option<TokenUsage>)>` | Charge le rollout, filtre, tronque, envoie au modèle. |
| `pub(super) fn serialize_filtered_rollout_response_items(items) -> Result<String>` | Filtre et sérialise les items de rollout (retire AGENTS.md, skills). |
| `fn sanitize_response_item_for_memories(item) -> Option<ResponseItem>` | Retire les messages `developer` et les fragments contextuels exclus. |
| `fn is_memory_excluded_contextual_user_fragment(content_item) -> bool` | Détecte les fragments AGENTS.md instructions et `<skill>` à exclure. |
| `fn matches_marked_fragment(text, start_marker, end_marker) -> bool` | Matching de marqueurs de début/fin (case-insensitive). |

#### `phase2` (privé — sélection des fonctions clés)

| Signature | Rôle |
|-----------|------|
| `pub async fn run(context: Arc<MemoryStartupContext>, config: Arc<Config>)` | Orchestre la consolidation Phase 2 en 10 étapes séquentielles. |
| `async fn sync_phase2_workspace_inputs(root, raw_memories) -> std::io::Result<()>` | Synchronise rollout summaries, `raw_memories.md` et prune extensions. |
| `mod job::claim(context, db) -> Result<Claim, &'static str>` | Tente d'acquérir le verrou global Phase 2. |
| `mod job::failed(context, db, claim, reason)` | Marque le job en échec + émet métrique. |
| `mod job::succeed(context, db, claim, watermark, outputs, reason) -> bool` | Marque le job en succès. |
| `mod agent::get_config(config) -> Option<Config>` | Construit la config sandboxée de l'agent consolidation. |
| `mod agent::get_prompt(root) -> Vec<UserInput>` | Construit le prompt de consolidation. |
| `mod agent::handle(context, claim, watermark, outputs, root, agent, timer)` | Gère le cycle de vie de l'agent (heartbeat + reset baseline + cleanup). |
| `mod agent::loop_agent(db, token, thread_id, thread) -> AgentStatus` | Boucle de polling du statut agent avec heartbeats périodiques. |
| `pub(super) fn get_watermark(claimed, memories) -> i64` | Calcule le nouveau watermark. |
| `fn is_final_agent_status(status) -> bool` | Détecte les statuts terminaux de l'agent. |
| `fn emit_metrics(context, counters)` | Émet les métriques Phase 2 dispatch. |
| `fn emit_token_usage_metrics(context, token_usage)` | Émet l'histogramme de tokens Phase 2. |

#### `guard` (pub(crate))

| Signature | Rôle |
|-----------|------|
| `pub(crate) async fn rate_limits_ok(auth_manager, config) -> bool` | Retourne `true` si les rate-limits permettent le démarrage (défaut : `true` en cas d'erreur). |
| `async fn rate_limits_check(auth_manager, config) -> Option<bool>` | Interroge le backend et évalue le snapshot contre le seuil configuré. |
| `fn snapshot_allows_startup(snapshot, min_remaining_percent) -> bool` | Vérifie `rate_limit_reached_type` + pourcentage primaire/secondaire. |
| `fn window_allows_startup(window, max_used_percent) -> bool` | Vérifie un seul window. |

#### `control` (pub via lib)

| Signature | Rôle |
|-----------|------|
| `pub async fn clear_memory_roots_contents(coder_home: &Path) -> std::io::Result<()>` | Vide `memories/` et `memories_extensions/`. |
| `pub(crate) async fn clear_memory_root_contents(memory_root: &Path) -> std::io::Result<()>` | Vide un répertoire mémoire (refuse les symlinks). |

#### `extensions/prune`

| Signature | Rôle |
|-----------|------|
| `pub async fn prune_old_extension_resources(memory_root: &Path)` | Délègue à `prune_old_extension_resources_with_now` avec `Utc::now()`. |
| `async fn prune_old_extension_resources_with_now(memory_root, now)` | Supprime les fichiers d'extension dont le timestamp > cutoff. |
| `fn resource_timestamp(file_name: &str) -> Option<DateTime<Utc>>` | Parse le timestamp `YYYY-MM-DDTHH-MM-SS` depuis le nom de fichier. |

#### `extensions/ad_hoc`

| Signature | Rôle |
|-----------|------|
| `pub(super) async fn seed_instructions(memory_root: &Path) -> std::io::Result<()>` | Crée `extensions/ad_hoc/instructions.md` si absent (create_new). |

#### `storage`

| Signature | Rôle |
|-----------|------|
| `async fn rebuild_raw_memories_file(root, memories, max) -> std::io::Result<()>` | Génère le corps Markdown de `raw_memories.md`. |
| `async fn prune_rollout_summaries(root, keep: &HashSet<String>) -> std::io::Result<()>` | Supprime les fichiers `.md` absents de `keep`. |
| `async fn write_rollout_summary_for_thread(root, memory) -> std::io::Result<()>` | Écrit un fichier `rollout_summaries/<stem>.md`. |
| `fn retained_memories(memories, max) -> &[Stage1Output]` | Tranche les `max` premières entrées. |
| `fn rollout_summary_file_stem_from_parts(thread_id, updated_at, slug) -> String` | Génère le stem (timestamp UUID v7 + short_hash base-62 + slug tronqué à 60 chars). |

#### `prompts`

| Signature | Rôle |
|-----------|------|
| `fn parse_embedded_template(source, name) -> Template` | Parse un template Mustache embarqué (panic si invalide — erreur de build). |
| `fn render_memory_extensions_block(template, root) -> String` | Rend un bloc de template d'extensions. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `artifacts::EXTENSIONS_SUBDIR` | `pub(super)` | `lib.rs` | `"extensions"` |
| `artifacts::ROLLOUT_SUMMARIES_SUBDIR` | `pub(super)` | `lib.rs` | `"rollout_summaries"` |
| `artifacts::RAW_MEMORIES_FILENAME` | `pub(super)` | `lib.rs` | `"raw_memories.md"` |
| `extension_resources::FILENAME_TS_FORMAT` | `pub(super)` | `lib.rs` | `"%Y-%m-%dT%H-%M-%S"` |
| `extension_resources::RETENTION_DAYS` | `pub(super)` | `lib.rs` | `7` |
| `guard_limits::AILIANCE_CODER_LIMIT_ID` | `pub(super)` | `lib.rs` | `"coder"` |
| `prompt_blocks::EXTENSIONS_FOLDER_STRUCTURE` | `pub(super)` | `lib.rs` | Template texte pour le bloc structure d'extensions dans le prompt consolidation. |
| `prompt_blocks::EXTENSIONS_PRIMARY_INPUTS` | `pub(super)` | `lib.rs` | Template texte pour le bloc inputs d'extensions dans le prompt consolidation. |
| `stage_one::MODEL` | `pub(super)` | `lib.rs` | `"gpt-5.4-mini"` |
| `stage_one::REASONING_EFFORT` | `pub(super)` | `lib.rs` | `ReasoningEffort::Low` |
| `stage_one::CONCURRENCY_LIMIT` | `pub(super)` | `lib.rs` | `8` |
| `stage_one::JOB_LEASE_SECONDS` | `pub(super)` | `lib.rs` | `3_600` |
| `stage_one::JOB_RETRY_DELAY_SECONDS` | `pub(super)` | `lib.rs` | `3_600` |
| `stage_one::THREAD_SCAN_LIMIT` | `pub(super)` | `lib.rs` | `5_000` |
| `stage_one::PRUNE_BATCH_SIZE` | `pub(super)` | `lib.rs` | `200` |
| `stage_one::PROMPT` | `pub(super)` | `lib.rs` | `include_str!("../templates/memories/stage_one_system.md")` |
| `stage_one::DEFAULT_ROLLOUT_TOKEN_LIMIT` | `pub(super)` | `lib.rs` | `150_000` |
| `stage_one::CONTEXT_WINDOW_PERCENT` | `pub(super)` | `lib.rs` | `70` |
| `stage_two::MODEL` | `pub(super)` | `lib.rs` | `"gpt-5.4"` |
| `stage_two::REASONING_EFFORT` | `pub(super)` | `lib.rs` | `ReasoningEffort::Medium` |
| `stage_two::JOB_LEASE_SECONDS` | `pub(super)` | `lib.rs` | `3_600` |
| `stage_two::JOB_RETRY_DELAY_SECONDS` | `pub(super)` | `lib.rs` | `3_600` |
| `stage_two::JOB_HEARTBEAT_SECONDS` | `pub(super)` | `lib.rs` | `90` |
| `workspace_diff::FILENAME` | `pub(super)` | `lib.rs` | `"phase2_workspace_diff.md"` |
| `workspace_diff::MAX_BYTES` | `pub(super)` | `lib.rs` | `4 * 1024 * 1024` (4 MiB) |
| `metrics::MEMORY_STARTUP` | `pub(crate)` | `metrics` | `"coder.memory.startup"` |
| `metrics::MEMORY_PHASE_ONE_JOBS` | `pub(crate)` | `metrics` | `"coder.memory.phase1"` |
| `metrics::MEMORY_PHASE_ONE_E2E_MS` | `pub(crate)` | `metrics` | `"coder.memory.phase1.e2e_ms"` |
| `metrics::MEMORY_PHASE_ONE_OUTPUT` | `pub(crate)` | `metrics` | `"coder.memory.phase1.output"` |
| `metrics::MEMORY_PHASE_ONE_TOKEN_USAGE` | `pub(crate)` | `metrics` | `"coder.memory.phase1.token_usage"` |
| `metrics::MEMORY_PHASE_TWO_JOBS` | `pub(crate)` | `metrics` | `"coder.memory.phase2"` |
| `metrics::MEMORY_PHASE_TWO_E2E_MS` | `pub(crate)` | `metrics` | `"coder.memory.phase2.e2e_ms"` |
| `metrics::MEMORY_PHASE_TWO_INPUT` | `pub(crate)` | `metrics` | `"coder.memory.phase2.input"` |
| `metrics::MEMORY_PHASE_TWO_TOKEN_USAGE` | `pub(crate)` | `metrics` | `"coder.memory.phase2.token_usage"` |
| `ad_hoc::INSTRUCTIONS` | `pub(super)` | `extensions/ad_hoc` | `include_str!("../../templates/extensions/ad_hoc/instructions.md")` |
| `CONSOLIDATION_PROMPT_TEMPLATE` | privé (`LazyLock`) | `prompts` | Template parsé de `consolidation.md`. |
| `STAGE_ONE_INPUT_TEMPLATE` | privé (`LazyLock`) | `prompts` | Template parsé de `stage_one_input.md`. |
| `MEMORY_EXTENSIONS_FOLDER_STRUCTURE_TEMPLATE` | privé (`LazyLock`) | `prompts` | Template parsé du bloc structure d'extensions. |
| `MEMORY_EXTENSIONS_PRIMARY_INPUTS_TEMPLATE` | privé (`LazyLock`) | `prompts` | Template parsé du bloc inputs d'extensions. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `clear_memory_roots_contents` | `control` |
| `prune_old_extension_resources` | `extensions::prune` |
| `build_consolidation_prompt` | `prompts` |
| `build_stage_one_input_message` | `prompts` |
| `start_memories_startup_task` | `start` |
| `rebuild_raw_memories_file_from_memories` | `storage` |
| `rollout_summary_file_stem` | `storage` |
| `sync_rollout_summaries_from_memories` | `storage` |
| `memory_root` | `lib.rs` (fn libre) |
| `rollout_summaries_dir` | `lib.rs` (fn libre) |
| `memory_extensions_root` | `lib.rs` (fn libre) |
| `raw_memories_file` | `lib.rs` (fn libre) |
| `ensure_layout` | `lib.rs` (fn libre) |
| `workspace::*` (module public) | `workspace` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    LIB["lib.rs (racine)"]
    START["start"]
    GUARD["guard"]
    PHASE1["phase1"]
    PHASE2["phase2"]
    RUNTIME["runtime"]
    PROMPTS["prompts"]
    STORAGE["storage"]
    WORKSPACE["workspace (pub)"]
    CONTROL["control (pub)"]
    EXTENSIONS["extensions/mod"]
    AD_HOC["extensions/ad_hoc"]
    PRUNE["extensions/prune (pub)"]
    METRICS["metrics (pub(crate))"]

    LIB -->|"réexporte"| START
    LIB -->|"réexporte"| CONTROL
    LIB -->|"réexporte"| PRUNE
    LIB -->|"réexporte"| PROMPTS
    LIB -->|"réexporte"| STORAGE
    LIB -->|"pub mod"| WORKSPACE

    START -->|"appelle"| GUARD
    START -->|"appelle"| PHASE1
    START -->|"appelle"| PHASE2
    START -->|"crée"| RUNTIME

    PHASE1 -->|"utilise"| RUNTIME
    PHASE1 -->|"utilise"| PROMPTS
    PHASE1 -->|"utilise"| METRICS

    PHASE2 -->|"utilise"| RUNTIME
    PHASE2 -->|"utilise"| PROMPTS
    PHASE2 -->|"utilise"| STORAGE
    PHASE2 -->|"utilise"| WORKSPACE
    PHASE2 -->|"utilise"| EXTENSIONS
    PHASE2 -->|"utilise"| METRICS

    EXTENSIONS --> AD_HOC
    EXTENSIONS --> PRUNE

    GUARD -->|"coder-backend-client"| BCL["coder-backend-client"]
    RUNTIME -->|"coder-core"| CORE["coder-core"]
    STORAGE -->|"coder-state"| STATE["coder-state"]
    WORKSPACE -->|"coder-git-utils"| GIT["coder-git-utils"]
    PROMPTS -->|"coder-utils-template"| TPL["coder-utils-template"]
```

## 6. Diagramme de flux (pipeline de démarrage)

```mermaid
flowchart LR
    SESS["Session racine démarrée"]
    CHECK{"Éligible ?\nephemeral=false\nfeature MemoryTool\nsource root"}
    SEED["Seed ad_hoc instructions"]
    PRUNE_P1["Phase 1: prune stale outputs"]
    RL_CHECK{"Rate-limits OK ?"}
    SKIP_RL["Skip startup\n(counter skipped_rate_limit)"]

    subgraph "Phase 1 — Extraction"
        CLAIM1["Claim stage1 jobs\n(scan ≤ 5000 threads)"]
        PAR["Sampling parallèle\n(concurrency ≤ 8)\ngpt-5.4-mini / Low effort"]
        PERSIST1["Persist raw_memory\n+ rollout_summary\n+ rollout_slug"]
    end

    subgraph "Phase 2 — Consolidation"
        CLAIM2["Claim verrou global Phase 2"]
        PREP["prepare_memory_workspace\n(git-baseline)"]
        SYNC["Sync workspace inputs\n(rollout_summaries + raw_memories.md\n+ prune extensions)"]
        DIFF["memory_workspace_diff\n(git status + unified diff)"]
        NODIFF{"Changements ?"}
        WDIFF["write_workspace_diff\n(phase2_workspace_diff.md, ≤ 4 MiB)"]
        SPAWN["spawn_consolidation_agent\ngpt-5.4 / Medium effort\nsandbox WorkspaceWrite only"]
        HEARTBEAT["Loop : poll statut\n+ heartbeat toutes les 90 s"]
        RESET["reset_memory_workspace_baseline\n(git commit)"]
        SUCCEED["mark_global_phase2_job_succeeded\n+ update watermark"]
    end

    SESS --> CHECK
    CHECK -->|"Non"| STOP["Retour immédiat"]
    CHECK -->|"Oui"| SEED
    SEED --> PRUNE_P1
    PRUNE_P1 --> RL_CHECK
    RL_CHECK -->|"Non"| SKIP_RL
    RL_CHECK -->|"Oui"| CLAIM1
    CLAIM1 --> PAR
    PAR --> PERSIST1
    PERSIST1 --> CLAIM2
    CLAIM2 --> PREP
    PREP --> SYNC
    SYNC --> DIFF
    DIFF --> NODIFF
    NODIFF -->|"Non"| SUCCEED
    NODIFF -->|"Oui"| WDIFF
    WDIFF --> SPAWN
    SPAWN --> HEARTBEAT
    HEARTBEAT --> RESET
    RESET --> SUCCEED
```

## 7. Diagramme de séquence (sampling Phase 1 — un job)

```mermaid
sequenceDiagram
    participant P1 as "phase1::job::run"
    participant RR as "RolloutRecorder"
    participant SEC as "coder-secrets"
    participant CTX as "MemoryStartupContext"
    participant MC as "ModelClient"
    participant DB as "StateRuntime (DB)"

    P1->>RR: load_rollout_items(rollout_path)
    RR-->>P1: Vec(RolloutItem)
    P1->>P1: serialize_filtered_rollout_response_items
    P1->>SEC: redact_secrets(serialized)
    SEC-->>P1: serialized_redacted
    P1->>P1: build_stage_one_input_message (troncature 70% ctx window)
    P1->>CTX: stream_stage_one_prompt(config, prompt, context)
    CTX->>MC: new_session().stream(...)
    MC-->>CTX: stream (OutputTextDelta / Completed)
    CTX-->>P1: (json_result, Option(TokenUsage))
    P1->>P1: serde_json::from_str::(StageOneOutput)
    P1->>SEC: redact_secrets(raw_memory, summary, slug)
    alt "output vide"
        P1->>DB: mark_stage1_job_succeeded_no_output
    else "output présent"
        P1->>DB: mark_stage1_job_succeeded(raw_memory, summary, slug)
    end
    alt "erreur"
        P1->>DB: mark_stage1_job_failed(reason, retry_delay)
    end
```

## 8. Points d'attention

- **Secrets** : `redact_secrets` est appliqué **avant** tout envoi au modèle (sorties des rollouts,
  `raw_memory`, `rollout_summary`, `rollout_slug`). C'est une garantie critique — ne jamais
  contourner cet appel.
- **Symlinks refusés** : `clear_memory_root_contents` rejette les racines mémoire qui sont des
  symlinks pour éviter de supprimer des données hors sandbox. Invariant à préserver dans toute
  extension de la logique de nettoyage.
- **Exclusion mémoire** : les fragments `# AGENTS.md instructions for …</INSTRUCTIONS>` et
  `<skill>…</skill>` dans les messages `user` sont filtrés avant envoi au modèle Phase 1.
  Le filtre est case-insensitive sur les marqueurs. Tout ajout de nouveau type de fragment
  contextuel à exclure doit passer par `is_memory_excluded_contextual_user_fragment`.
- **Verrou global Phase 2** : un seul job Phase 2 peut s'exécuter à la fois par installation
  (verrou DB). Le heartbeat toutes les 90 s (`stage_two::JOB_HEARTBEAT_SECONDS`) maintient
  le bail. En cas de perte du verrou détectée avant le reset du baseline, la crate abandonne
  sans écraser le résultat d'un autre processus.
- **Workspace git-baseline** : le répertoire `memories/` est un dépôt git minimal géré par
  `coder-git-utils`. `phase2_workspace_diff.md` est supprimé avant chaque diff et avant le
  reset pour ne jamais être commis ni traité comme artifact mémoire.
- **Config agent consolidation** : l'agent Phase 2 est spawné avec `ephemeral = true`,
  `generate_memories = false`, `AskForApproval::Never`, sandbox `WorkspaceWrite` limité
  à `memories/` uniquement, et toutes les features de collaboration/MCP désactivées.
  Toute modification de cette configuration doit garantir que l'agent ne peut pas se
  récursiver dans la pipeline mémoire.
- **Troncature Phase 1** : le contenu du rollout est tronqué à `70 %` de la fenêtre effective
  du modèle (elle-même bornée par `effective_context_window_percent` de `ModelInfo`).
  Si la metadata modèle est absente, la limite de secours est `150 000 tokens`.
- **Stem de fichier rollout summary** : `rollout_summary_file_stem_from_parts` extrait le
  timestamp en *parsant* le `thread_id` (un UUID v7 reçu — `Uuid::parse_str`, pas de
  génération locale ; la crate n'active que les features `uuid` v4/v5) et génère un hash court base-62 (4 chars) pour
  l'unicité. Le slug est tronqué à 60 chars et normalisé (alphanum minuscule + `_`).
- **Modèles hardcodés** : `stage_one::MODEL = "gpt-5.4-mini"` et `stage_two::MODEL = "gpt-5.4"`
  sont des valeurs par défaut surchargées par `config.memories.extract_model` et
  `config.memories.consolidation_model`. Dette potentielle si les noms de modèles évoluent.
- **Pas de test d'intégration Phase 2 live** : les tests couvrent la garde de rate-limits,
  la sérialisation/filtrage des rollouts, les sorties de storage et les chemins de workspace.
  L'orchestration complète Phase 2 avec agent réel n'est pas testée unitairement.
