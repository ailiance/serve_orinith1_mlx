# coder-core-skills

> Crate pivot pour la gestion du cycle de vie complet des skills locaux :
> découverte sur le système de fichiers, analyse syntaxique des `SKILL.md`,
> résolution des règles de configuration, injection dans le contexte LLM et
> rendu budgété des métadonnées de skills disponibles.

| | |
|---|---|
| **Couche** | 12 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-core-skills` orchestre tout ce qui touche aux skills locaux côté runtime :

- **Découverte** : scan BFS asynchrone des racines configurées (repo, user,
  système, admin, plugins) pour trouver les fichiers `SKILL.md`.
- **Parsing** : extraction du frontmatter YAML (`name`, `description`,
  `metadata`), chargement optionnel des métadonnées étendues (`agents/openai.yaml`
  : `interface`, `dependencies`, `policy`), validation des longueurs.
- **Gestion** : `SkillsManager` avec double cache (par `cwd`, par config) et
  filtrage par `Product` restriction.
- **Règles de config** : lecture de la pile `ConfigLayerStack` pour construire
  `SkillConfigRules` (activation/désactivation par nom ou chemin).
- **Injection** : lecture asynchrone des `SKILL.md` pour les skills mentionnés,
  émission de métriques OTEL et analytics.
- **Détection implicite** : reconnaissance automatique d'une invocation skill
  quand l'agent exécute un script sous `scripts/` ou lit un `SKILL.md`.
- **Rendu** : formatage des skills disponibles sous budget (tokens ou
  caractères) avec troncature équitable des descriptions et alias de racines.
- **API distante** : client bas niveau pour lister/exporter des skills hébergés
  côté backend (non encore exposé en surface produit active).

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas les outils LLM ni les handlers de requêtes.
- Elle n'effectue pas de parsing Markdown du corps d'un `SKILL.md` (seul le
  frontmatter YAML est extrait).
- Elle ne contient pas de logique de session ni d'orchestration d'agents.

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-analytics` — `AnalyticsEventsClient`, `SkillInvocation`,
    `InvocationType`, `TrackEventsContext`.
  - `coder-app-server-protocol` — `ConfigLayerSource` (classification des
    couches de config dans le loader).
  - `coder-config` — `ConfigLayerStack`, `SkillsConfig`, `SkillConfig`,
    `merge_toml_values`, `project_root_markers_from_config`,
    `default_project_root_markers`.
  - `coder-context-fragments` — trait `ContextualUserFragment` implémenté par
    `SkillInstructions`.
  - `coder-exec-server` — trait `ExecutorFileSystem`, `LOCAL_FS` (accès FS
    abstrait, compatible local et distant).
  - `coder-login` — `CoderAuth`, `build_reqwest_client` (auth backend pour
    l'API distante).
  - `coder-model-provider` — `auth_provider_from_auth` (en-têtes HTTP pour
    l'API remote).
  - `coder-otel` — `SessionTelemetry`, constantes de métriques OTEL (histogrammes
    skills).
  - `coder-protocol` — `SkillScope`, `Product` (depuis `protocol`), `UserInput`
    (depuis `user_input`).
  - `coder-skills` — `install_system_skills`, `system_cache_root_dir` (gestion
    des skills système embarqués).
  - `coder-utils-absolute-path` — `AbsolutePathBuf`, `AbsolutePathBufGuard`.
  - `coder-utils-output-truncation` — `approx_token_count` (estimation tokens
    pour le rendu budgété).
  - `coder-utils-plugins` — `PluginSkillRoot`, `plugin_namespace_for_skill_path`,
    `mention_syntax::TOOL_MENTION_SIGIL`.

- **Dépendances externes notables** :
  - `anyhow` — gestion d'erreurs dans `remote`.
  - `dirs` — résolution de `$HOME` pour les racines user.
  - `dunce` — canonicalisation de chemins Windows-safe (transitive).
  - `serde` / `serde_json` / `serde_yaml` — désérialisation frontmatter YAML et
    réponses JSON distantes.
  - `shlex` — tokenisation de commandes shell (détection implicite).
  - `toml` — lecture de la config `SkillsConfig` depuis la pile de couches.
  - `tokio` (features `fs`, `macros`, `rt`) — I/O asynchrone.
  - `tracing` — logs structurés et warnings.
  - `zip` — extraction des archives de skills distants.

- **Crates dépendantes** :
  - `coder-core` — consume `SkillsManager`, `SkillLoadOutcome`, `build_skill_injections`.
  - `coder-core-plugins` — utilise les types de skills pour l'intégration plugins.
  - `coder-skills-extension` — extension des skills pour surfaces supplémentaires.
  - `coder-tui` — affichage de la liste des skills disponibles.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare et réexporte les modules ; réexports `pub use` depuis `manager`, `model`, `mention_counts`, `render`, `skill_instructions`. |
| `model` | **pub** | Types de données : `SkillMetadata`, `SkillPolicy`, `SkillInterface`, `SkillDependencies`, `SkillToolDependency`, `SkillError`, `SkillLoadOutcome`, `SkillFileSystemsByPath` ; fonction `filter_skill_load_outcome_for_product`. |
| `manager` | **pub** | `SkillsManager` (cache double), `SkillsLoadInput`, `bundled_skills_enabled_from_stack`, helpers privés `config_skills_cache_key`, `finalize_skill_outcome`. |
| `loader` | **pub** | Scan BFS (`discover_skills_under_root`), `load_skills_from_roots`, `skill_roots`, résolution de la pile de config en racines (`SkillRoot`). |
| `config_rules` | **pub** | `SkillConfigRules`, `SkillConfigRule`, `SkillConfigRuleSelector`, `skill_config_rules_from_stack`, `resolve_disabled_skill_paths`. |
| `injection` | **pub** | `SkillInjections`, `SkillInjection`, `build_skill_injections`, `collect_explicit_skill_mentions`, `extract_tool_mentions`, `ToolMentions`, `ToolMentionKind`, `tool_kind_for_path`, helpers de parsing mentions texte. |
| `render` | **pub** | `AvailableSkills`, `SkillRenderReport`, `SkillMetadataBudget`, `SkillRenderSideEffects`, constantes de texte LLM, `build_available_skills`, `render_available_skills_body`, `default_skill_metadata_budget`. |
| `invocation_utils` | `pub(crate)` | `build_implicit_skill_path_indexes`, `detect_implicit_skill_invocation_for_command` (script runner + file reader). |
| `mention_counts` | privé | `build_skill_name_counts` (comptages exact + lowercase). |
| `skill_instructions` | privé (`pub use SkillInstructions`) | `SkillInstructions` : implémente `ContextualUserFragment` pour l'injection XML `<skill>…</skill>`. |
| `remote` | **pub** | Client API distante : `list_remote_skills`, `export_remote_skill`, `RemoteSkillSummary`, `RemoteSkillDownloadResult`, enums `RemoteSkillScope`, `RemoteSkillProductSurface`. |
| `system` | `pub(crate)` | Délègue `install_system_skills`/`system_cache_root_dir` à `coder-skills` ; `uninstall_system_skills` (suppression best-effort). |
| `loader_tests`, `manager_tests`, `injection_tests`, `invocation_utils_tests` | privé `#[cfg(test)]` | Modules de tests par fichier séparé (convention `#[path = "…"]`). |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

**`model`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SkillMetadata` | pub | Métadonnées d'un skill chargé : `name`, `description`, `short_description?`, `interface?`, `dependencies?`, `policy?`, `path_to_skills_md`, `scope: SkillScope`, `plugin_id?`. |
| `struct SkillPolicy` | pub | Politique d'invocation : `allow_implicit_invocation?`, `products: Vec<Product>`. |
| `struct SkillInterface` | pub | Interface visuelle du skill : `display_name?`, `short_description?`, `icon_small?`, `icon_large?`, `brand_color?`, `default_prompt?`. |
| `struct SkillDependencies` | pub | Dépendances déclarées : `tools: Vec<SkillToolDependency>`. |
| `struct SkillToolDependency` | pub | Outil requis : `type`, `value`, `description?`, `transport?`, `command?`, `url?`. |
| `struct SkillError` | pub | Erreur de chargement d'un skill : `path: AbsolutePathBuf`, `message: String`. |
| `struct SkillLoadOutcome` | pub | Résultat complet du chargement : `skills`, `errors`, `disabled_paths`, + champs internes (`skill_roots`, `skill_root_by_path`, `file_systems_by_skill_path`, `implicit_skills_by_scripts_dir`, `implicit_skills_by_doc_path`). |
| `struct SkillFileSystemsByPath` | `pub(crate)` | Map `AbsolutePathBuf → Arc<dyn ExecutorFileSystem>` protégée par `Arc` (partageable). |
| `struct SkillFrontmatter` | privé | Désérialisation YAML du frontmatter `SKILL.md` : `name?`, `description?`, `metadata`. |
| `struct SkillFrontmatterMetadata` | privé | Sous-section `metadata` du frontmatter : `short_description?`. |
| `struct SkillMetadataFile` | privé | Désérialisation `agents/openai.yaml` : `interface?`, `dependencies?`, `policy?`. |
| `struct LoadedSkillMetadata` | privé | Résultat intermédiaire d'analyse des métadonnées optionnelles. |
| `struct Interface` / `struct Dependencies` / `struct Policy` / `struct DependencyTool` | privé | Types de désérialisation YAML pour `openai.yaml`. |
| `enum SkillParseError` | privé | `Read(io::Error)`, `MissingFrontmatter`, `InvalidYaml(serde_yaml::Error)`, `MissingField(&'static str)`, `InvalidField { field, reason }`. |

**`manager`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SkillsLoadInput` | pub | Paramètres d'un chargement de skills : `cwd`, `effective_skill_roots: Vec<PluginSkillRoot>`, `config_layer_stack`, `bundled_skills_enabled`. |
| `struct SkillsManager` | pub | Gestionnaire avec double cache (`RwLock<HashMap<…, SkillLoadOutcome>>`), filtre produit, gestion des skills système. |
| `struct ConfigSkillsCacheKey` | privé | Clé de cache par config : `roots: Vec<(AbsolutePathBuf, u8, Option<String>)>`, `skill_config_rules`. |

**`loader`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SkillRoot` | pub | Racine de scan : `path`, `scope: SkillScope`, `file_system: Arc<dyn ExecutorFileSystem>`, `plugin_id?`, `plugin_root?`. |

**`config_rules`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum SkillConfigRuleSelector` | pub | `Name(String)` ou `Path(AbsolutePathBuf)`. Implémente `Ord`. |
| `struct SkillConfigRule` | pub | `selector: SkillConfigRuleSelector`, `enabled: bool`. |
| `struct SkillConfigRules` | pub | `entries: Vec<SkillConfigRule>` (ordonnées par priorité de couche). |

**`injection`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SkillInjections` | pub | Résultat : `items: Vec<SkillInjection>`, `warnings: Vec<String>`. |
| `struct SkillInjection` | pub | Un skill injecté : `name`, `path`, `contents` (corps complet du `SKILL.md`). |
| `struct ToolMentions<'a>` | pub | Mentions parsées d'un texte : `names` (all), `paths`, `plain_names` (sigil seul). |
| `enum ToolMentionKind` | pub | `App`, `Mcp`, `Plugin`, `Skill`, `Other`. |
| `struct SkillSelectionContext<'a>` | privé | Contexte de sélection : skills, disabled_paths, name_counts, connector_slug_counts. |

**`render`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum SkillMetadataBudget` | pub | `Tokens(usize)` ou `Characters(usize)` — unité de budget pour le rendu. |
| `struct SkillRenderReport` | pub | `total_count`, `included_count`, `omitted_count`, `truncated_description_chars`, `truncated_description_count`. |
| `enum SkillRenderSideEffects<'a>` | pub | `None` ou `ThreadStart { session_telemetry }` — émission de métriques OTEL. |
| `struct AvailableSkills` | pub | `skill_root_lines`, `skill_lines`, `report`, `warning_message?`. |
| `struct SkillLine<'a>` | privé | Ligne intermédiaire de rendu : `name`, `description`, `path`. |
| `struct RenderedSkillLine` | privé | Ligne rendue + `truncated_chars`. |
| `struct DescriptionBudgetLine<'a>` | privé | Coûts incrémentaux par caractère de description (distribution équitable). |
| `struct SkillPathAliases` | privé | `skill_root_lines` pour le mode alias. |
| `struct AliasPlan` | privé | `aliases`, `root_aliases: HashMap<AbsolutePathBuf, String>`, `alias_root_by_path`, `table_cost`. |

**`remote`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum RemoteSkillScope` | pub | `WorkspaceShared`, `AllShared`, `Personal`, `Example`. |
| `enum RemoteSkillProductSurface` | pub | `Chatgpt`, `Coder`, `Api`, `Atlas`. |
| `struct RemoteSkillSummary` | pub | `id`, `name`, `description`. |
| `struct RemoteSkillDownloadResult` | pub | `id`, `path: PathBuf`. |
| `struct RemoteSkillsResponse` / `struct RemoteSkill` | privé | Désérialisation JSON de l'API `/hazelnuts`. |

**`skill_instructions`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SkillInstructions` | pub (via `lib.rs`) | Encapsule `name`, `path`, `contents` ; implémente `ContextualUserFragment` pour produire un fragment XML `<skill>…</skill>`. |

---

### 4.2 Fonctions et méthodes

**`model`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `SkillMetadata::allow_implicit_invocation(&self) -> bool` | privé | `model` | Lit `policy.allow_implicit_invocation` avec défaut `true`. |
| `SkillMetadata::matches_product_restriction_for_product(&self, Option<Product>) -> bool` | pub | `model` | Vérifie si la liste `policy.products` autorise le produit courant. |
| `SkillLoadOutcome::is_skill_enabled(&self, skill) -> bool` | pub | `model` | Skill absent de `disabled_paths`. |
| `SkillLoadOutcome::is_skill_allowed_for_implicit_invocation(&self, skill) -> bool` | pub | `model` | Activé ET `allow_implicit_invocation`. |
| `SkillLoadOutcome::allowed_skills_for_implicit_invocation(&self) -> Vec<SkillMetadata>` | pub | `model` | Filtre la liste complète. |
| `SkillLoadOutcome::skills_with_enabled(&self) -> impl Iterator<Item = (&SkillMetadata, bool)>` | pub | `model` | Itère avec le flag d'activation. |
| `SkillLoadOutcome::file_system_for_skill(&self, skill) -> Option<Arc<dyn ExecutorFileSystem>>` | `pub(crate)` | `model` | Retourne le FS associé au chemin du skill. |
| `SkillFileSystemsByPath::new(HashMap<…>) -> Self` | `pub(crate)` | `model` | Constructeur. |
| `SkillFileSystemsByPath::retain_paths(&mut self, paths)` | privé | `model` | Filtre la map par ensemble de chemins retenus. |
| `filter_skill_load_outcome_for_product(outcome, Option<Product>) -> SkillLoadOutcome` | pub | `model` | Filtre `skills`, `file_systems_by_skill_path`, `skill_root_by_path`, `skill_roots`, `implicit_skills_by_*` selon la restriction produit. |

**`manager`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `SkillsManager::new(coder_home, bundled_skills_enabled) -> Self` | pub | `manager` | Crée avec `restriction_product = Some(Product::Coder)`. |
| `SkillsManager::new_with_restriction_product(coder_home, bundled_skills_enabled, Option<Product>) -> Self` | pub | `manager` | Crée avec restriction produit arbitraire ; installe/désinstalle les skills système. |
| `SkillsManager::set_extra_roots(&self, Vec<AbsolutePathBuf>)` | pub | `manager` | Met à jour les racines supplémentaires et vide les caches. |
| `SkillsManager::skills_for_config(&self, input, fs) -> SkillLoadOutcome` | pub async | `manager` | Chargement avec cache par configuration (clé = racines + règles). |
| `SkillsManager::skill_roots_for_config(&self, input, fs) -> Vec<SkillRoot>` | pub async | `manager` | Résout les racines effectives pour une configuration donnée. |
| `SkillsManager::skills_for_cwd(&self, input, force_reload, fs) -> SkillLoadOutcome` | pub async | `manager` | Chargement avec cache par cwd (uniquement si `fs.is_some()`). |
| `SkillsManager::clear_cache(&self)` | pub | `manager` | Vide les deux caches (loggue le nombre d'entrées supprimées). |
| `SkillsManager::build_skill_outcome(&self, roots, rules) -> SkillLoadOutcome` | privé async | `manager` | Charge, filtre par produit, résout les chemins désactivés, construit les indexes implicites. |
| `SkillsManager::cached_outcome_for_cwd(&self, cwd) -> Option<SkillLoadOutcome>` | privé | `manager` | Lecture cache cwd avec gestion poison. |
| `SkillsManager::cached_outcome_for_config(&self, key) -> Option<SkillLoadOutcome>` | privé | `manager` | Lecture cache config avec gestion poison. |
| `SkillsManager::extra_roots(&self) -> Vec<AbsolutePathBuf>` | privé | `manager` | Lecture des racines supplémentaires avec gestion poison. |
| `bundled_skills_enabled_from_stack(config_layer_stack) -> bool` | pub | `manager` | Lit `skills.bundled.enabled` dans la config effective (défaut : `true`). |
| `config_skills_cache_key(roots, rules) -> ConfigSkillsCacheKey` | privé | `manager` | Construit la clé de cache (range de scope → u8 : Repo=0, User=1, System=2, Admin=3). |
| `finalize_skill_outcome(outcome, disabled_paths) -> SkillLoadOutcome` | privé | `manager` | Injecte `disabled_paths` et construit les indexes implicites. |

**`loader`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `load_skills_from_roots(roots) -> SkillLoadOutcome` | pub async | `loader` | Itère les racines, déduplique par chemin canonique, trie par (scope_rank, name, path). |
| `skill_roots(fs, config_layer_stack, cwd, plugin_skill_roots, extra_skill_roots) -> Vec<SkillRoot>` | `pub(crate)` async | `loader` | Résout `$HOME` puis délègue à `skill_roots_with_home_dir`. |
| `skill_roots_with_home_dir(fs, stack, cwd, home_dir, plugins, extras) -> Vec<SkillRoot>` | privé async | `loader` | Combine racines config + plugins + extras + `.agents/skills` du repo, déduplique. |
| `skill_roots_from_layer_stack_inner(stack, home_dir, repo_fs) -> Vec<SkillRoot>` | privé | `loader` | Itère les couches : Project→`skills/` (FS repo), User→`skills/`, `$HOME/.agents/skills/`, `.system/`, System→`skills/` (Admin). |
| `repo_agents_skill_roots(fs, stack, cwd) -> Vec<SkillRoot>` | privé async | `loader` | Remonte de `cwd` vers la racine projet en cherchant `.agents/skills`. |
| `project_root_markers_from_stack(stack) -> Vec<String>` | privé | `loader` | Fusionne les couches non-Project pour extraire les marqueurs de racine projet. |
| `find_project_root(fs, cwd, markers) -> AbsolutePathBuf` | privé async | `loader` | Remonte les ancêtres de `cwd` jusqu'à trouver un marqueur. |
| `dirs_between_project_root_and_cwd(cwd, project_root) -> Vec<AbsolutePathBuf>` | privé | `loader` | Liste les dossiers de la racine projet jusqu'au cwd inclus (ordre racine→cwd). |
| `dedupe_skill_roots_by_path(roots)` | privé | `loader` | Déduplique `Vec<SkillRoot>` par chemin (premier vu gagne). |
| `canonicalize_for_skill_identity(path) -> AbsolutePathBuf` | privé | `loader` | `canonicalize()` avec fallback sur le chemin brut (pour les chemins non-existants). |
| `discover_skills_under_root(fs, root, scope, plugin_id?, plugin_root?, outcome)` | privé async | `loader` | BFS : file `=SKILL.md` → `parse_skill_file` ; dossier → enqueue ; symlink → follow si scope non-System. |
| `parse_skill_file(fs, path, scope, plugin_id?, plugin_root?) -> Result<SkillMetadata, SkillParseError>` | privé async | `loader` | Lit le fichier, extrait frontmatter YAML, charge métadonnées optionnelles, valide les longueurs. |
| `load_skill_metadata(fs, skill_path, plugin_root?) -> LoadedSkillMetadata` | privé async | `loader` | Charge et parse `agents/openai.yaml` de manière non-bloquante sur erreur (fail-open). |
| `resolve_interface / resolve_dependencies / resolve_policy / resolve_dependency_tool` | privé | `loader` | Convertissent les types de désérialisation en types `model`. |
| `resolve_asset_path(skill_dir, plugin_root?, field, path?) -> Option<AbsolutePathBuf>` | privé | `loader` | Valide que l'icône est sous `assets/` ou `plugin/assets/` (chemin relatif, pas d'`..` hors plugin). |
| `resolve_plugin_shared_asset_path(…) -> Option<AbsolutePathBuf>` | privé | `loader` | Résout un chemin `../assets/…` vers le répertoire assets du plugin. |
| `lexically_normalize(path) -> PathBuf` | privé | `loader` | Normalisation lexicale (`.` supprimé, `..` remonte, pas de syscall). |
| `sanitize_single_line(raw) -> String` | privé | `loader` | Remplace les espaces multiples / sauts de ligne par un espace unique. |
| `validate_len(value, max_len, field_name) -> Result<(), SkillParseError>` | privé | `loader` | Rejette vide et dépassement de longueur (en caractères Unicode). |
| `extract_frontmatter(contents) -> Option<String>` | privé | `loader` | Extrait le bloc YAML entre les deux délimiteurs `---`. |
| `default_skill_name(path) -> String` | privé | `loader` | Nom par défaut = nom du dossier parent du `SKILL.md`. |
| `namespaced_skill_name(fs, path, base_name) -> String` | privé async | `loader` | Préfixe `namespace:base_name` si le plugin fournit un namespace. |

**`config_rules`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `skill_config_rules_from_stack(stack) -> SkillConfigRules` | pub | `config_rules` | Parcourt User + SessionFlags (ordre croissant de priorité) pour construire la liste de règles. |
| `resolve_disabled_skill_paths(skills, rules) -> HashSet<AbsolutePathBuf>` | pub | `config_rules` | Applique les règles dans l'ordre : Path → direct, Name → cherche dans la liste. |
| `skill_config_rule_selector(entry) -> Option<SkillConfigRuleSelector>` | privé | `config_rules` | Résout `path` (avec `canonicalize`) ou `name` (trim, non-vide) ; rejette les entrées ambiguës ou vides. |

**`injection`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `build_skill_injections(mentioned_skills, loaded_skills?, otel?, analytics_client, tracking) -> SkillInjections` | pub async | `injection` | Lit les `SKILL.md`, émet métriques OTEL `coder.skill.injected` et analytics. |
| `collect_explicit_skill_mentions(inputs, skills, disabled_paths, connector_slug_counts) -> Vec<SkillMetadata>` | pub | `injection` | Résout d'abord les `UserInput::Skill` (par chemin), puis les mentions texte `$skill-name` (par nom si non-ambigu). |
| `extract_tool_mentions(text) -> ToolMentions<'_>` | pub | `injection` | Délègue à `extract_tool_mentions_with_sigil` avec le sigil `$`. |
| `extract_tool_mentions_with_sigil(text, sigil) -> ToolMentions<'_>` | pub | `injection` | Scan byte-à-byte : détecte `[$name](path)` (linked) et `$name` (plain). Exclut les variables d'environnement communes. |
| `tool_kind_for_path(path) -> ToolMentionKind` | pub | `injection` | Classe par préfixe : `app://`, `mcp://`, `plugin://`, `skill://` ou nom de fichier `SKILL.md`. |
| `app_id_from_path(path) -> Option<&str>` | pub | `injection` | Extrait l'id après `app://`. |
| `plugin_config_name_from_path(path) -> Option<&str>` | pub | `injection` | Extrait le nom après `plugin://`. |
| `normalize_skill_path(path) -> &str` | `pub(crate)` | `injection` | Retire le préfixe `skill://`. |
| `select_skills_from_mentions(context, blocked, mentions, seen_names, seen_paths, selected)` | privé | `injection` | Première passe par chemin exact, seconde passe par nom si count=1 et aucun connector homonyme. |
| `parse_linked_tool_mention(text, bytes, start, sigil) -> Option<(&str, &str, usize)>` | privé | `injection` | Parse `[$name](path)` depuis une position donnée. |
| `is_mention_name_char(byte) -> bool` | privé | `injection` | Accepte `[a-zA-Z0-9_:-]`. |
| `is_common_env_var(name) -> bool` | privé | `injection` | Filtre `PATH`, `HOME`, `USER`, `SHELL`, `PWD`, `TMPDIR`, `TEMP`, `TMP`, `LANG`, `TERM`, `XDG_CONFIG_HOME`. |
| `emit_skill_injected_metric(otel?, skill, status)` | privé | `injection` | Incrémente le compteur OTEL `coder.skill.injected`. |

**`render`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `render_available_skills_body(skill_root_lines, skill_lines) -> String` | pub | `render` | Assemble le corps markdown : intro (absolute ou alias), racines optionnelles, liste des skills, how-to-use. |
| `default_skill_metadata_budget(context_window?) -> SkillMetadataBudget` | pub | `render` | 2 % de la fenêtre de contexte en tokens, ou `Characters(8_000)` par défaut. |
| `build_available_skills(outcome, budget, side_effects) -> Option<AvailableSkills>` | pub | `render` | Essaie le rendu absolu ; si sous pression, compare avec le rendu alias et retient le meilleur. |
| `SkillMetadataBudget::cost(self, text) -> usize` | privé | `render` | Coût en tokens (`approx_token_count`) ou caractères selon le variant. |
| `SkillMetadataBudget::cost_from_counts(self, chars, bytes) -> usize` | privé | `render` | Estimation à partir de comptages pré-calculés. |
| `SkillMetadataBudget::limit(self) -> usize` | privé | `render` | Valeur numérique du budget. |
| `SkillRenderReport::average_truncated_description_chars(&self) -> usize` | privé | `render` | Moyenne de troncature par skill. |
| `render_skill_lines_from_lines(lines, total, budget) -> (Vec<String>, SkillRenderReport)` | privé | `render` | 1) tout entre dans le budget → full, 2) minimum seul → distribution équitable, 3) overflow → greedy minimum. |
| `render_lines_with_description_budget(budget, lines, limit) -> Vec<RenderedSkillLine>` | privé | `render` | Distribution caractère-par-caractère : les descriptions courtes libèrent leur surplus pour les longues. |
| `build_aliased_available_skills(outcome, skills, budget) -> Option<AvailableSkills>` | privé | `render` | Construit le plan d'alias et rend avec budget ajusté du coût du tableau de racines. |
| `build_alias_plan(outcome, skills, budget) -> Option<AliasPlan>` | privé | `render` | Résout les alias r0, r1… en groupant par marketplace ou racine plugin selon le nombre de skills. |
| `alias_root_for_skill_root(root, plugin_version_skill_counts) -> AbsolutePathBuf` | privé | `render` | Si le plugin-version n'a qu'un seul skill : remonte au marketplace ; sinon garde la racine. |
| `plugin_marketplace_base(path) -> Option<AbsolutePathBuf>` | privé | `render` | Remonte jusqu'au dossier dont le parent est `plugins/cache`. |
| `plugin_version_base(path) -> Option<AbsolutePathBuf>` | privé | `render` | Marketplace + `plugin/version`. |
| `ordered_skills_for_budget(skills) -> Vec<&SkillMetadata>` | privé | `render` | Trie par prompt_scope_rank : System=0, Admin=1, Repo=2, User=3. |

