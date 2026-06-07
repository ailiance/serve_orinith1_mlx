# coder-utils-plugins

> Utilitaires partagés pour les plugins Coder : résolution du namespace d'un
> plugin à partir d'un chemin de skill, sigils de mention en texte brut, et
> filtrage des connecteurs MCP par liste de blocage.

| | |
|---|---|
| **Couche** | 19 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-plugins` regroupe trois responsabilités distinctes partagées
entre les crates de haut niveau :

1. **Résolution de namespace de plugin** (`plugin_namespace`) : à partir d'un
   chemin de skill (`SKILL.md`), remonte l'arborescence pour trouver le
   fichier `plugin.json` le plus proche et en extraire le champ `name`.
2. **Sigils de mention** (`mention_syntax`) : constantes définissant les
   caractères sigils utilisés pour mentionner des outils (`$`) et des plugins
   (`@`) en texte brut hors TUI.
3. **Filtrage des connecteurs MCP** (`mcp_connector`) : liste de blocage
   de connecteurs désactivés et sanitisation de noms en slugs compatibles
   avec les identifiants MCP.

Ce que la crate ne fait **pas** : elle ne charge pas les plugins, ne gère pas
leur cycle de vie, ne manipule pas d'état de session, et n'expose aucune
interface utilisateur.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-exec-server` — trait `ExecutorFileSystem` (accès FS async abstrait
    pour lire les manifestes de plugins).
  - `coder-login` — `default_client::originator()` et
    `is_first_party_chat_originator()` (détermine quelle liste de blocage MCP
    appliquer).
  - `coder-utils-absolute-path` — `AbsolutePathBuf` (chemins absolus sûrs).
