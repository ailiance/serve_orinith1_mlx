# coder-memories-extension

> Extension de la couche 15 qui expose la **lecture du store de mémoires** de
> l'agent : contribution de contexte prompt (résumé mémoire), quatre outils
> dédiés (`add_ad_hoc_note`, `list`, `read`, `search`) et un backend
> filesystem local abstrait derrière un trait `MemoriesBackend`.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-memories-extension` gère l'accès aux **memories** de l'agent : fichiers
Markdown stockés dans `$CODER_HOME/memories/` et accumulés au fil des sessions.
La crate :

- **Contribue un fragment de prompt** (`PromptFragment::developer_policy`)
  contenant le résumé de mémoire (`memory_summary.md`) tronqué à 2 500 tokens,
  ainsi que les instructions d'utilisation du store (template
  `memories/read_path.md`).
- **Expose quatre outils** sous le namespace `"memories"` :
  - `memories/add_ad_hoc_note` — crée une note ad-hoc à la demande de l'utilisateur.
  - `memories/list` — liste fichiers et répertoires d'un chemin du store.
  - `memories/read` — lit le contenu d'un fichier mémoire avec pagination par lignes.
  - `memories/search` — recherche multi-requêtes avec trois modes de correspondance.
- **Abstrait le stockage** derrière `MemoriesBackend` (trait async) ;
  l'implémentation courante est `LocalMemoriesBackend` (FS local Tokio).
- **Sécurise l'accès FS** : interdit les symlinks, les chemins cachés (`.`),
  `..`, les chemins absolus et les traversées non-répertoire.
- **Enregistre des métriques** OTEL par opération (tool, scope, status,
  truncated).

**Ce que la crate ne fait PAS** :
- Elle n'écrit pas dans les fichiers mémoire principaux (`MEMORY.md`,
  `memory_summary.md`, `raw_memories.md`) — seules les notes ad-hoc sont
  créées.
- Elle ne lit pas `$CODER_HOME/memories/` au démarrage : tout est à la demande
  via les outils.
- Elle ne gère pas la compaction ni la synthèse des mémoires (cela appartient
  à d'autres crates).

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-core` — `coder_core::config::Config` (trait bound `ConfigContributor<Config>`).
  - `coder-extension-api` — `ConfigContributor`, `ContextContributor`,
    `ThreadLifecycleContributor`, `ToolContributor`, `ExtensionData`,
    `ExtensionRegistryBuilder`, `PromptFragment`, `ToolExecutor`, `ToolCall`.
  - `coder-features` — `Feature::MemoryTool` (feature flag).
  - `coder-otel` — `MetricsClient`.
  - `coder-tools` — `ResponsesApiNamespace`, `ResponsesApiNamespaceTool`,
    `default_namespace_description`, `ToolOutput`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf`.
  - `coder-utils-output-truncation` — `TruncationPolicy`, `truncate_text`
    (troncature des contenus lus et du résumé mémoire).
  - `coder-utils-template` — `Template` (rendu du template `read_path.md`).
- **Dépendances externes notables** :
  - `async-trait` — implémentations async des traits d'extension.
  - `schemars` — génération de schémas JSON Draft 2019-09 pour les entrées/sorties des outils.
  - `serde` + `serde_json` — sérialisation arguments/réponses.
  - `thiserror` — dérivation de `MemoriesBackendError`.
  - `tokio` (feature `fs`) — I/O filesystem async.
- **Crates dépendantes** :
  - `coder-app-server` — appelle `coder_memories_extension::install` au
    démarrage du serveur pour enregistrer l'extension dans le registre.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les 7 modules, réexporte `install`, définit les constantes de limites et noms d'outils. |
| `backend` | `pub(crate)` | Trait `MemoriesBackend` et tous ses types de requête/réponse/erreur. |
| `extension` | `pub(crate)` | `MemoriesExtension` + `MemoriesExtensionConfig`. Implémente `ContextContributor`, `ThreadLifecycleContributor<Config>`, `ConfigContributor<Config>`, `ToolContributor`. Fonction `install`. |
| `local` | `pub(crate)` | `LocalMemoriesBackend` : implémentation FS de `MemoriesBackend`. Délègue aux sous-modules. |
| `local::ad_hoc_note` | privé | Création de note ad-hoc (`add_ad_hoc_note`). Validation du nom de fichier `YYYY-MM-DDTHH-MM-SS-<slug>.md`. |
| `local::list` | privé | Listage trié et paginé d'un répertoire ou fichier. |
| `local::path` | privé | Utilitaires FS partagés : `read_sorted_dir_paths`, `reject_symlink`, `is_hidden_component`, `is_hidden_path`, `display_relative_path`. |
| `local::read` | privé | Lecture d'un fichier avec offset ligne, limite de lignes et troncature token. |
| `local::search` | privé | Recherche multi-requêtes récursive (`Any`, `AllOnSameLine`, `AllWithinLines`). `SearchMatcher`, `SearchComparison`. |
| `metrics` | `pub(crate)` | `record_tool_call`, `scope_from_path/optional_path`, `truncated_tag`. |
| `prompts` | `pub(crate)` | `build_memory_tool_developer_instructions` — lit `memory_summary.md`, tronque, rend le template. |
| `schema` | `pub(crate)` | `input_schema_for<T>` / `output_schema_for<T>` — génère un schéma JSON Draft 2019-09 épuré (clés extraites seulement). |
| `tools` | `pub(crate)` | `memory_tools(backend, metrics_client)` — construit les 4 `Arc<dyn ToolExecutor>`. Helpers `memory_tool_name`, `memory_function_tool`, `parse_args`, `clamp_max_results`, `backend_error_to_function_call`. |
| `tools::ad_hoc_note` | privé | `AddAdHocNoteTool<B>`. |
| `tools::list` | privé | `ListTool<B>`. |
| `tools::read` | privé | `ReadTool<B>`. |
| `tools::search` | privé | `SearchTool<B>`. |
| `tests` | `#[cfg(test)]` | Tests d'intégration end-to-end (tools, prompts, extension). |
| `prompts_tests` | `#[cfg(test)]` (chemin `prompts_tests.rs`) | Tests du rendu du template. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits)