**`invocation_utils`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `build_implicit_skill_path_indexes(skills) -> (HashMap, HashMap)` | `pub(crate)` | `invocation_utils` | Construit `by_scripts_dir` et `by_doc_path` depuis les skills activés. |
| `detect_implicit_skill_invocation_for_command(outcome, command, workdir) -> Option<SkillMetadata>` | pub | `invocation_utils` | Tokenise la commande puis essaie script_run → doc_read. |
| `script_run_token(tokens) -> Option<&str>` | privé | `invocation_utils` | Détecte `python/bash/node/…` suivi d'un fichier `.py/.sh/.js/…`. |
| `detect_skill_script_run(outcome, tokens, workdir) -> Option<SkillMetadata>` | privé | `invocation_utils` | Remonte les ancêtres du script vers `implicit_skills_by_scripts_dir`. |
| `detect_skill_doc_read(outcome, tokens, workdir) -> Option<SkillMetadata>` | privé | `invocation_utils` | Vérifie si la commande est un reader (cat/sed/bat/…) et le chemin pointe vers un `SKILL.md`. |
| `tokenize_command(command) -> Vec<String>` | privé | `invocation_utils` | `shlex::split` avec fallback `split_whitespace`. |

**`mention_counts`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `build_skill_name_counts(skills, disabled_paths) -> (HashMap<String, usize>, HashMap<String, usize>)` | pub | `mention_counts` | Compte les occurrences de chaque nom (exact + lowercase) en excluant les chemins désactivés. |

