# coder-skills-extension

> Extension qui intègre le système de skills dans le cycle de vie des threads et
> des turns : découverte du catalogue, sélection des skills mentionnés par
> l'utilisateur, injection du prompt principal et émission du fragment de
> catalogue disponible.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-skills-extension` est le point de montage de la fonctionnalité « skills »
dans le framework d'extension. Elle :

- Expose une **API de provider** (`SkillProvider` + `SkillProviders`) permettant
  de brancher des sources hétérogènes de skills (host, executor, remote, custom).
- Expose un **catalogue de métadonnées** (`SkillCatalog`, `SkillCatalogEntry`)
  décrivant les skills disponibles pour un tour donné.
- Implémente les trois points d'extension du framework
  (`ThreadLifecycleContributor`, `ConfigContributor`, `TurnInputContributor`)
  pour injecter automatiquement :
  - un fragment XML listant les skills disponibles dans l'invite système, et
  - le contenu du prompt principal du skill explicitement invoqué par l'utilisateur.
- Émet des `WarningEvent` via le sink d'événements si un skill est inaccessible
  ou trop long.

**Ce que la crate ne fait pas** : elle n'implémente pas de provider concret (les
implémentations de `SkillProvider` vivent dans d'autres crates). Elle ne gère
pas la persistance, le versionning ou la résolution des dépendances de skills
(ces aspects relèvent de `coder-core-skills`).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-core` — configuration (`Config`)
  - `coder-core-skills` — modèles (`SkillDependencies`, `SkillInjection`,
    `SkillInstructions`, `render_available_skills_body`, `extract_tool_mentions`)
  - `coder-extension-api` — traits et types du framework d'extension
    (`ExtensionRegistryBuilder`, `TurnInputContributor`, `ThreadLifecycleContributor`,
    `ConfigContributor`, `ExtensionData`, `ContextualUserFragment`, etc.)
  - `coder-protocol` — protocole filaire (`Event`, `WarningEvent`,
    `SKILLS_INSTRUCTIONS_OPEN_TAG`, `SKILLS_INSTRUCTIONS_CLOSE_TAG`, `UserInput`,
    `SessionSource`)
- **Dépendances externes notables** :
  - `async-trait` — macros pour les traits async
  - `pretty_assertions` (dev) — assertions de test lisibles
  - `tokio` (dev) — runtime async pour les tests d'intégration