**`backend`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `trait MemoriesBackend` | `pub(crate)` | Contrat storage : `add_ad_hoc_note`, `list`, `read`, `search`. `Clone + Send + Sync + 'static`. |
| `struct AddAdHocMemoryNoteRequest` | `pub(crate)` | `filename: String`, `note: String`. |
| `struct AddAdHocMemoryNoteResponse` | `pub(crate)` | Struct vide ; `Serialize + JsonSchema`. |
| `struct ListMemoriesRequest` | `pub(crate)` | `path?`, `cursor?`, `max_results`. |
| `struct ListMemoriesResponse` | `pub(crate)` | `path?`, `entries: Vec<MemoryEntry>`, `next_cursor?`, `truncated`. |
| `struct ReadMemoryRequest` | `pub(crate)` | `path`, `line_offset` (1-indexé), `max_lines?`, `max_tokens`. |
| `struct ReadMemoryResponse` | `pub(crate)` | `path`, `start_line_number`, `content`, `truncated`. |
| `struct SearchMemoriesRequest` | `pub(crate)` | `queries`, `match_mode`, `path?`, `cursor?`, `context_lines`, `case_sensitive`, `normalized`, `max_results`. |
| `struct SearchMemoriesResponse` | `pub(crate)` | `queries`, `match_mode`, `path?`, `matches: Vec<MemorySearchMatch>`, `next_cursor?`, `truncated`. |
| `enum SearchMatchMode` | `pub(crate)` | `Any`, `AllOnSameLine`, `AllWithinLines { line_count }`. Sérialisé avec `tag = "type"`. |
| `struct MemoryEntry` | `pub(crate)` | `path: String`, `entry_type: MemoryEntryType`. |
| `enum MemoryEntryType` | `pub(crate)` | `File`, `Directory`. |
| `struct MemorySearchMatch` | `pub(crate)` | `path`, `match_line_number`, `content_start_line_number`, `content`, `matched_queries`. |
| `enum MemoriesBackendError` | `pub(crate)` | 13 variantes : `InvalidFilename`, `EmptyAdHocNote`, `AdHocNoteAlreadyExists`, `InvalidPath`, `InvalidCursor`, `NotFound`, `InvalidLineOffset`, `InvalidMaxLines`, `LineOffsetExceedsFileLength`, `NotFile`, `EmptyQuery`, `InvalidMatchWindow`, `Io(io::Error)`. |