**`remote`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `list_remote_skills(base_url, auth?, scope, surface, enabled?) -> Result<Vec<RemoteSkillSummary>>` | pub async | `remote` | GET `/hazelnuts` avec filtres `scope`, `product_surface`, `enabled`. |
| `export_remote_skill(base_url, coder_home, auth?, skill_id) -> Result<RemoteSkillDownloadResult>` | pub async | `remote` | GET `/hazelnuts/{id}/export` → extraction ZIP dans `$CODER_HOME/skills/{id}/`. |
| `extract_zip_to_dir(bytes, output_dir, prefix_candidates) -> Result<()>` | privé | `remote` | Extrait une archive ZIP en strippant le préfixe `skill_id/`. |
| `normalize_zip_name(name, prefix_candidates) -> Option<String>` | privé | `remote` | Retire `./ ` et préfixe candidat. |
| `safe_join(base, name) -> Result<PathBuf>` | privé | `remote` | Rejette tout composant non-`Normal` (protection traversal). |
| `is_zip_payload(bytes) -> bool` | privé | `remote` | Vérifie les magic bytes PK des 3 variantes ZIP. |
| `ensure_coder_backend_auth(auth?) -> Result<&CoderAuth>` | privé | `remote` | Rejette l'absence d'auth et les clés API directes (non-backend). |