- **Crates dépendantes** (signalées par les instructions) : `coder-app-server`
  (et tout binaire ou test d'intégration montant l'extension via `install` /
  `install_with_providers`)

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade : déclare les modules, réexporte `install`, `install_with_providers`, `SkillProviderSource`, `SkillProviders`. |
| `catalog` | **pub** | Types du catalogue : `SkillSourceKind`, `SkillAuthority`, `SkillPackageId`, `SkillResourceId`, `SkillCatalogEntry`, `SkillCatalog`, `SkillReadResult`, `SkillSearchResult`, `SkillSearchMatch`, `SkillProviderError`, `SkillProviderResult`. |
| `provider` | **pub** | Trait `SkillProvider` et types de requête/réponse associés. |
| `extension` | privé | Glue framework : struct `SkillsExtension`, implémentations des traits, fonctions `install` / `install_with_providers`. |
| `render` | privé | Rendu du fragment de catalogue (`AvailableSkillsFragment`, `available_skills_fragment`, `truncate_main_prompt_contents`). |
| `selection` | privé | Résolution des mentions explicites de skills dans l'entrée utilisateur (`collect_explicit_skill_mentions`). |
| `sources` | **pub** (réexport) | Agrégateur de providers (`SkillProviderSource`, `SkillProviders`). |
| `state` | privé | État thread/turn : `SkillsExtensionConfig`, `SkillsThreadState`, `SkillsTurnState`. |
| `tests/skills_extension.rs` | privé (test binaire) | Tests d'intégration end-to-end via un `StaticSkillProvider`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum SkillSourceKind` | **pub** | `catalog` | Autorité source : `Host`, `Executor`, `Remote`, `Custom(String)`. |
| `impl Display for SkillSourceKind` | **pub** | `catalog` | Affiche le nom de l'autorité. |
| `struct SkillAuthority` | **pub** | `catalog` | Identité opaque d'une autorité : `kind: SkillSourceKind` + `id: String`. |
| `struct SkillPackageId(pub String)` | **pub** | `catalog` | ID opaque de paquet. |
| `struct SkillResourceId(pub String)` | **pub** | `catalog` | ID opaque de ressource dans un paquet. |
| `struct SkillCatalogEntry` | **pub** | `catalog` | Métadonnées d'un skill : `id`, `authority`, `name`, `description`, `short_description`, `main_prompt`, `display_path`, `dependencies`, `enabled`, `prompt_visible`. |
| `struct SkillCatalog` | **pub** | `catalog` | Catalogue d'un tour : `entries: Vec<SkillCatalogEntry>` + `warnings: Vec<String>`. |
| `struct SkillReadResult` | **pub** | `catalog` | Résultat de lecture d'une ressource : `resource` + `contents`. |
| `struct SkillSearchResult` | **pub** | `catalog` | Résultat de recherche : `matches: Vec<SkillSearchMatch>`. |
| `struct SkillSearchMatch` | **pub** | `catalog` | Correspondance de recherche : `resource`, `title`, `snippet`. |
| `struct SkillProviderError` | **pub** | `catalog` | Erreur d'un provider : `message: String`. Implémente `std::error::Error`. |
| `type SkillProviderResult<T>` | **pub** | `catalog` | Alias `Result<T, SkillProviderError>`. |
| `struct SkillListQuery` | **pub** | `provider` | Paramètres de listage : `turn_id`, `executor_authorities`, `include_host_skills`, `include_bundled_skills`, `include_remote_skills`. |
| `struct SkillReadRequest` | **pub** | `provider` | Paramètres de lecture : `authority`, `package`, `resource`. |
| `struct SkillSearchRequest` | **pub** | `provider` | Paramètres de recherche : `authority`, `package`, `query`. |
| `type SkillProviderFuture<'a, T>` | **pub** | `provider` | `Pin<Box<dyn Future<Output = SkillProviderResult<T>> + Send + 'a>>`. |
| `trait SkillProvider` | **pub** | `provider` | Interface source : `list`, `read`, `search`. Implémentations : Send + Sync requis. |
| `struct SkillProviderSource` | **pub** | `sources` | Source concrète : `kind`, `label`, `provider: Arc<dyn SkillProvider>`. |
| `struct SkillProviders` | **pub** | `sources` | Agrégateur : `sources: Vec<SkillProviderSource>`. Builder pattern. |
| `struct SkillsExtension` | privé | `extension` | Implémente les trois traits d'extension ; tient `providers` + `event_sink`. |
| `struct ImageGenerationExtensionConfig` | — | *(n/a — voir image-generation)* | — |
| `struct SkillsExtensionConfig` | `pub(crate)` | `state` | Config dérivée de `Config` : `include_instructions`, `bundled_skills_enabled`. |
| `struct SkillsThreadState` | `pub(crate)` | `state` | État thread : `config: Mutex<SkillsExtensionConfig>`. |
| `struct SkillsTurnState` | `pub(crate)` | `state` | État turn : `catalog`, `selected_entries`, `warnings`, `main_prompts_injected`. |
| `struct AvailableSkillsFragment` | `pub(crate)` | `render` | Fragment XML du catalogue injecté dans le rôle `"developer"`. Implémente `ContextualUserFragment`. |
| `struct SkillCatalogEntryKey` | privé | `selection` | Clé de déduplication : `authority` + `package`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `install(registry: &mut ExtensionRegistryBuilder<Config>)` | **pub** | `extension` | Installe l'extension avec des providers vides (`SkillProviders::default()`). |
| `install_with_providers(registry: &mut ExtensionRegistryBuilder<Config>, providers: SkillProviders)` | **pub** | `extension` | Installe l'extension avec des providers fournis. |
| `SkillsExtension::read_main_prompt(&self, entry: &SkillCatalogEntry) -> Result<SkillReadResult, String>` | privé | `extension` | Délègue la lecture du prompt principal au provider compétent. |
| `SkillsExtension::emit_warning(&self, turn_id: &str, message: String)` | privé | `extension` | Émet un `WarningEvent` via le sink. |
| `available_skills_fragment(catalog: &SkillCatalog) -> Option<AvailableSkillsFragment>` | `pub(crate)` | `render` | Construit le fragment XML des skills activés et visibles (limité à 8 000 chars). |
| `render_skill_line(name: &str, description: &str, path: &str) -> String` | privé | `render` | Formate une ligne `- name: description (file: path)`. |
| `truncate_main_prompt_contents(contents: &str) -> (String, bool)` | `pub(crate)` | `render` | Tronque le contenu d'un prompt principal à 40 000 chars. |
| `collect_explicit_skill_mentions(inputs: &[UserInput], catalog: &SkillCatalog) -> Vec<SkillCatalogEntry>` | `pub(crate)` | `selection` | Résout les mentions de skills (par chemin ou par nom) dans l'entrée utilisateur. |
| `select_by_path(catalog, path, seen, selected)` | privé | `selection` | Sélectionne les entrées du catalogue dont le chemin correspond. |
| `push_selected(entry, seen, selected)` | privé | `selection` | Insère une entrée dans `selected` si absente de `seen`. |
| `entry_matches_path(entry: &SkillCatalogEntry, path: &str) -> bool` | privé | `selection` | Vérifie si `main_prompt`, `id` ou `display_path` correspond au chemin normalisé. |
| `path_is_skill(path: &str) -> bool` | privé | `selection` | Détecte `skill://` ou nom de fichier `SKILL.md` (insensible à la casse). |
| `normalize_skill_path(path: &str) -> &str` | privé | `selection` | Retire le préfixe `skill://`. |
| `SkillSourceKind::custom(kind: impl Into<String>) -> Self` | **pub** | `catalog` | Construit `Custom(kind)`. |
| `SkillSourceKind::as_str(&self) -> &str` | privé | `catalog` | Représentation textuelle pour `Display`. |
| `SkillAuthority::new(kind, id) -> Self` | **pub** | `catalog` | Constructeur. |
| `SkillCatalogEntry::new(id, authority, name, description, main_prompt) -> Self` | **pub** | `catalog` | Constructeur avec valeurs par défaut (`enabled=true`, `prompt_visible=true`). |
| `SkillCatalogEntry::with_short_description`, `with_display_path`, `with_dependencies`, `disabled`, `hidden_from_prompt` | **pub** | `catalog` | Builder methods. |
| `SkillCatalogEntry::rendered_path(&self) -> &str` | `pub(crate)` | `catalog` | Renvoie `display_path` ou `main_prompt.0`. |
| `SkillCatalog::extend(&mut self, other: SkillCatalog)` | **pub** | `catalog` | Fusionne deux catalogues (déduplication par `authority` + `id`). |
| `SkillCatalog::push_entry(&mut self, entry: SkillCatalogEntry)` | **pub** | `catalog` | Insère une entrée si non-dupliquée. |
| `SkillProviderError::new(message) -> Self` | **pub** | `catalog` | Constructeur. |
| `SkillProviderSource::new`, `host`, `executor`, `remote` | **pub** | `sources` | Constructeurs nommés. |
| `SkillProviderSource::should_list(&self, query: &SkillListQuery) -> bool` | privé | `sources` | Décide si cette source doit être interrogée pour le query donné. |
| `SkillProviderSource::owns_kind(&self, kind: &SkillSourceKind) -> bool` | privé | `sources` | Vérifie si la source sert ce type d'autorité. |
| `SkillProviders::new() -> Self` | **pub** | `sources` | Constructeur. |
| `SkillProviders::with_provider`, `with_host_provider`, `with_executor_provider`, `with_remote_provider` | **pub** | `sources` | Builder methods. |
| `SkillProviders::list_for_turn(&self, query: SkillListQuery) -> SkillCatalog` | `pub(crate)` | `sources` | Interroge toutes les sources eligibles et fusionne les catalogues. |
| `SkillProviders::read(&self, request: SkillReadRequest) -> Result<SkillReadResult, SkillProviderError>` | `pub(crate)` | `sources` | Lit une ressource via le provider de l'autorité compétente (premier succès). |
| `SkillProviders::search(&self, request: SkillSearchRequest) -> Result<SkillSearchResult, SkillProviderError>` | **pub** | `sources` | Recherche dans le provider compétent. |
| `extend_catalog(catalog: &mut SkillCatalog, result: Result<SkillCatalog, SkillProviderError>, label: &str)` | privé | `sources` | Fusionne ou ajoute un avertissement selon le résultat. |
| `SkillsExtensionConfig::from_config(config: &Config) -> Self` | `pub(crate)` | `state` | Projette la `Config` en config d'extension. |
| `SkillsThreadState::new`, `config`, `set_config` | `pub(crate)` | `state` | Accesseurs thread-safe via `Mutex`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `MAX_AVAILABLE_SKILLS_CHARS` | privé `const usize` | `render` | `8_000` — budget chars pour le fragment de catalogue. |
| `MAX_MAIN_PROMPT_CHARS` | privé `const usize` | `render` | `40_000` — limite chars du prompt principal d'un skill. |
| `SKILL_PATH_PREFIX` | privé `const &str` | `selection` | `"skill://"` — préfixe des chemins de skills. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `install` | `extension::install` |
| `install_with_providers` | `extension::install_with_providers` |
| `SkillProviderSource` | `sources::SkillProviderSource` |
| `SkillProviders` | `sources::SkillProviders` |