**`extension`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct MemoriesExtension` | `pub(crate)` | `metrics_client: Option<MetricsClient>`. Implémente 4 traits. |
| `struct MemoriesExtensionConfig` | `pub(crate)` | `enabled: bool`, `dedicated_tools: bool`, `coder_home: AbsolutePathBuf`. |

**`local`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct LocalMemoriesBackend` | `pub(crate)` | `root: PathBuf`. Implémente `MemoriesBackend`. |

**`local::search`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SearchMatcher` | privé | `queries`, `prepared_queries`, `comparison: SearchComparison`, `match_mode`. |
| `struct SearchComparison` | privé | `case_sensitive: bool`, `normalized: bool`. |

**`tools`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct AddAdHocNoteTool<B>` | `pub(super)` | Outil d'écriture de note. |
| `struct ListTool<B>` | `pub(super)` | Outil de listage. |
| `struct ReadTool<B>` | `pub(super)` | Outil de lecture. |
| `struct SearchTool<B>` | `pub(super)` | Outil de recherche. |
| `struct AddAdHocNoteArgs` | privé | `filename: String`, `note: String`. |
| `struct ListArgs` | privé | `path?`, `cursor?`, `max_results?`. |
| `struct ReadArgs` | privé | `path`, `line_offset?`, `max_lines?`. |
| `struct SearchArgs` | privé | `queries`, `match_mode?`, `path?`, `cursor?`, `context_lines?`, `case_sensitive?`, `normalized?`, `max_results?`. |

### 4.2 Fonctions et méthodes

**`MemoriesBackendError`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `invalid_filename(filename, reason) -> Self` | `pub(crate)` | Constructeur ergonomique. |
| `invalid_path(path, reason) -> Self` | `pub(crate)` | Constructeur ergonomique. |
| `invalid_cursor(cursor, reason) -> Self` | `pub(crate)` | Constructeur ergonomique. |

**`LocalMemoriesBackend`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `from_coder_home(coder_home) -> Self` | `pub(crate)` | Racine = `$CODER_HOME/memories`. |
| `from_memory_root(root) -> Self` | `pub(crate)` | Racine arbitraire (tests). |
| `resolve_scoped_path(relative_path?) -> Result<PathBuf, MemoriesBackendError>` | `async` privé | Valide et résout un chemin relatif sous `root` : rejette `..`, racines absolues, composants cachés, symlinks et traversées non-répertoire. |
| `metadata_or_none(path) -> Result<Option<Metadata>, MemoriesBackendError>` | `async` privé | Lit les métadonnées via `symlink_metadata` ; retourne `None` si `NotFound`. |

**`local::path`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `read_sorted_dir_paths(dir) -> Result<Vec<PathBuf>>` | `pub(super)` | Lecture triée d'un répertoire. |
| `reject_symlink(path, metadata) -> Result<()>` | `pub(super)` | Erreur si le fichier est un symlink. |
| `is_hidden_component(component) -> bool` | `pub(super)` | `true` pour `Component::Normal` commençant par `.`. |
| `is_hidden_path(path) -> bool` | `pub(super)` | `true` si `file_name()` commence par `.`. |
| `display_relative_path(root, path) -> String` | `pub(super)` | Chemin relatif à `root` en notation `/`. |

