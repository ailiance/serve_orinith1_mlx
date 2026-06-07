# coder-external-agent-migration

> Couche de migration one-shot pour importer la configuration d'un agent
> externe (Claude/claude-code) vers Coder : configuration MCP, hooks,
> sous-agents et commandes slash.

| | |
|---|---|
| **Couche** | 10 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-external-agent-migration` fournit des fonctions pures de lecture/écriture
sur le système de fichiers permettant de convertir la configuration d'un agent
source (hardcodé : `"claude"`) en configuration Coder. Elle couvre quatre
domaines de migration :

1. **Configuration MCP** : lit les fichiers `.mcp.json` et `.claude.json`
   (projet et home), fusionne les serveurs, filtre les entrées invalides
   (placeholders `${…}`, transports non supportés, serveurs désactivés) et
   produit un document TOML `[mcp_servers]`.

2. **Hooks** : lit `settings.json` et `settings.local.json`, convertit les
   groupes de hooks compatibles (type `command`, synchrones, sans champs
   avancés) et réécrit les chemins pointant vers le répertoire `hooks/` source
   en chemins absolus single-quotés vers le répertoire cible.

3. **Sous-agents** : parse les fichiers Markdown avec frontmatter YAML des
   répertoires d'agents, extrait les métadonnées (`name`, `description`,
   `permissionMode`, `effort`) et génère des fichiers `.toml` au format Coder.

4. **Commandes slash** : transforme les commandes Markdown en skills Coder
   (`SKILL.md`) en filtrant celles dont le template utilise des fonctionnalités
   non supportées (`$ARGUMENTS`, `{{…}}`, `@fichier`, etc.) et en éliminant les
   collisions de nom par slugification.

**Ce que la crate ne fait PAS** : elle n'effectue aucune I/O réseau, ne valide
pas les configurations Coder en aval, ne gère pas les formats de configuration
autres que JSON/YAML/TOML, et ne supprime jamais la configuration source.

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-hooks` — constantes `HOOK_EVENT_NAMES` et
    `HOOK_EVENT_NAMES_WITH_MATCHERS` utilisées pour l'itération et la
    détermination du champ `matcher`.
- **Dépendances externes notables** :
  - `serde_json` — lecture/écriture de la configuration JSON (MCP, hooks).
  - `serde_yaml` — parsing du frontmatter YAML des fichiers Markdown.
  - `toml` — génération des fichiers `.toml` (agents, `[mcp_servers]`).
  - (dev) `pretty_assertions`, `tempfile` — tests unitaires sur FS temporaire.
- **Crates dépendantes** :
  - `coder-app-server` — orchestre la migration depuis le flux d'onboarding.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier source. Déclare toutes les fonctions publiques et privées, les types internes, les constantes et les tests. |