> Les modules `catalog` et `provider` sont eux-mêmes `pub` ; leurs types sont
> accessibles via `coder_skills_extension::catalog::*` et
> `coder_skills_extension::provider::*`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_skills_extension"]
        LIB["lib.rs\n(façade pub use)"]
        CAT["mod catalog (pub)\nSkillSourceKind · SkillAuthority\nSkillPackageId · SkillResourceId\nSkillCatalogEntry · SkillCatalog\nSkillReadResult · SkillSearchResult\nSkillProviderError"]
        PROV["mod provider (pub)\ntrait SkillProvider\nSkillListQuery · SkillReadRequest\nSkillSearchRequest · SkillProviderFuture"]
        SRC["mod sources (pub)\nSkillProviderSource\nSkillProviders"]
        EXT["mod extension (privé)\nSkillsExtension\ninstall / install_with_providers"]
        REN["mod render (privé)\nAvailableSkillsFragment\navailable_skills_fragment\ntruncate_main_prompt_contents"]
        SEL["mod selection (privé)\ncollect_explicit_skill_mentions"]
        STA["mod state (privé)\nSkillsExtensionConfig\nSkillsThreadState\nSkillsTurnState"]
    end

    LIB --> CAT
    LIB --> PROV
    LIB --> SRC
    LIB --> EXT
    EXT --> SRC
    EXT --> REN
    EXT --> SEL
    EXT --> STA
    SRC --> PROV
    SRC --> CAT
    REN --> CAT
    SEL --> CAT

    EXT -.->|"ThreadLifecycle\nConfigContributor\nTurnInput"| EXTAPI["coder-extension-api"]
    EXT -.->|"Config"| CCORE["coder-core"]
    REN -.->|"render_available_skills_body"| CSKILLS["coder-core-skills"]
    SEL -.->|"extract_tool_mentions"| CSKILLS
    EXT -.->|"Event / WarningEvent"| CPROT["coder-protocol"]