**`local::ad_hoc_note`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `add_ad_hoc_note(backend, request) -> Result<AddAdHocMemoryNoteResponse>` | `pub(super)` | Valide le nom de fichier, crée les répertoires `extensions/ad_hoc/notes/`, écrit le fichier avec `create_new(true)`. |
| `validate_filename(filename) -> Result<()>` | privé | Format `YYYY-MM-DDTHH-MM-SS-<slug>.md` ; slug `[a-z0-9-]`, 1-80 octets ; total ≤ 128 octets. |
| `has_valid_timestamp_prefix(stem) -> bool` | privé | Vérification byte-à-byte des séparateurs `-`, `T`. |

**`local::read`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `read(backend, request) -> Result<ReadMemoryResponse>` | `pub(super)` | Lit le fichier entier, calcule les offsets bytes des lignes, tronque via `truncate_text`. |
| `line_start_byte_offset(content, line_offset) -> Result<usize>` | privé | Retourne le byte d'entrée de la ligne `line_offset` (1-indexé). |
| `line_end_byte_offset(content, start_byte, max_lines?) -> usize` | privé | Retourne le byte de fin après `max_lines` lignes. |

**`local::search`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `search(backend, request) -> Result<SearchMemoriesResponse>` | `pub(super)` | Point d'entrée récursif ; construit `SearchMatcher`, appelle `search_entries`, trie par `(path, match_line_number)`, pagine. |
| `SearchMatcher::new(queries, mode, case_sensitive, normalized) -> Result<Self>` | privé | Prépare les requêtes normalisées ; rejette les requêtes vides après normalisation. |
| `SearchMatcher::matched_query_flags(line) -> Vec<bool>` | privé | Retourne un vecteur de présence pour chaque requête dans la ligne. |
| `SearchComparison::prepare(value) -> Cow<str>` | privé | Lowercase si `!case_sensitive` ; garde seulement les alphanumérique si `normalized`. |

**`prompts`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `build_memory_tool_developer_instructions(coder_home) -> Option<String>` | `pub(crate)` | Lit et tronque `memory_summary.md` (2 500 tokens), rend le template `read_path.md`. Retourne `None` si vide ou absent. |

**`schema`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `input_schema_for<T: JsonSchema>() -> Value` | `pub(crate)` | Schéma Draft 2019-09, `option_add_null_type = false`. |
| `output_schema_for<T: JsonSchema>() -> Value` | `pub(crate)` | Schéma Draft 2019-09, `option_add_null_type = true`. |

**`tools`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `memory_tools(backend, metrics_client) -> Vec<Arc<dyn ToolExecutor<ToolCall>>>` | `pub(crate)` | Construit les 4 outils dans l'ordre : `add_ad_hoc_note`, `list`, `read`, `search`. |
| `memory_tool_name(name) -> ToolName` | `pub(super)` | `ToolName::namespaced("memories", name)`. |
| `memory_function_tool<I, O>(name, description) -> ToolSpec` | `pub(super)` | `ToolSpec::Namespace` avec un seul outil `Function` ; schémas générés via `schema::input/output_schema_for`. |
| `parse_args<T>(call) -> Result<T, FunctionCallError>` | privé | Désérialise les arguments JSON ; corps vide → objet vide. |
| `clamp_max_results(requested?, default, max) -> usize` | privé | `clamp(1, max)` avec fallback `default`. |
| `backend_error_to_function_call(err) -> FunctionCallError` | privé | `Io` → `Fatal` ; tout le reste → `RespondToModel`. |