**`system`**

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `uninstall_system_skills(coder_home)` | `pub(crate)` | `system` | `remove_dir_all` best-effort sur le cache système. |

---

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `SKILLS_FILENAME` | privé `const &str` | `loader` | `"SKILL.md"` — fichier de skill à rechercher. |
| `AGENTS_DIR_NAME` | privé `const &str` | `loader` | `".agents"` — dossier agents dans le repo. |
| `SKILLS_METADATA_DIR` | privé `const &str` | `loader` | `"agents"` — sous-dossier des métadonnées. |
| `SKILLS_METADATA_FILENAME` | privé `const &str` | `loader` | `"openai.yaml"` — fichier de métadonnées optionnel. |
| `SKILLS_DIR_NAME` | privé `const &str` | `loader` | `"skills"` — sous-dossier des skills. |
| `MAX_NAME_LEN` | privé `const usize` | `loader` | `64` — longueur max du nom de base. |
| `MAX_QUALIFIED_NAME_LEN` | privé `const usize` | `loader` | `128` — longueur max du nom qualifié (avec namespace). |
| `MAX_DESCRIPTION_LEN` | privé `const usize` | `loader` | `1024` — partagé par description, short_description, default_prompt, valeurs de dépendance. |
| `MAX_SCAN_DEPTH` | privé `const usize` | `loader` | `6` — profondeur max du BFS depuis la racine. |
| `MAX_SKILLS_DIRS_PER_ROOT` | privé `const usize` | `loader` | `2000` — nombre max de dossiers visités par racine. |
| `APP_PATH_PREFIX` | privé `const &str` | `injection` | `"app://"` |
| `MCP_PATH_PREFIX` | privé `const &str` | `injection` | `"mcp://"` |
| `PLUGIN_PATH_PREFIX` | privé `const &str` | `injection` | `"plugin://"` |
| `SKILL_PATH_PREFIX` | privé `const &str` | `injection` | `"skill://"` |
| `SKILL_FILENAME` | privé `const &str` | `injection` | `"SKILL.md"` (doublon local pour `is_skill_filename`). |
| `DEFAULT_SKILL_METADATA_CHAR_BUDGET` | privé `const usize` | `render` | `8_000` — budget caractères par défaut. |
| `SKILL_METADATA_CONTEXT_WINDOW_PERCENT` | privé `const usize` | `render` | `2` — pourcentage de la fenêtre de contexte alloué aux métadonnées. |
| `SKILL_DESCRIPTION_TRUNCATION_WARNING_THRESHOLD_CHARS` | privé `const usize` | `render` | `100` — seuil moyen de troncature déclenchant un warning. |
| `APPROX_BYTES_PER_TOKEN` | privé `const usize` | `render` | `4`. |
| `SKILL_DESCRIPTION_TRUNCATED_WARNING` | pub `const &str` | `render` | Message warning troncature (mode caractères). |
| `SKILL_DESCRIPTION_TRUNCATED_WARNING_WITH_PERCENT` | pub `const &str` | `render` | Message warning troncature (mode tokens, mentionne 2%). |
| `SKILL_DESCRIPTIONS_REMOVED_WARNING_PREFIX` | pub `const &str` | `render` | Préfixe du warning quand des skills sont omis. |
| `SKILLS_INTRO_WITH_ABSOLUTE_PATHS` | pub `const &str` | `render` | Introduction LLM mode chemins absolus. |
| `SKILLS_INTRO_WITH_ALIASES` | pub `const &str` | `render` | Introduction LLM mode alias. |
| `SKILLS_HOW_TO_USE_WITH_ABSOLUTE_PATHS` | pub `const &str` | `render` | Instructions LLM détaillées (chemins absolus). |
| `SKILLS_HOW_TO_USE_WITH_ALIASES` | pub `const &str` | `render` | Instructions LLM détaillées (alias). |
| `REMOTE_SKILLS_API_TIMEOUT` | privé `const Duration` | `remote` | `30s`. |