```

## 6. Diagramme de flux (traitement d'un tour)

```mermaid
flowchart TD
    A["TurnInputContributor::contribute(input)"] --> B["Lire SkillsThreadState\n→ config"]
    B --> C["SkillProviders::list_for_turn(query)\n→ SkillCatalog"]
    C --> D{"catalog.warnings\nnon vides ?"}
    D -->|oui| E["emit_warning pour chaque avertissement"]
    D -->|non| F
    E --> F["collect_explicit_skill_mentions\n(user_input, catalog)\n→ selected_entries"]
    F --> G{"config.include_instructions\net catalog non vide ?"}
    G -->|oui| H["available_skills_fragment(catalog)\n→ AvailableSkillsFragment"]
    G -->|non| I
    H --> I["Pour chaque selected_entry"]
    I --> J["read_main_prompt(entry)\n→ SkillReadResult ou Err"]
    J --> K{"lecture OK ?"}
    K -->|non| L["emit_warning + ajouter à warnings"]
    K -->|oui| M["truncate_main_prompt_contents(contents)"]
    M --> N{"tronqué ?"}
    N -->|oui| O["emit_warning troncature"]
    N -->|non| P
    O --> P["Construire SkillInstructions\nfrom SkillInjection\n→ fragment user"]
    P --> Q["Stocker SkillsTurnState\n(catalog, selected, warnings, injected)"]
    L --> Q
    Q --> R["Retourner fragments"]