**`extension`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `install(registry, metrics_client)` | **pub** | Unique export public : crée `MemoriesExtension`, enregistre 4 contributors. |
| `MemoriesExtensionConfig::from_config(config) -> Self` | privé | Lit `features`, `memories.use_memories`, `memories.dedicated_tools`, `coder_home`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DEFAULT_LIST_MAX_RESULTS` | `pub(crate) const usize` | `lib.rs` | `2_000` |
| `MAX_LIST_RESULTS` | `pub(crate) const usize` | `lib.rs` | `2_000` |
| `DEFAULT_SEARCH_MAX_RESULTS` | `pub(crate) const usize` | `lib.rs` | `200` |
| `MAX_SEARCH_RESULTS` | `pub(crate) const usize` | `lib.rs` | `200` |
| `DEFAULT_READ_MAX_TOKENS` | `pub(crate) const usize` | `lib.rs` | `20_000` |
| `MEMORY_TOOL_DEVELOPER_INSTRUCTIONS_SUMMARY_TOKEN_LIMIT` | `pub(crate) const usize` | `lib.rs` | `2_500` |
| `MEMORY_TOOLS_NAMESPACE` | `pub(crate) const &str` | `lib.rs` | `"memories"` |
| `ADD_AD_HOC_NOTE_TOOL_NAME` | `pub(crate) const &str` | `lib.rs` | `"add_ad_hoc_note"` |
| `LIST_TOOL_NAME` | `pub(crate) const &str` | `lib.rs` | `"list"` |
| `READ_TOOL_NAME` | `pub(crate) const &str` | `lib.rs` | `"read"` |
| `SEARCH_TOOL_NAME` | `pub(crate) const &str` | `lib.rs` | `"search"` |
| `MEMORIES_TOOL_CALL_METRIC` | `pub(crate) const &str` | `metrics` | `"coder.memories.tool.call"` |
| `AD_HOC_NOTES_DIR` | privé `const &[&str]` | `local::ad_hoc_note` | `["extensions", "ad_hoc", "notes"]` |
| `AD_HOC_NOTE_FILENAME_MAX_BYTES` | privé `const usize` | `local::ad_hoc_note` | `128` |
| `AD_HOC_NOTE_SLUG_MAX_BYTES` | privé `const usize` | `local::ad_hoc_note` | `80` |
| `TIMESTAMP_PREFIX_LEN` | privé `const usize` | `local::ad_hoc_note` | `20` (longueur de `"YYYY-MM-DDTHH-MM-SS-"`) |
| `MEMORY_TOOL_DEVELOPER_INSTRUCTIONS_TEMPLATE` | privé `static LazyLock<Template>` | `prompts` | Template `memories/read_path.md` compilé à la première utilisation. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `install` | `extension::install` |

> Seule `install` est publique. `MemoriesBackend`, les types de requête/réponse,
> `LocalMemoriesBackend` et tous les outils sont `pub(crate)`.

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_memories_extension"]
        LIB["lib.rs\ninstall (pub use)\nconstantes"]

        subgraph ext["mod extension (pub crate)"]
            MEMEXT["MemoriesExtension\nContextContributor\nThreadLifecycleContributor\nConfigContributor\nToolContributor"]
            EXTCFG["MemoriesExtensionConfig\nenabled, dedicated_tools, coder_home"]
            INSTALL["install()"]
        end

        subgraph bk["mod backend (pub crate)"]
            TRAIT["trait MemoriesBackend\nadd_ad_hoc_note / list / read / search"]
            TYPES["Req/Resp types\nMemoriesBackendError"]
        end

        subgraph lc["mod local (pub crate)"]
            LMBE["LocalMemoriesBackend\nroot: PathBuf\nresolve_scoped_path"]
            subgraph lsub["sous-modules privés"]
                LADN["ad_hoc_note\nvalidate_filename"]
                LLIST["list\nlistage trié + pagine"]
                LREAD["read\noffset ligne + tronc token"]
                LSEARCH["search\nSearchMatcher\nSearchComparison"]
                LPATH["path\nreject_symlink\nis_hidden_*\ndisplay_relative_path"]
            end
        end

        subgraph tl["mod tools (pub crate)"]
            MTOOLS["memory_tools()\nmemory_function_tool()"]
            TLADN["AddAdHocNoteTool"]
            TLLIST["ListTool"]
            TLREAD["ReadTool"]
            TLSEARCH["SearchTool"]
        end

        subgraph pr["mod prompts (pub crate)"]
            PROMPTBLD["build_memory_tool_developer_instructions\nread memory_summary.md\ntronque 2500 tokens\nrend template"]
        end

        subgraph sch["mod schema (pub crate)"]
            SCHEMA["input_schema_for\noutput_schema_for\nDraft 2019-09"]
        end

        subgraph met["mod metrics (pub crate)"]
            METRICS["record_tool_call\nscope_from_path\ntruncated_tag"]
        end
    end

    INSTALL --> MEMEXT
    MEMEXT --> EXTCFG
    MEMEXT --> PROMPTBLD
    MEMEXT --> MTOOLS
    MTOOLS --> TLADN & TLLIST & TLREAD & TLSEARCH
    TLADN & TLLIST & TLREAD & TLSEARCH --> TRAIT
    LMBE --> LADN & LLIST & LREAD & LSEARCH
    LADN & LLIST & LREAD & LSEARCH --> LPATH
    TRAIT -.->|"impl"| LMBE
    TLADN & TLLIST & TLREAD & TLSEARCH -.->|"backend: B"| TRAIT
    MTOOLS --> SCHEMA
    TLADN & TLLIST & TLREAD & TLSEARCH --> METRICS
    LIB --> INSTALL

    crate -.->|"Config"| CORE["coder-core"]
    crate -.->|"Feature::MemoryTool"| FEAT["coder-features"]
    crate -.->|"MetricsClient"| OTEL["coder-otel"]
    crate -.->|"ExtensionRegistryBuilder"| EXTAPI["coder-extension-api"]
    crate -.->|"truncate_text"| TRUNCOUT["coder-utils-output-truncation"]
    crate -.->|"Template"| TMPL["coder-utils-template"]
    crate -.->|"AbsolutePathBuf"| ABSP["coder-utils-absolute-path"]
```