---

### 4.4 API publique exportée (`pub use`)

Depuis `lib.rs` :

| Réexport | Source |
|----------|--------|
| `SkillsLoadInput` | `manager::SkillsLoadInput` |
| `SkillsManager` | `manager::SkillsManager` |
| `build_skill_name_counts` | `mention_counts::build_skill_name_counts` |
| `SkillError` | `model::SkillError` |
| `SkillLoadOutcome` | `model::SkillLoadOutcome` |
| `SkillMetadata` | `model::SkillMetadata` |
| `SkillPolicy` | `model::SkillPolicy` |
| `filter_skill_load_outcome_for_product` | `model::filter_skill_load_outcome_for_product` |
| `AvailableSkills` | `render::AvailableSkills` |
| `SKILLS_HOW_TO_USE_WITH_ABSOLUTE_PATHS` | `render` |
| `SKILLS_HOW_TO_USE_WITH_ALIASES` | `render` |
| `SKILLS_INTRO_WITH_ABSOLUTE_PATHS` | `render` |
| `SKILLS_INTRO_WITH_ALIASES` | `render` |
| `SkillMetadataBudget` | `render::SkillMetadataBudget` |
| `SkillRenderReport` | `render::SkillRenderReport` |
| `build_available_skills` | `render::build_available_skills` |
| `default_skill_metadata_budget` | `render::default_skill_metadata_budget` |
| `render_available_skills_body` | `render::render_available_skills_body` |
| `SkillInstructions` | `skill_instructions::SkillInstructions` |
| `detect_implicit_skill_invocation_for_command` | `invocation_utils` |
| `build_implicit_skill_path_indexes` | `invocation_utils` (`pub(crate)`) |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_core_skills"]
        LIB["lib.rs\n(façade pub use)"]

        subgraph data["Modèle de données"]
            MODEL["model.rs\nSkillMetadata · SkillPolicy\nSkillInterface · SkillDependencies\nSkillLoadOutcome · SkillFileSystemsByPath\nfilter_skill_load_outcome_for_product"]
        end

        subgraph load["Chargement"]
            LOADER["loader.rs\nSkillRoot · load_skills_from_roots\nskill_roots · discover_skills_under_root\nparse_skill_file · extract_frontmatter"]
            MANAGER["manager.rs\nSkillsManager · SkillsLoadInput\nbundled_skills_enabled_from_stack\ncache_by_cwd · cache_by_config"]
            CONFIG["config_rules.rs\nSkillConfigRules · SkillConfigRule\nskill_config_rules_from_stack\nresolve_disabled_skill_paths"]
            SYSTEM["system.rs\nuninstall_system_skills\n(délègue coder-skills)"]
        end

        subgraph runtime["Runtime LLM"]
            INJECT["injection.rs\nSkillInjection · SkillInjections\nbuild_skill_injections\ncollect_explicit_skill_mentions\nextract_tool_mentions\nToolMentions · ToolMentionKind"]
            RENDER["render.rs\nAvailableSkills · SkillMetadataBudget\nSkillRenderReport\nbuild_available_skills\nrender_available_skills_body\ndefault_skill_metadata_budget"]
            INVOC["invocation_utils.rs\nbuild_implicit_skill_path_indexes\ndetect_implicit_skill_invocation_for_command"]
            MENTIONS["mention_counts.rs\nbuild_skill_name_counts"]
            SKILLINSTR["skill_instructions.rs\nSkillInstructions\nimpl ContextualUserFragment"]
        end

        subgraph api["API distante"]
            REMOTE["remote.rs\nlist_remote_skills\nexport_remote_skill\nRemoteSkillSummary"]
        end
    end

    LIB --> MODEL & MANAGER & LOADER & CONFIG & INJECT & RENDER & INVOC & MENTIONS & SKILLINSTR & REMOTE

    MANAGER -->|"appelle"| LOADER
    MANAGER -->|"filtre"| MODEL
    MANAGER -->|"règles"| CONFIG
    MANAGER -->|"système"| SYSTEM
    LOADER -->|"produit"| MODEL
    INJECT -->|"lit"| MODEL
    INJECT -->|"compte"| MENTIONS
    RENDER -->|"lit"| MODEL
    INVOC -->|"lit indexes"| MODEL
    SKILLINSTR -->|"From"| INJECT

    crate -.->|"SkillScope, Product, UserInput"| PROTO["coder-protocol"]
    crate -.->|"ExecutorFileSystem"| EXECSRV["coder-exec-server"]
    crate -.->|"ConfigLayerStack"| CONF["coder-config"]
    crate -.->|"ContextualUserFragment"| CTX["coder-context-fragments"]
    crate -.->|"SessionTelemetry"| OTEL["coder-otel"]
    crate -.->|"AnalyticsEventsClient"| ANAL["coder-analytics"]
    crate -.->|"PluginSkillRoot"| PLUG["coder-utils-plugins"]
    crate -.->|"install_system_skills"| SKILLS["coder-skills"]