- **Dépendances externes notables** :
  - `serde` + `serde_json` — désérialisation de `plugin.json`.
  - `tempfile` (dev) — création de répertoires temporaires dans les tests.
  - `tokio` (dev, `macros` + `rt`) — runtime async dans les tests.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-core`, `coder-core-plugins`, `coder-core-skills`, `coder-mcp`,
  `coder-plugin`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les modules publics, réexporte `find_plugin_manifest_path` et `plugin_namespace_for_skill_path`, définit `PluginSkillRoot`. |
| `plugin_namespace` | **pub** (`pub mod`) | Résolution async du namespace via parcours d'ancêtres et lecture de `plugin.json`. |
| `mention_syntax` | **pub** (`pub mod`) | Deux constantes de sigils (`TOOL_MENTION_SIGIL`, `PLUGIN_TEXT_MENTION_SIGIL`). |
| `mcp_connector` | **pub** (`pub mod`) | Liste de blocage de connecteurs et sanitisation de noms MCP. |
| `plugin_namespace::tests` | privé (`cfg(test)`) | Tests d'intégration sur FS réel avec `tempfile`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct PluginSkillRoot` | **pub** | `lib.rs` | Triplet décrivant une racine de skill : `path: AbsolutePathBuf`, `plugin_id: String`, `plugin_root: AbsolutePathBuf`. Derive `Debug, Clone, PartialEq, Eq, Hash`. |
| `struct RawPluginManifestName` | privé | `plugin_namespace` | DTO de désérialisation partielle de `plugin.json` : champ `name` (camelCase, default = `""`). |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `find_plugin_manifest_path(plugin_root: &Path) -> Option<PathBuf>` | **pub** | `plugin_namespace` | Cherche le premier fichier `plugin.json` parmi les chemins relatifs connus (`.ailiance_coder-plugin/plugin.json` puis `.claude-plugin/plugin.json`) dans `plugin_root`. Retourne `None` si aucun n'existe. |
| `plugin_namespace_for_skill_path(fs: &dyn ExecutorFileSystem, path: &AbsolutePathBuf) -> Option<String>` | **pub** `async` | `plugin_namespace` | Remonte les ancêtres de `path` et retourne le `name` du premier `plugin.json` trouvé. |
| `plugin_manifest_name(fs: &dyn ExecutorFileSystem, plugin_root: &AbsolutePathBuf) -> Option<String>` | privé `async` | `plugin_namespace` | Lit et désérialise `plugin.json` dans `plugin_root` ; si `name` est vide, utilise le basename du répertoire. |
| `is_connector_id_allowed(connector_id: &str) -> bool` | **pub** | `mcp_connector` | Retourne `false` si `connector_id` figure dans la liste de blocage appropriée à l'originator courant. |
| `is_connector_id_allowed_for_originator(connector_id: &str, originator_value: &str) -> bool` | privé | `mcp_connector` | Sélectionne `FIRST_PARTY_CHAT_DISALLOWED_CONNECTOR_IDS` ou `DISALLOWED_CONNECTOR_IDS` selon l'originator, puis vérifie l'absence. |
| `sanitize_name(name: &str) -> String` | **pub** | `mcp_connector` | Normalise un nom de connecteur en identifiant MCP : slug alphanumérique minuscule, tirets remplacés par `_`. |
| `sanitize_slug(name: &str) -> String` | privé | `mcp_connector` | Conserve `[A-Za-z0-9]` en minuscules, remplace le reste par `-`, trim les `-` en bords. Retourne `"app"` si vide. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `TOOL_MENTION_SIGIL` | **pub** `const char` | `mention_syntax` | `'$'` — sigil de mention d'outil en texte brut. |
| `PLUGIN_TEXT_MENTION_SIGIL` | **pub** `const char` | `mention_syntax` | `'@'` — sigil de mention de plugin en texte brut hors TUI. |
| `DISCOVERABLE_PLUGIN_MANIFEST_PATHS` | privé `const &[&str]` | `plugin_namespace` | `[".ailiance_coder-plugin/plugin.json", ".claude-plugin/plugin.json"]` — chemins relatifs cherchés pour le manifeste. |
| `DISALLOWED_CONNECTOR_IDS` | privé `const &[&str]` | `mcp_connector` | 6 identifiants de connecteurs bloqués pour les originators non first-party. |
| `FIRST_PARTY_CHAT_DISALLOWED_CONNECTOR_IDS` | privé `const &[&str]` | `mcp_connector` | 1 identifiant de connecteur bloqué uniquement pour les originators first-party chat. |
| `ALTERNATE_PLUGIN_MANIFEST_RELATIVE_PATH` | privé `const &str` (test) | `plugin_namespace::tests` | `".claude-plugin/plugin.json"` — chemin alternatif testé. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `find_plugin_manifest_path` | `plugin_namespace::find_plugin_manifest_path` |
| `plugin_namespace_for_skill_path` | `plugin_namespace::plugin_namespace_for_skill_path` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_plugins"]
        LIB["lib.rs\nPluginSkillRoot\npub use facade"]

        subgraph modpn["pub mod plugin_namespace"]
            FPM["find_plugin_manifest_path()"]
            PNSP["plugin_namespace_for_skill_path() async"]
            PMN["plugin_manifest_name() async (privé)"]
            RAW["RawPluginManifestName (privé)"]
            PNSP --> PMN
            PMN --> RAW
            FPM
        end

        subgraph modms["pub mod mention_syntax"]
            TOOL["TOOL_MENTION_SIGIL = '$'"]
            PLUG["PLUGIN_TEXT_MENTION_SIGIL = '@'"]
        end

        subgraph modmc["pub mod mcp_connector"]
            ALLOWED["is_connector_id_allowed()"]
            ALLO_INT["is_connector_id_allowed_for_originator() (privé)"]
            SANIT["sanitize_name()"]
            SANIT_INT["sanitize_slug() (privé)"]
            ALLOWED --> ALLO_INT
            SANIT --> SANIT_INT
        end

        LIB --> FPM
        LIB --> PNSP
    end

    PMN -->|"ExecutorFileSystem (async)"| EXECFS["coder_exec_server::ExecutorFileSystem"]
    PNSP -->|"AbsolutePathBuf"| ABSP["coder_utils_absolute_path"]
    ALLOWED -->|"originator()"| LOGIN["coder_login::default_client"]
