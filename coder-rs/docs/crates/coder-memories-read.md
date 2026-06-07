# coder-memories-read

> Lecture, injection et classification télémétriques des mémoires Coder :
> parsing des citations de mémoire issues des réponses du modèle, déduction
> du chemin racine des mémoires, et classification des accès par type de
> fichier mémoire.

| | |
|---|---|
| **Couche** | 5 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-memories-read` regroupe les helpers nécessaires à la **lecture** des
mémoires Coder, sans dépendre du pipeline d'écriture. Elle est intentionnellement
asymétrique par rapport à `coder-memories-write`.

Responsabilités :

- **Chemin racine** : `memory_root(coder_home)` calcule le répertoire
  `<coder_home>/memories`.
- **Parsing de citations** : `parse_memory_citation` extrait les entrées de
  citation et les identifiants de rollout depuis les balises XML
  `<citation_entries>` / `<rollout_ids>` / `<thread_ids>` produites par le
  modèle.
- **Conversion de citations** : `thread_ids_from_memory_citation` filtre les
  `rollout_ids` valides vers des `ThreadId`.
- **Télémétrie d'usage** : `MemoriesUsageKind` classifie les accès mémoire
  par sous-type (`MemoryMd`, `MemorySummary`, `RawMemories`,
  `RolloutSummaries`, `Skills`) ; `memories_usage_kinds_from_command` déduit
  la classification depuis une commande shell parsée.
- **Constante de métrique** : `MEMORIES_USAGE_METRIC` est la clé de la
  métrique OpenTelemetry pour l'usage des mémoires.

**Frontières** : la crate ne lit pas de fichiers depuis le disque, ne gère
pas l'écriture de mémoires, et ne maintient aucun état mutable global.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-protocol` — `ThreadId`, `MemoryCitation`, `MemoryCitationEntry`,
    `ParsedCommand`
  - `coder-shell-command` — `is_known_safe_command`, `parse_command`
  - `coder-utils-absolute-path` — `AbsolutePathBuf` (chemin racine mémoire)
- **Dépendances externes notables** :
  - `pretty_assertions` (dev) — tests lisibles
- **Crates dépendantes** : `coder-core`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les modules, définit `memory_root`. |
| `citations` | **pub** | Parsing des citations XML produites par le modèle. |
| `citations_tests` | privé (`#[path = ...]`) | Tests unitaires du parsing de citations. |
| `metrics` | privé | Constante `MEMORIES_USAGE_METRIC`. |
| `usage` | **pub** | `MemoriesUsageKind` et `memories_usage_kinds_from_command`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum MemoriesUsageKind` | **pub** | `usage` | `MemoryMd`, `MemorySummary`, `RawMemories`, `RolloutSummaries`, `Skills`. Dérive `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`. |
| `impl MemoriesUsageKind` | pub | `usage` | `as_tag(self) -> &'static str` — retourne la valeur de tag télémétrique. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `memory_root(coder_home: &AbsolutePathBuf) -> AbsolutePathBuf` | **pub** | racine | Retourne `<coder_home>/memories`. |
| `parse_memory_citation(citations: Vec<String>) -> Option<MemoryCitation>` | **pub** | `citations` | Parse plusieurs chaînes de réponse modèle : extrait les `MemoryCitationEntry` depuis `<citation_entries>` et les rollout IDs depuis `<rollout_ids>` ou `<thread_ids>` (héritage). Déduplique les rollout IDs. Retourne `None` si les deux listes sont vides. |
| `thread_ids_from_memory_citation(memory_citation: &MemoryCitation) -> Vec<ThreadId>` | **pub** | `citations` | Filtre `rollout_ids` vers des `ThreadId` valides (ignore les entrées non-UUID). |
| `parse_memory_citation_entry(line: &str) -> Option<MemoryCitationEntry>` | privé | `citations` | Analyse une ligne `"path:start-end|note=[...]"`. Retourne `None` si le format est invalide. |
| `extract_block<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str>` | privé | `citations` | Extrait le contenu entre deux balises string. |
| `extract_ids_block(text: &str) -> Option<&str>` | privé | `citations` | Essaie `<rollout_ids>` puis `<thread_ids>` (rétrocompatibilité). |
| `MemoriesUsageKind::as_tag(self) -> &'static str` | **pub** | `usage` | `MemoryMd` → `"memory_md"`, `MemorySummary` → `"memory_summary"`, etc. |
| `memories_usage_kinds_from_command(command: &[String]) -> Vec<MemoriesUsageKind>` | **pub** | `usage` | Retourne `vec![]` si la commande n'est pas une commande sûre connue. Sinon, parse et classifie chaque chemin lu ou recherché selon son appartenance au sous-dossier mémoire correspondant. |
| `get_memory_kind(path: String) -> Option<MemoriesUsageKind>` | privé | `usage` | Mappe un chemin contenant `memories/MEMORY.md`, `memories/memory_summary.md`, `memories/raw_memories.md`, `memories/rollout_summaries/`, ou `memories/skills/` vers l'enum correspondant. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `MEMORIES_USAGE_METRIC` | **pub** `const &str` | `metrics` | `"coder.memories.usage"` — clé de la métrique OTel d'usage des mémoires. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `MEMORIES_USAGE_METRIC` | `crate::metrics::MEMORIES_USAGE_METRIC` (via `pub use` dans `usage`) |