```

---

## 6. Diagramme de flux (cycle de vie d'un skill — de la découverte à l'injection)

```mermaid
flowchart TD
    A["SkillsManager::skills_for_config(input, fs)"] --> B{"Cache config\nhit ?"}
    B -->|"oui"| Z["SkillLoadOutcome (cache)"]
    B -->|"non"| C["skill_roots_for_config(input, fs)"]
    C --> D["skill_roots_with_home_dir\n(config layers + plugins + extras + repo .agents)"]
    D --> E["load_skills_from_roots(roots)"]
    E --> F["discover_skills_under_root\nBFS jusqu'à MAX_SCAN_DEPTH=6\nMAX_SKILLS_DIRS_PER_ROOT=2000"]
    F --> G{"Fichier SKILL.md\ntrouvé ?"}
    G -->|"oui"| H["parse_skill_file\nextract_frontmatter YAML\nload_skill_metadata openai.yaml\nvalidate_len"]
    H --> I["SkillMetadata\n+ tri (scope_rank, name, path)"]
    G -->|"non"| F
    I --> J["filter_skill_load_outcome_for_product\n(filtre restriction Product)"]
    J --> K["resolve_disabled_skill_paths\n(applique SkillConfigRules)"]
    K --> L["finalize_skill_outcome\nbuild_implicit_skill_path_indexes\n(by_scripts_dir, by_doc_path)"]
    L --> M["cache_by_config.insert"]
    M --> Z

    Z --> N["build_available_skills\n(rendu budgété)"]
    N --> O{"Budget\nsuffisant ?"}
    O -->|"absolu OK"| P["AvailableSkills\n(chemins absolus)"]
    O -->|"pression"| Q["build_aliased_available_skills\n(alias r0, r1...)"]
    Q --> R{"Alias\nmeilleur ?"}
    R -->|"oui"| S["AvailableSkills (alias)"]
    R -->|"non"| P

    Z --> T["collect_explicit_skill_mentions\n(UserInput::Skill + texte $name)"]
    T --> U["build_skill_injections\n(lit SKILL.md, métriques OTEL)"]
    U --> V["SkillInjections\n→ SkillInstructions\n→ fragment XML skill"]