Toute la logique est monolithique dans `src/lib.rs` (~2 142 lignes). Aucun
sous-module déclaré.

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ParsedDocument` | privé | Document Markdown parsé : `frontmatter: BTreeMap<String, FrontmatterValue>`, `body: String`, `frontmatter_error: Option<String>`. |
| `enum FrontmatterValue` | privé | Valeur de frontmatter : `Scalar(String)` (scalaires YAML) ou `Other` (tableaux, mappings, null). |
| `impl FrontmatterValue` | privé | `as_scalar(&self) -> Option<&str>` — accès typé à la variante scalaire. |
| `struct AgentMetadata` | privé | Métadonnées d'un sous-agent : `name`, `description`, `permission_mode: Option<String>`, `effort: Option<String>`. |
| `enum McpServerMerge` | privé | Stratégie de fusion des serveurs MCP : `Overwrite` (repo surécrit home) ou `PreserveExisting` (home ne surécrit pas repo). |

### 4.2 Fonctions et méthodes

**API publique**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `build_mcp_config_from_external(source_root, external_agent_home, settings) -> io::Result<TomlValue>` | **pub** | Lit les fichiers MCP sources, applique les filtres d'activation/désactivation et produit un `TomlValue::Table { mcp_servers: … }` (vide si aucun serveur valide). |
| `hooks_migration_description(source_external_agent_dir, target_hooks) -> io::Result<Option<String>>` | **pub** | Retourne une description lisible de la migration de hooks, ou `None` s'il n'y a rien à migrer. |
| `hook_migration_event_names(source_external_agent_dir, target_hooks) -> io::Result<Vec<String>>` | **pub** | Retourne les noms d'événements pour lesquels des hooks migrables ont été trouvés. |
| `import_hooks(source_external_agent_dir, target_hooks) -> io::Result<bool>` | **pub** | Écrit `hooks.json` dans le répertoire cible (avec copie des scripts), si le fichier est absent ou vide. Retourne `true` si des hooks actifs ont été écrits. |
| `count_missing_subagents(source_agents, target_agents) -> io::Result<usize>` | **pub** | Compte les sous-agents sources sans équivalent dans `target_agents`. |
| `missing_subagent_names(source_agents, target_agents) -> io::Result<Vec<String>>` | **pub** | Liste les noms des sous-agents sources manquants dans `target_agents`. |
| `import_subagents(source_agents, target_agents) -> io::Result<usize>` | **pub** | Importe les sous-agents manquants en générant des `.toml`. Retourne le nombre importés. |
| `count_missing_commands(source_commands, target_skills) -> io::Result<usize>` | **pub** | Compte les commandes sources sans skill équivalent dans `target_skills`. |
| `missing_command_names(source_commands, target_skills) -> io::Result<Vec<String>>` | **pub** | Liste les noms slugifiés des commandes sources manquantes. |
| `import_commands(source_commands, target_skills) -> io::Result<usize>` | **pub** | Importe les commandes supportées en créant `target_skills/<name>/SKILL.md`. Retourne le nombre importés. |

**Fonctions privées — MCP**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `read_external_mcp_servers(source_root, external_agent_home) -> io::Result<BTreeMap<String, JsonValue>>` | privé | Agrège les serveurs MCP depuis `.mcp.json`, `.claude.json` (repo) et `.claude.json` (home), avec priorité repo > home. |
| `append_external_agent_project_mcp_servers(source_file, source_root, servers) -> io::Result<()>` | privé | Ajoute les serveurs du `.claude.json` home correspondant au projet courant (stratégie `PreserveExisting`). |
| `append_mcp_servers_from_value(value, servers, merge)` | privé | Itère sur `mcpServers` d'un objet JSON et applique la stratégie de fusion. |
| `project_path_matches_source_root(project_path, source_root) -> bool` | privé | Compare un chemin de projet (comparaison canonique) avec `source_root`. |
| `mcp_server_toml_table(server_name, server_config, enabled_servers, disabled_servers) -> Option<Map>` | privé | Construit le tableau TOML d'un serveur MCP (stdio ou http/streamable_http). Retourne `None` si désactivé, transport inconnu ou placeholders. |
| `mcp_server_is_disabled(server_name, server_config, enabled_servers, disabled_servers) -> bool` | privé | Vérifie les règles de désactivation : champ `enabled`/`disabled`, liste `enabledMcpjsonServers`, liste `disabledMcpjsonServers`. |
| `append_header_config(table, headers) -> Option<()>` | privé | Convertit les en-têtes HTTP : Bearer → `bearer_token_env_var`, placeholder simple → `env_http_headers`, statique → `http_headers`. Retourne `None` si placeholder complexe. |
| `append_env_config(table, env) -> Option<()>` | privé | Convertit les variables d'env : auto-référence → `env_vars`, statique → `env`. Retourne `None` si placeholder complexe. |
| `parse_env_placeholder(value) -> Option<String>` | privé | Extrait le nom de variable depuis `${VAR}` ou `${VAR:-défaut}`. Valide les identifiants shell. |
| `contains_env_placeholder(value) -> bool` | privé | Détecte la présence de `${` dans une chaîne. |

**Fonctions privées — Hooks**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `hook_migration(source_external_agent_dir, target_config_dir) -> io::Result<serde_json::Map<…>>` | privé | Lit `settings.json` + `settings.local.json`, applique `disableAllHooks`, retourne la carte événement → groupes migrés. |
| `append_convertible_hook_groups(settings, hooks_payload, target_config_dir)` | privé | Pour chaque événement connu, filtre les groupes compatibles (sans `if`, sans champs inconnus) et les hooks de type `command` synchrones. Réécrit les chemins et les termes agent externe. |
| `rewrite_hook_command(command, target_config_dir) -> String` | privé | Applique les trois passes de réécriture de chemins (quoted single, quoted double, unquoted) sauf sur Windows. |
| `replace_quoted_hook_paths(command, quote, source_hooks_path, target_hooks_dir) -> String` | privé | Recherche et remplace les chemins dans les segments quotés (simple ou double). |
| `replace_unquoted_hook_paths(command, source_hooks_path, target_hooks_dir) -> String` | privé | Recherche et remplace les chemins non quotés en dehors des quotes shell. |
| `find_unquoted_source_hook_path(command, source_hooks_path, start) -> Option<usize>` | privé | Automate à états pour trouver `source_hooks_path` hors quotes et échappements. |
| `is_pure_shell_path_content(content, source_hooks_start) -> bool` | privé | Vérifie que le préfixe du chemin est vide, `./` ou une extension de chemin simple (pas de frontière shell). |
| `shell_path_start(command, end) -> usize` | privé | Trouve le début du token de chemin en cherchant la dernière frontière shell avant `end`. |
| `shell_path_end(command, start) -> usize` | privé | Trouve la fin du token de chemin (frontière shell ou fin de chaîne), en tenant compte des `\`. |
| `is_shell_path_boundary(ch) -> bool` | privé | Espace, `=`, `;`, `\|`, `&`, `<`, `>`, `(`, `)`. |
| `is_assignment_value_start(command, path_start) -> bool` | privé | `true` si le caractère juste avant `path_start` est `=`. |
| `target_hook_path_replacement(target_hooks_dir, path, source_hooks_start, suffix) -> Option<String>` | privé | Construit la chaîne de remplacement single-quoted si le chemin est pur et le suffixe statique. |
| `is_static_hook_path_suffix(suffix) -> bool` | privé | `true` si le suffixe ne contient ni shell-expand (`$`, `` ` ``, `*`, `?`, `[`, `{`, `}`, `\`) ni vide. |
| `looks_like_windows_hook_command(command) -> bool` | privé | Détecte backslash-path ou `%VAR%`/`$env:VAR` Windows. |
| `shell_single_quote(value) -> String` | privé | Entoure de `'…'` en échappant les `'` internes par `'\''`. |
| `copy_hook_scripts(source_external_agent_dir, target_config_dir) -> io::Result<()>` | privé | Copie récursivement le répertoire `hooks/` source vers la cible, sans écraser les fichiers existants. |
| `copy_dir_recursive_skip_existing(source, target) -> io::Result<()>` | privé | Copie récursive fichier par fichier, skip si cible existe déjà. |

**Fonctions privées — Sous-agents**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `agent_source_files(source_agents) -> io::Result<Vec<PathBuf>>` | privé | Liste les fichiers `.md` du répertoire (hors `README.md`), triés. |
| `subagent_target_file(source_file, target_agents) -> Option<PathBuf>` | privé | Dérive le chemin cible `.toml` depuis le nom de fichier source. |
| `agent_metadata(document) -> Option<AgentMetadata>` | privé | Extrait les métadonnées si `name`, `description` et `body` sont présents et que le frontmatter est valide. |
| `render_agent_toml(body, metadata) -> io::Result<String>` | privé | Sérialise un agent en TOML (`name`, `description`, optionnels `model_reasoning_effort` et `sandbox_mode`, `developer_instructions`). |
| `render_agent_body(body) -> String` | privé | Réécrit les termes agent source et renvoie un fallback si le corps est vide. |
| `map_agent_reasoning_effort(effort) -> Option<String>` | privé | Mappe `"max"` → `"xhigh"`, passe les valeurs connues (`none`/`minimal`/`low`/`medium`/`high`/`xhigh`), rejette les autres. |
| `map_agent_permission_mode(permission_mode) -> Option<&'static str>` | privé | `"acceptEdits"` → `"workspace-write"`, `"readOnly"` → `"read-only"`, reste → `None`. |

**Fonctions privées — Commandes**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `command_source_files(source_commands) -> io::Result<Vec<PathBuf>>` | privé | Collecte récursivement tous les `.md` dans `source_commands`, triés. |
| `unique_supported_command_sources(source_commands) -> io::Result<Vec<(PathBuf, String)>>` | privé | Retourne les paires `(fichier, nom-slug)` en excluant les collisions de slug (deux fichiers → même nom). |
| `collect_markdown_files(dir, files) -> io::Result<()>` | privé | Traversée récursive FS pour collecter les `.md`. |
| `command_skill_name(source_commands, source_file) -> String` | privé | Slugifie `source-command-<chemin-relatif>`. |
| `command_skill_name_if_supported(source_commands, source_file, document) -> Option<String>` | privé | Filtre les commandes : README exclus, nom ≤ 64 chars, description ≤ 1 024 chars, pas de fonctionnalités non supportées. |
| `command_skill_description(document, _source_name) -> Option<String>` | privé | Extrait `description` du frontmatter (non vide). |
| `command_source_name(source_commands, source_file) -> String` | privé | Chemin relatif sans extension, composants joints par `-`. |
| `render_command_skill(body, name, description, source_name) -> String` | privé | Génère le contenu `SKILL.md` avec frontmatter YAML et section template. |
| `has_unsupported_command_template_features(template) -> bool` | privé | Détecte `$ARGUMENTS`, `$1`…`$9`, `{{…}}`, `!`\`…``, `@fichier`. |
| `contains_numbered_argument_placeholder(template) -> bool` | privé | Détecte `$<chiffre>` via fenêtre glissante sur les octets. |

**Fonctions privées — Utilities**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `parse_document(source_file) -> io::Result<ParsedDocument>` | privé | Lit le fichier et délègue à `parse_document_content`. |
| `parse_document_content(content) -> ParsedDocument` | privé | Sépare le frontmatter `---\n…\n---` du corps (supporte CRLF). |
| `frontmatter_end(rest) -> Option<(usize, usize)>` | privé | Trouve le délimiteur de fin de frontmatter le plus court (6 variantes CRLF/LF). |
| `parse_frontmatter(raw) -> (BTreeMap<…>, Option<String>)` | privé | Parse YAML, extrait les clés scalaires (string/bool/number). |
| `frontmatter_value_from_yaml(value) -> FrontmatterValue` | privé | Convertit `YamlValue` → `Scalar` ou `Other`. |
| `frontmatter_string(frontmatter, key) -> Option<String>` | privé | Accès raccourci aux scalaires du frontmatter. |
| `rewrite_external_agent_terms(content) -> String` | privé | Remplace `claude.md` → `AGENTS.md` et les variantes de `claude`/`claude code`/… → `Coder` (insensible à la casse, frontières de mot). |
| `replace_case_insensitive_with_boundaries(input, needle, replacement) -> String` | privé | Recherche insensible à la casse avec vérification de frontière de mot (`\w` = alphanum + `_`). |
| `is_word_byte(byte) -> bool` | privé | Alphanumérique ASCII ou `_`. |
| `json_string_vec(value) -> Vec<String>` | privé | Extrait un `Vec<String>` depuis un tableau JSON ou une valeur scalaire JSON. |
| `json_string(value) -> Option<String>` | privé | Convertit un `JsonValue` scalaire (string/bool/number) en `String`. |
| `json_u64(value) -> Option<u64>` | privé | Parse un `JsonValue` numérique ou string en `u64`. |
| `yaml_string(value) -> String` | privé | Sérialise une chaîne en valeur YAML double-quotée (`"…"`). |
| `slugify_name(value) -> String` | privé | Convertit en slug ASCII minuscule avec `-` comme séparateur, fallback `"migrated"`. |
| `is_missing_or_empty_text_file(path) -> io::Result<bool>` | privé | Vrai si le fichier n'existe pas ou est vide (après trim). |
| `invalid_data_error(message) -> io::Error` | privé | Crée une `io::Error` de type `InvalidData`. |
| `external_agent_config_dir() -> String` | privé | `".claude"`. |
| `external_agent_project_config_file() -> String` | privé | `".claude.json"`. |
| `external_agent_project_dir_env_var() -> String` | privé | `"CLAUDE_PROJECT_DIR"`. |
| `external_agent_doc_file_name() -> String` | privé | `"claude.md"`. |
| `external_agent_term_variants() -> [String; 5]` | privé | `["claude code", "claude-code", "claude_code", "claudecode", "claude"]`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Valeur / Rôle |
|---------|-----------|---------------|
| `SOURCE_EXTERNAL_AGENT_NAME` | privé `const &str` | `"claude"` — nom de l'agent source, sert de base à toutes les fonctions `external_agent_*`. |
| `EXTERNAL_AGENT_MCP_CONFIG_FILE` | privé `const &str` | `".mcp.json"`. |
| `EXTERNAL_AGENT_HOOKS_SUBDIR` | privé `const &str` | `"hooks"` — sous-répertoire des scripts hooks sources. |
| `EXTERNAL_AGENT_MIGRATED_HOOKS_SUBDIR` | privé `const &str` | `"hooks"` — sous-répertoire de destination des scripts migrés. |
| `COMMAND_SKILL_PREFIX` | privé `const &str` | `"source-command"` — préfixe du slug des skills migrés depuis des commandes. |
| `MAX_SKILL_NAME_LEN` | privé `const usize` | `64` — longueur maximale d'un nom de skill Coder. |
| `MAX_SKILL_DESCRIPTION_LEN` | privé `const usize` | `1024` — longueur maximale d'une description de skill. |

### 4.4 API publique exportée (`pub use`)

Aucune réexportation. Toutes les fonctions publiques sont définies directement
dans `lib.rs`.

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_external_agent_migration (lib.rs)"]
        MCP["MCP\nbuild_mcp_config_from_external\nread_external_mcp_servers\nmcp_server_toml_table\nappend_env/header_config"]
        HOOKS["Hooks\nimport_hooks\nhook_migration\nappend_convertible_hook_groups\nrewrite_hook_command\ncopy_hook_scripts"]
        AGENTS["Sous-agents\nimport_subagents\nmissing_subagent_names\nagent_metadata\nrender_agent_toml"]
        CMDS["Commandes\nimport_commands\nmissing_command_names\ncommand_skill_name_if_supported\nrender_command_skill"]
        UTILS["Utilitaires\nparse_document_content\nrewrite_external_agent_terms\nslugify_name\njson_string / yaml_string"]

        MCP --> UTILS
        HOOKS --> UTILS
        AGENTS --> UTILS
        CMDS --> UTILS
    end

    CODERHOOKS["coder-hooks\nHOOK_EVENT_NAMES\nHOOK_EVENT_NAMES_WITH_MATCHERS"]
    SERDEJSON["serde_json\nJsonValue"]
    SERDEYAML["serde_yaml\nYamlValue"]
    TOML["toml\nTomlValue"]
    FS["std::fs\nI/O fichier"]

    HOOKS -.->|"lit les noms"| CODERHOOKS
    MCP -.->|"sérialise"| TOML
    MCP -.->|"parse"| SERDEJSON
    AGENTS -.->|"sérialise"| TOML
    AGENTS -.->|"parse"| SERDEYAML
    HOOKS -.->|"sérialise"| SERDEJSON
    CMDS -.->|"parse"| SERDEYAML
    MCP -.->|"lit"| FS
    HOOKS -.->|"lit/écrit"| FS
    AGENTS -.->|"lit/écrit"| FS
    CMDS -.->|"lit/écrit"| FS
```

---

## 6. Diagramme de flux (migration MCP complète)

```mermaid
flowchart TD
    A["build_mcp_config_from_external(source_root, external_agent_home, settings)"] --> B["read_external_mcp_servers(source_root, external_agent_home)"]
    B --> C["Lit .mcp.json → append_mcp_servers Overwrite"]
    B --> D["Lit .claude.json (projet) → append Overwrite\n+ entrées 'projects' matchant source_root"]
    B --> E{"external_agent_home fourni\net != source_root ?"}
    E -->|oui| F["Lit .claude.json (home)\nentrées 'projects' matchant source_root\n→ append PreserveExisting"]
    E -->|non| G["(ignoré)"]
    F --> H{"servers vide ?"}
    C --> H
    D --> H
    G --> H
    H -->|oui| Z1["retourne Table vide"]
    H -->|non| I["Filtre par enabled_servers / disabled_servers"]
    I --> J["mcp_server_toml_table pour chaque serveur"]
    J --> K{"command présent\n(stdio) ?"}
    K -->|oui| L["Vérifie placeholders args/env\n→ append_env_config"]
    K -->|non| M{"url présente\n(http / streamable_http) ?"}
    M -->|oui| N["Vérifie placeholders headers\n→ append_header_config"]
    M -->|non| O["retourne None (ignoré)"]
    L --> P["Ajoute au tableau servers"]
    N --> P
    P --> Q{"servers final vide ?"}
    Q -->|oui| Z2["retourne Table vide"]
    Q -->|non| Z3["retourne Table { mcp_servers: … }"]
```

---

## 7. Diagramme de séquence (migration de hooks avec réécriture de chemins)

```mermaid
sequenceDiagram
    participant App as "coder-app-server"
    participant Lib as "coder_external_agent_migration"
    participant FS as "std::fs"
    participant Hooks as "coder-hooks"

    App->>Lib: import_hooks(source_dir, target_hooks)
    Lib->>FS: read settings.json + settings.local.json
    FS-->>Lib: JSON (disableAllHooks, hooks)
    Lib->>Hooks: HOOK_EVENT_NAMES (itération)
    Hooks-->>Lib: ["PreToolUse", "PostToolUse", ...]
    loop pour chaque événement
        Lib->>Lib: append_convertible_hook_groups(settings, payload, target_dir)
        Note over Lib: filtre groupes sans "if", hooks type=command synchrones
        Lib->>Lib: rewrite_hook_command(command, target_config_dir)
        Note over Lib: replace_quoted + replace_unquoted hook paths
        Note over Lib: single-quote les chemins cibles
    end
    Lib->>Lib: is_missing_or_empty_text_file(target_hooks)
    alt target absent ou vide
        Lib->>FS: copy_hook_scripts(source_dir, target_config_dir)
        Lib->>FS: write hooks.json (payload sérialisé)
        Lib-->>App: Ok(true)
    else target existant
        Lib-->>App: Ok(false)
    end
```

---

## 8. Points d'attention

- **Agent source hardcodé** : `SOURCE_EXTERNAL_AGENT_NAME = "claude"` est une
  constante non configurable. Toute migration depuis un autre agent externe
  nécessite de modifier la crate — ou de la généraliser.

- **Idempotence partielle** : `import_hooks` ne s'exécute que si `target_hooks`
  est absent ou vide. `import_subagents` et `import_commands` skippent les
  fichiers cibles existants. Cette idempotence est côté cible uniquement :
  toute modification de la source après migration n'est pas resynchronisée.

- **Élimination silencieuse** : de nombreuses configurations sources sont
  ignorées sans erreur (transports SSE, hooks avec `if`, commandes avec
  `$ARGUMENTS`, etc.). L'appelant doit comparer `count_missing_*` avant et
  après migration pour détecter les pertes.

- **Collisions de slug** : `unique_supported_command_sources` exclut **toutes**
  les commandes dont le slug est partagé par plusieurs fichiers sources (ex.
  `foo-bar.md` et `foo_bar.md`). Le nombre importé peut donc être inférieur au
  nombre de commandes sources.

- **Réécriture de chemins non exhaustive** : les chemins Windows
  (backslash, `%VAR%`, `$env:VAR`) sont détectés mais non réécrits — la commande
  est laissée telle quelle. Les chemins dans des constructions complexes (variable
  assignment `VAR=./hooks/…`, brace expansion `{a,b}.sh`) sont également
  préservés sans réécriture.

- **Préservation des scripts existants** : `copy_dir_recursive_skip_existing`
  ne surécrit jamais un fichier cible existant. Si un script a été modifié
  côté Coder, sa version locale est conservée.

- **`disableAllHooks` : dernière valeur gagne** : les deux fichiers
  `settings.json` et `settings.local.json` sont lus dans l'ordre. La valeur
  `disableAllHooks` de `settings.local.json` surécrit celle de `settings.json`,
  mais les hooks des deux fichiers sont accumulés dès que `disableAllHooks`
  résout à `false` (comportement testé).

- **Panic impossible à l'exécution** : la crate n'utilise ni `unwrap` ni
  `expect` dans le code de production (uniquement dans les tests via
  `pretty_assertions` et les constructeurs de test). Toutes les erreurs sont
  propagées via `io::Result`.