> Les modules `citations` et `usage` sont directement `pub` : leurs types et
> fonctions sont accessibles via `coder_memories_read::citations::*` et
> `coder_memories_read::usage::*`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_memories_read"]
        ROOT["lib.rs\nmemory_root()"]
        CIT["mod citations (pub)\nparse_memory_citation\nthread_ids_from_memory_citation"]
        TESTS["mod citations_tests (prive)"]
        MET["mod metrics (prive)\nMEMORIES_USAGE_METRIC"]
        USG["mod usage (pub)\nMemoriesUsageKind\nmemories_usage_kinds_from_command"]
        ROOT --> CIT
        ROOT --> MET
        ROOT --> USG
        CIT -.-> TESTS
        USG -->|"pub use"| MET
    end

    CIT -->|"MemoryCitation, ThreadId"| PROT["coder-protocol"]
    USG -->|"ParsedCommand"| PROT
    USG -->|"is_known_safe_command\nparse_command"| SHELL["coder-shell-command"]
    ROOT -->|"AbsolutePathBuf"| ABS["coder-utils-absolute-path"]
```

## 6. Diagramme de flux (parsing d'une liste de citations)

```mermaid
flowchart TD
    A["parse_memory_citation(citations: Vec-String)"] --> B["Pour chaque citation"]
    B --> C["extract_block(citation_entries)"]
    C --> D{"bloc present ?"}
    D -->|oui| E["Pour chaque ligne: parse_memory_citation_entry"]
    E --> F{"format valide ?"}
    F -->|oui| G["Ajoute MemoryCitationEntry"]
    F -->|non| H["Ignore la ligne"]
    D -->|non| I["Passe"]
    B --> J["extract_ids_block (rollout_ids ou thread_ids)"]
    J --> K{"bloc present ?"}
    K -->|oui| L["Pour chaque ID: deduplique + push rollout_ids"]
    K -->|non| M["Passe"]
    G --> N{"Toutes citations traitees ?"}
    H --> N
    L --> N
    M --> N
    I --> N
    N -->|non| B
    N -->|oui| O{"entries vides ET\nrollout_ids vides ?"}
    O -->|oui| P["None"]
    O -->|non| Q["Some(MemoryCitation { entries, rollout_ids })"]
```

## 7. Diagramme de séquence (classification d'une commande de lecture mémoire)

```mermaid
sequenceDiagram
    participant Core as coder-core
    participant U as memories_usage_kinds_from_command
    participant Shell as coder-shell-command
    participant G as get_memory_kind

    Core->>U: memories_usage_kinds_from_command(["cat", "~/.coder/memories/MEMORY.md"])
    U->>Shell: is_known_safe_command(command)
    Shell-->>U: true
    U->>Shell: parse_command(command)
    Shell-->>U: vec[ParsedCommand::Read { path: "...MEMORY.md", .. }]
    U->>G: get_memory_kind("...memories/MEMORY.md")
    G-->>U: Some(MemoryMd)
    U-->>Core: vec[MemoriesUsageKind::MemoryMd]
```

## 8. Points d'attention

- **Rétrocompatibilité `<thread_ids>`** : `extract_ids_block` accepte à la
  fois `<rollout_ids>` (format courant) et `<thread_ids>` (format hérité).
  Les deux sont traités identiquement. La logique de priorité est
  `<rollout_ids>` en premier.
- **Déduplication des rollout IDs** : le `HashSet<String>` dans
  `parse_memory_citation` garantit l'unicité des IDs, même si le modèle
  répète le même ID dans plusieurs citations.
- **`memories_usage_kinds_from_command` retourne `vec![]` pour les commandes
  inconnues** : ce comportement silencieux est intentionnel — les commandes
  non-sûres ne devraient pas lire les mémoires.
- **`get_memory_kind` utilise `path.contains`** : la correspondance est
  insensible à la position du sous-chemin dans le path complet. Cela peut
  produire des faux positifs si un chemin non-mémoire contient
  `"memories/MEMORY.md"` comme sous-chaîne, mais c'est peu probable en pratique.
- **Pas d'`unsafe`**, pas de `unwrap` dans le code de production.
- **`MEMORIES_USAGE_METRIC` est la seule constante** : elle est définie dans
  `metrics.rs` (1 ligne) et réexportée via `usage.rs`. Cette séparation est
  probablement prévue pour faciliter l'ajout de futures constantes de métriques.