```

---

## 7. Diagramme de séquence (invocation implicite d'un skill depuis une commande)

```mermaid
sequenceDiagram
    participant Core as "coder-core"
    participant Manager as "SkillsManager"
    participant Outcome as "SkillLoadOutcome"
    participant InvocUtils as "invocation_utils"
    participant FS as "ExecutorFileSystem"

    Core->>Manager: skills_for_cwd(input, force_reload, fs)
    Manager->>FS: get_metadata(skills_root)
    Manager->>FS: read_directory(skills_root)
    loop "BFS sur les dossiers"
        Manager->>FS: get_metadata(entry)
        alt "entry == SKILL.md"
            Manager->>FS: read_file_text(SKILL.md)
            Manager->>Manager: parse_skill_file\nextract_frontmatter + load openai.yaml
        end
    end
    Manager-->>Core: SkillLoadOutcome

    Core->>InvocUtils: detect_implicit_skill_invocation_for_command(outcome, command, workdir)
    InvocUtils->>InvocUtils: tokenize_command (shlex)
    InvocUtils->>InvocUtils: script_run_token\n(python/bash/node + .py/.sh/.js)
    alt "script runner detecte"
        InvocUtils->>InvocUtils: canonicalize_if_exists(workdir/script)
        InvocUtils->>Outcome: implicit_skills_by_scripts_dir.get(ancestor)
        Outcome-->>InvocUtils: Option SkillMetadata
    else "lecture de fichier"
        InvocUtils->>InvocUtils: command_reads_file\n(cat/sed/bat/tail/...)
        InvocUtils->>Outcome: implicit_skills_by_doc_path.get(candidate_path)
        Outcome-->>InvocUtils: Option SkillMetadata
    end
    InvocUtils-->>Core: Option SkillMetadata
    note over Core: Si Some(skill) : injecte automatiquement\nle skill dans le tour courant