---

## 6. Diagramme de flux (recherche `memories/search` sur un répertoire)

```mermaid
flowchart TD
    A["Agent: search(queries, match_mode, path?, cursor?, context_lines, ...)"]
    A --> B["tools::SearchTool::handle(call)"]
    B --> C["parse_args<SearchArgs>"]
    C --> D["SearchArgs::into_request()"]
    D --> E["LocalMemoriesBackend::search(request)"]
    E --> F["valider queries et match_mode"]
    F --> G["resolve_scoped_path(path?)"]
    G --> H{"fichier ou répertoire ?"}
    H -->|"fichier"| I["search_file(root, path, matcher, context, matches)"]
    H -->|"répertoire"| J["BFS récursif via pending: Vec<PathBuf>"]
    J --> K["Pour chaque entrée non-cachée non-symlink"]
    K -->|"sous-répertoire"| J
    K -->|"fichier"| I
    I --> L["lire fichier UTF-8\ncollect lines"]
    L --> M["matched_query_flags par ligne"]
    M --> N{"match_mode ?"}
    N -->|"Any"| O["une requête matchée → push match"]
    N -->|"AllOnSameLine"| P["toutes requêtes matchées sur même ligne"]
    N -->|"AllWithinLines"| Q["fenêtre glissante line_count\nélimine fenêtres redondantes"]
    O & P & Q --> R["build_search_match(context_lines)"]
    R --> S["matches accumulés"]
    S --> T["sort by path, match_line_number"]
    T --> U["paginer avec cursor/max_results"]
    U --> V["record_tool_call(scope, success, truncated)"]
    V --> W["JsonToolOutput(SearchMemoriesResponse)"]
```

---

## 7. Diagramme de séquence (contribution de contexte prompt au démarrage d'un tour)