```

## 7. Diagramme de séquence (installation et premier tour)

```mermaid
sequenceDiagram
    participant App as "Application (main)"
    participant Reg as "ExtensionRegistryBuilder"
    participant Ext as "SkillsExtension"
    participant Prov as "SkillProviders"
    participant Src as "SkillProviderSource (host)"
    participant SP as "impl SkillProvider"

    App->>Reg: install_with_providers(registry, providers)
    Reg->>Ext: arc clone, register ThreadLifecycle + Config + TurnInput
    Note over App,SP: --- Démarrage du thread ---
    App->>Ext: on_thread_start(input)
    Ext->>Ext: SkillsExtensionConfig::from_config(input.config)
    Ext->>App: thread_store.insert(SkillsThreadState)
    Note over App,SP: --- Début du turn ---
    App->>Ext: contribute(turn_input, session, thread, turn)
    Ext->>Prov: list_for_turn(SkillListQuery)
    Prov->>Src: should_list? → oui
    Src->>SP: list(query)
    SP-->>Src: Ok(SkillCatalog)
    Src-->>Prov: catalog fusionné
    Prov-->>Ext: SkillCatalog
    Ext->>Ext: collect_explicit_skill_mentions
    Ext->>Ext: available_skills_fragment → fragment catalogue
    Ext->>Prov: read(SkillReadRequest)
    Prov->>Src: owns_kind? → oui
    Src->>SP: read(request)
    SP-->>Src: Ok(SkillReadResult)
    Src-->>Prov: résultat
    Prov-->>Ext: SkillReadResult
    Ext->>Ext: truncate_main_prompt_contents
    Ext->>Ext: SkillInstructions::from(injection) → fragment prompt
    Ext-->>App: Vec fragments (catalogue + prompt)
```

## 8. Points d'attention

- **Frontière d'autorité** : le trait `SkillProvider` documente explicitement que
  les ressources listées par un provider doivent être lues via ce même provider,
  jamais converties en chemin local ambiant. Cette règle est à respecter par toute
  implémentation concrète.
- **Déduplication du catalogue** : `SkillCatalog::push_entry` déduplique par
  paire `(authority, id)`. Si deux sources déclarent le même paquet sous la même
  autorité, la deuxième est silencieusement ignorée.
- **Ordre de lecture** : pour `read` et `search`, `SkillProviders` s'arrête au
  **premier succès** parmi les sources de même `kind`. En cas d'erreur sur toutes
  les sources, la **dernière erreur** est propagée.
- **Budget texte** : les limites `MAX_AVAILABLE_SKILLS_CHARS = 8 000` et
  `MAX_MAIN_PROMPT_CHARS = 40 000` sont des limites en **nombre de caractères
  Unicode**, pas en octets, ce qui peut sous-estimer le budget tokens réel.
- **`unwrap_or_else(PoisonError::into_inner)`** sur les `Mutex` : c'est un
  pattern délibéré pour survivre à une panique dans un thread concurrent, en
  continuant avec l'état empoisonné plutôt qu'en propageant.
- **Skills cachés** (`hidden_from_prompt`) : ils n'apparaissent pas dans le
  fragment de catalogue mais peuvent toujours être invoqués par chemin ou par
  nom explicite — comportement vérifié par un test d'intégration dédié.
- **Pas de doctests** (`doctest = false`) ; la couverture repose sur
  `tests/skills_extension.rs` (tests d'intégration tokio multi-thread).
- **`coder-extension-api`** absent dans la liste `DÉP` fournie : selon les
  instructions, signaler que la crate dépendante déclarée est `coder-app-server`,
  mais les dépendances directes dans `Cargo.toml` sont `coder-core`,
  `coder-core-skills`, `coder-extension-api` et `coder-protocol`.