```

---

## 8. Points d'attention

- **Double cache et isolation de session** : `SkillsManager` maintient deux
  caches séparés. Le cache `cache_by_cwd` est activé uniquement quand un `fs`
  est fourni (contexte repo distant) ; le cache `cache_by_config` est keyed sur
  la totalité des racines + règles pour éviter les fuites de skills entre
  sessions qui partagent un même `cwd` mais ont des surcharges différentes.

- **Convention de fichier `SKILL.md` vs `skills/`** : le loader scanne des
  dossiers à la recherche d'un fichier nommé `SKILL.md` (singulier). Il ne
  faut pas confondre avec le dossier `skills/` (pluriel) qui est la racine
  de scan. Le fichier `SKILL.md` doit toujours être le fichier cible des
  mentions et injections.

- **Fail-open sur les métadonnées optionnelles** : si `agents/openai.yaml` est
  absent, malformé ou illisible, `load_skill_metadata` retourne
  `LoadedSkillMetadata::default()` sans ajouter d'erreur dans
  `SkillLoadOutcome`. Seules les erreurs de parsing de `SKILL.md` lui-même
  (hors scope System) alimentent `outcome.errors`.

- **Priorité de scope dans le rendu** : `ordered_skills_for_budget` trie par
  `prompt_scope_rank` (System=0, Admin=1, Repo=2, User=3). C'est l'**inverse**
  de `scope_rank` dans `load_skills_from_roots` (Repo=0, User=1, System=2,
  Admin=3). Les skills système et admin sont prioritaires dans le prompt mais
  chargés en dernier pour la déduplication.

- **Algorithme de distribution de budget** : `render_lines_with_description_budget`
  distribue le budget résiduel caractère par caractère en tournant sur toutes
  les skills. Les descriptions courtes libèrent leur surplus au profit des
  longues, ce qui évite l'allocation par quota fixe. L'algorithme est O(N×D)
  avec N = nombre de skills et D = longueur max de description.

- **Alias de chemins** : la stratégie d'alias remplace les préfixes communs
  longs par des alias `r0`, `r1`… pour économiser des tokens. Pour les plugins
  marketplace (`plugins/cache/<marketplace>/<plugin>/<version>/`), si la version
  ne contient qu'un seul skill, l'alias remonte jusqu'au répertoire marketplace
  pour mutualiser davantage de préfixe entre plugins.

- **API distante non exposée** : `remote.rs` est compilé mais n'est pas appelé
  par une surface produit active. Les types `RemoteSkillScope` et
  `RemoteSkillProductSurface` et les fonctions `list_remote_skills` /
  `export_remote_skill` constituent une infrastructure prête à l'emploi
  (le commentaire in-code le confirme).

- **Symlinks** : le BFS suit les liens symboliques uniquement pour les scopes
  `Repo`, `User`, `Admin` — pas pour `System` (les skills système sont écrits
  par Coder lui-même et n'ont pas besoin de symlinks). Les symlinks cassés sont
  loggés en `error` et ignorés silencieusement.

- **Protection path traversal dans les icônes** : `resolve_asset_path` rejette
  tout chemin absolu et tout `..` qui ne résout pas sous `plugin/assets/`.
  `lexically_normalize` est utilisé à la place de `canonicalize` pour éviter
  un syscall sur des chemins potentiellement inexistants au moment du chargement.

- **Variables d'environnement communes filtrées** : `is_common_env_var` exclut
  10 noms courants (`PATH`, `HOME`, etc.) du mécanisme de mention `$name` pour
  éviter les faux positifs dans les textes techniques.