```

## 6. Diagramme de flux (`plugin_namespace_for_skill_path`)

```mermaid
flowchart TD
    A["plugin_namespace_for_skill_path(fs, path)"] --> B["itère path.ancestors()"]
    B --> C["plugin_manifest_name(fs, ancestor)"]
    C --> D{"cherche plugin.json\ndans DISCOVERABLE_PLUGIN_MANIFEST_PATHS"}
    D -->|"aucun"| E["None"]
    D -->|"trouvé"| F["fs.read_file_text(manifest_path)"]
    F --> G{"parse JSON\nRawPluginManifestName"}
    G -->|"Err"| E
    G -->|"Ok { name }"| H{"name.trim().is_empty() ?"}
    H -->|"oui"| I["utilise basename du répertoire"]
    H -->|"non"| J["utilise name du JSON"]
    I --> K["Some(String)"]
    J --> K
    K -->|"retourné"| L["plugin_namespace_for_skill_path retourne Some"]
    E -->|"aucun ancêtre ne contient plugin.json"| M["retourne None"]
```

## 7. Diagramme de séquence (résolution namespace depuis un skill)

```mermaid
sequenceDiagram
    participant Caller as "Appelant (ex. coder-core-skills)"
    participant PNSP as "plugin_namespace_for_skill_path"
    participant PMN as "plugin_manifest_name (privé)"
    participant FS as "ExecutorFileSystem (LOCAL_FS)"
    participant JSON as "serde_json"

    Caller->>PNSP: plugin_namespace_for_skill_path(fs, "/plugins/sample/skills/search/SKILL.md")
    loop pour chaque ancêtre
        PNSP->>PMN: plugin_manifest_name(fs, ancestor)
        PMN->>FS: get_metadata(".ailiance_coder-plugin/plugin.json")
        alt fichier trouvé
            FS-->>PMN: Ok(metadata is_file=true)
            PMN->>FS: read_file_text(manifest_path)
            FS-->>PMN: Ok(contenu JSON)
            PMN->>JSON: from_str:RawPluginManifestName
            JSON-->>PMN: Ok { name: "sample" }
            PMN-->>PNSP: Some("sample")
            PNSP-->>Caller: Some("sample")
        else fichier absent ou erreur
            FS-->>PMN: Err / is_file=false
            PMN-->>PNSP: None
        end
    end
```

## 8. Points d'attention

- **Double liste de chemins de manifeste** : `DISCOVERABLE_PLUGIN_MANIFEST_PATHS`
  contient à la fois `.ailiance_coder-plugin/plugin.json` et
  `.claude-plugin/plugin.json`. L'ordre est significatif — le premier chemin
  trouvé est utilisé. Les deux doivent rester synchronisés avec la logique de
  chargement dans `coder-core`.
- **Fallback basename** : si `name` dans `plugin.json` est vide ou blanc,
  `plugin_manifest_name` utilise le `file_name()` du répertoire racine du
  plugin. Ce comportement est partagé avec la logique full de `coder-core`
  (mentionné dans le doc comment).
- **`is_connector_id_allowed` dépend d'un originator global** : l'appel à
  `originator()` lit un état global (probablement initialisé au démarrage).
  Cela rend la fonction non-pure et difficile à tester de façon isolée sans
  patcher l'originator — seule `is_connector_id_allowed_for_originator` est
  testable unitairement.
- **`sanitize_name` vs `sanitize_slug`** : `sanitize_slug` produit un slug
  avec tirets ; `sanitize_name` le retransformes ensuite en remplaçant `-`
  par `_`. Les noms MCP utilisent `_` comme séparateur.
- **Pas de tests pour `mcp_connector`** : les listes de blocage et la
  sanitisation ne sont pas couvertes par des tests dans ce crate.
- **`PluginSkillRoot`** est défini dans `lib.rs` mais ne semble pas utilisé
  en interne — c'est un type de données partagé exposé pour les crates
  dépendantes (ex. `coder-core-plugins`).