```mermaid
sequenceDiagram
    participant Registry as "ExtensionRegistry"
    participant Ext as "MemoriesExtension"
    participant Store as "ExtensionData (thread_store)"
    participant Prompts as "build_memory_tool_developer_instructions"
    participant FS as "tokio::fs (memory_summary.md)"
    participant Template as "LazyLock Template"

    Registry->>Ext: contribute(session_store, thread_store)
    Ext->>Store: get::<MemoriesExtensionConfig>()
    alt config absente
        Store-->>Ext: None
        Ext-->>Registry: Vec::new()
    else config.enabled == false
        Store-->>Ext: Some(config)
        Ext-->>Registry: Vec::new()
    else config.enabled == true
        Store-->>Ext: Some(config)
        Ext->>Prompts: build_memory_tool_developer_instructions(&config.coder_home)
        Prompts->>FS: read_to_string(coder_home/memories/memory_summary.md)
        alt fichier absent ou vide
            FS-->>Prompts: Err / ""
            Prompts-->>Ext: None
            Ext-->>Registry: Vec::new()
        else
            FS-->>Prompts: Ok(content)
            Prompts->>Prompts: truncate_text(content, Tokens(2500))
            Prompts->>Template: render([base_path, memory_summary])
            Template-->>Prompts: Ok(String)
            Prompts-->>Ext: Some(instructions)
            Ext->>Ext: PromptFragment::developer_policy(instructions)
            Ext-->>Registry: vec![fragment]
        end
    end
```

---

## 8. Points d'attention

- **`dedicated_tools`** : les outils ne sont contribués que si
  `config.enabled && config.dedicated_tools`. La contribution de contexte
  (fragment de prompt) fonctionne indépendamment de `dedicated_tools` (elle
  ne dépend que de `enabled`). Ce découplage permet d'activer le contexte
  mémoire sans ouvrir les outils dédiés (ex. quand l'accès mémoire passe par
  un autre canal).

- **`resolve_scoped_path` est la porte de sécurité centrale** : elle valide
  chaque composant de chemin (`..`, racine absolue, `Prefix`, composants
  cachés), vérifie l'absence de symlink et s'assure qu'on ne traverse pas un
  fichier non-répertoire. Tout contournement ouvrirait un path-traversal vers
  `$CODER_HOME`.

- **Pagination par offset entier** : les curseurs de `list` et `search` sont
  des entiers stringifiés (offset dans le vecteur résultant). Ce modèle est
  simple mais **non-stable** si le store change entre deux appels (insertions
  concurrentes). Acceptable pour le cas d'usage (lecture agent séquentielle).

- **`AllWithinLines` élimine les fenêtres redondantes** : le post-traitement
  supprime toute fenêtre qui en contient strictement une autre. Cela peut
  éliminer des correspondances légitimes si deux fenêtres partagent les mêmes
  bornes. La déduplication est intentionnelle (éviter les doublons) mais mérite
  attention pour des patterns de recherche complexes.

- **`create_new(true)` pour les notes ad-hoc** : l'écriture utilise
  `OpenOptions::create_new(true)` (atomique sur POSIX). Un conflit de nom
  (fichier existant) retourne `AdHocNoteAlreadyExists` → `RespondToModel` ; le
  modèle doit choisir un nom différent. Ce n'est pas une protection de sécurité
  mais une garantie d'idempotence.

- **Non-UTF-8 ignoré dans `search`** : `search_file` intercepte
  `ErrorKind::InvalidData` (fichier binaire ou encodage invalide) et passe
  silencieusement au fichier suivant. Les fichiers non-UTF-8 ne sont jamais
  retournés dans les résultats de recherche.

- **Template `LazyLock` panique au premier accès** : si le template embarqué
  `memories/read_path.md` est syntaxiquement invalide, le process panique à la
  première contribution de contexte. C'est un invariant de build, pas une
  erreur runtime.

- **Schémas JSON Draft 2019-09 épurés** : `schema_for` dans `schema.rs` extrait
  uniquement les clés `properties`, `required`, `type`, `additionalProperties`,
  `$defs`, `definitions` du schéma complet. Cela produit des schémas plus
  compacts compatibles avec l'API Responses, mais supprime les métadonnées
  JSON Schema non reconnues par l'API.

- **Métriques :** le tag `scope` est calculé via `scope_from_path` qui reconnaît
  les chemins canoniques (`MEMORY.md`, `memory_summary.md`, `raw_memories.md`,
  `rollout_summaries`, `skills`, `extensions/ad_hoc/notes`) et retourne
  `"other"` sinon. Toute réorganisation du store invalide silencieusement ces
  tags de métriques.
