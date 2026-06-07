# coder-connectors

> Couche d'accès au répertoire de connecteurs ChatGPT : récupération paginée,
> cache mémoire + disque, fusion de sources, filtrage des connecteurs non
> autorisés, et collecte des connecteurs accessibles depuis les outils actifs.

| | |
|---|---|
| **Couche** | 6 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-connectors` centralise toute la logique relative au catalogue de
connecteurs du directory ChatGPT :

- **Récupération paginée** du répertoire via un callback `fetch_page` fourni
  par l'appelant (abstraction réseau).
- **Fusion de sources** : liste publique `/connectors/directory/list` + liste
  workspace `/connectors/directory/list_workspace`, dédupliquée par `id` avec
  stratégie « first-wins / remplissage des champs manquants ».
- **Normalisation** : slug d'URL, nom d'affichage, description, URL
  d'installation.
- **Cache bicouche** : mémoire vive (singleton `LazyLock<Mutex>`) avec TTL
  d'une heure, disque JSON (répertoire `cache/coder_app_directory/`,
  versionnage de schéma, clé = SHA-1 du `ConnectorDirectoryCacheKey`
  sérialisé).
- **Filtrage** : liste statique de connecteurs interdits, variante pour les
  originateurs first-party (`coder_atlas`, `coder_chatgpt_desktop`).
- **Collecte des connecteurs accessibles** depuis des outils actifs
  (`AccessibleConnectorTool`).
- **Fusion finale** (module `merge`) entre connecteurs du répertoire et
  connecteurs accessibles, avec réconciliation des noms, logos et
  `plugin_display_names`.
- **Utilitaires de métadonnées** : label d'affichage, slug de mention, URL
  d'installation, tri.

La crate ne fait **aucun** appel réseau direct (la couche réseau est injectée
via le callback `fetch_page`). Elle ne gère ni authentification ni sessions.

## 2. Position architecturale

- **Dépendances internes** : `coder-app-server-protocol` (types `AppInfo`,
  `AppBranding`, `AppMetadata`).
- **Dépendances externes notables** :
  - `anyhow` — propagation d'erreurs.
  - `serde` + `serde_json` — sérialisation du cache et des réponses.
  - `sha1` — hachage de la clé de cache disque.
  - `tracing` — warnings sur erreurs de cache.
  - `urlencoding` — encodage du token de pagination.
- **Crates dépendantes** : `coder-core`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique : déclaration des modules, types `ConnectorDirectoryCacheKey`, `DirectoryListResponse`, `DirectoryApp`, `CachedConnectorDirectory`, singleton `CONNECTOR_DIRECTORY_CACHE`, fonctions de récupération/cache/fusion/normalisation. |
| `accessible` | **pub** (`pub mod`) | Collecte des connecteurs accessibles depuis une liste d'`AccessibleConnectorTool`. |
| `directory_cache` | privé (`mod`) | Persistance disque du cache (lecture, écriture, invalidation de schéma). Expose `ConnectorDirectoryCacheContext` via `pub use`. |
| `filter` | **pub** (`pub mod`) | Filtrage des connecteurs interdits et non-découvrables. |
| `merge` | **pub** (`pub mod`) | Fusion entre connecteurs du répertoire et connecteurs accessibles/plugin. |
| `metadata` | **pub** (`pub mod`) | Utilitaires de métadonnées : labels, slugs, URL d'installation, tri. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ConnectorDirectoryCacheKey` | **pub** | `lib.rs` | Clé de cache : URL de base, `account_id`, `chatgpt_user_id`, `is_workspace_account`. `Serialize` + `Deserialize` + `PartialEq`. |
| `impl ConnectorDirectoryCacheKey` | **pub** | `lib.rs` | Constructeur `new(...)`. |
| `struct CachedConnectorDirectory` | privé | `lib.rs` | Entrée mémoire : clé, `expires_at: Instant`, `Vec<AppInfo>`. |
| `struct DirectoryListResponse` | **pub** | `lib.rs` | Réponse de pagination : `apps`, `next_token`. |
| `struct DirectoryApp` | **pub** | `lib.rs` | App brute du directory (avant conversion en `AppInfo`). Champs : `id`, `name`, `description`, `app_metadata`, `branding`, `labels`, `logo_url`, `logo_url_dark`, `distribution_channel`, `visibility`. |
| `struct ConnectorDirectoryCacheContext` | **pub** | `directory_cache` | Contexte de cache disque : `coder_home: PathBuf` + `cache_key`. |
| `impl ConnectorDirectoryCacheContext` | **pub** / privé(crate) | `directory_cache` | `new(...)` (pub), `cache_path()` (pub(crate)). |
| `enum CachedConnectorDirectoryDiskLoad` | privé(crate) | `directory_cache` | Résultat de chargement disque : `Hit { connectors }`, `Missing`, `Invalid`. |
| `struct ConnectorDirectoryDiskCache` | privé | `directory_cache` | Sérialisation JSON : `schema_version: u8`, `connectors: Vec<AppInfo>`. |
| `struct AccessibleConnectorTool` | **pub** | `accessible` | Représentation d'un outil actif : `connector_id`, `connector_name`, `connector_description`, `plugin_display_names`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `cached_directory_connectors(cache_context: &ConnectorDirectoryCacheContext) -> Option<Vec<AppInfo>>` | **pub** | `lib.rs` | Retourne les connecteurs depuis le cache mémoire (sans TTL) ou disque. |
| `cached_directory_connectors_in_memory(cache_key: &ConnectorDirectoryCacheKey) -> Option<Vec<AppInfo>>` | privé | `lib.rs` | Lecture du singleton mémoire sans vérification TTL. |
| `unexpired_directory_connectors_in_memory(cache_key: &ConnectorDirectoryCacheKey) -> Option<Vec<AppInfo>>` | privé | `lib.rs` | Lecture du singleton mémoire avec vérification TTL. |
| `list_all_connectors_with_options<F, Fut>(cache_context, is_workspace_account, force_refetch, fetch_page) -> anyhow::Result<Vec<AppInfo>>` | **pub** `async` | `lib.rs` | Point d'entrée principal : récupère, fusionne, normalise, met en cache. |
| `write_cached_directory_connectors(cache_context: &ConnectorDirectoryCacheContext, connectors: &[AppInfo])` | privé | `lib.rs` | Écrit en mémoire (avec TTL) et sur disque. |
| `write_cached_directory_connectors_in_memory(cache_key, connectors, ttl)` | privé | `lib.rs` | Met à jour uniquement le singleton mémoire. |
| `list_directory_connectors<F, Fut>(fetch_page: &mut F) -> anyhow::Result<Vec<DirectoryApp>>` | privé `async` | `lib.rs` | Récupération paginée via `/connectors/directory/list`. |
| `list_workspace_connectors<F, Fut>(fetch_page: &mut F) -> anyhow::Result<Vec<DirectoryApp>>` | privé `async` | `lib.rs` | Récupération unique via `/connectors/directory/list_workspace` (échec silencieux → `vec![]`). |
| `merge_directory_apps(apps: Vec<DirectoryApp>) -> Vec<DirectoryApp>` | privé | `lib.rs` | Déduplique par `id` avec `merge_directory_app`. |
| `merge_directory_app(existing: &mut DirectoryApp, incoming: DirectoryApp)` | privé | `lib.rs` | Fusionne champ par champ (first-wins + remplissage). |
| `is_hidden_directory_app(app: &DirectoryApp) -> bool` | privé | `lib.rs` | Retourne `true` si `visibility == "HIDDEN"`. |
| `directory_app_to_app_info(app: DirectoryApp) -> AppInfo` | privé | `lib.rs` | Convertit `DirectoryApp` en `AppInfo` (install_url = None, is_accessible = false). |
| `connector_install_url(name: &str, connector_id: &str) -> String` | privé | `lib.rs` | Génère `https://chatgpt.com/apps/{slug}/{id}`. |
| `connector_name_slug(name: &str) -> String` | privé | `lib.rs` | Normalise le nom en slug alphanumérique ASCII lowercase. |
| `normalize_connector_name(name: &str, connector_id: &str) -> String` | privé | `lib.rs` | Retourne `connector_id` si le nom est vide après trim. |
| `normalize_connector_value(value: Option<&str>) -> Option<String>` | privé | `lib.rs` | Trim + filtre les chaînes vides. |
| `load_cached_directory_connectors_from_disk(cache_context: &ConnectorDirectoryCacheContext) -> CachedConnectorDirectoryDiskLoad` | privé(crate) | `directory_cache` | Lit, désérialise, vérifie le `schema_version`. Supprime le fichier si invalide. |
| `write_cached_directory_connectors_to_disk(cache_context, connectors: &[AppInfo])` | privé(crate) | `directory_cache` | Sérialise et écrit le JSON de cache. |
| `sha1_hex(value: &str) -> String` | privé | `directory_cache` | Calcule le SHA-1 hexadécimal d'une chaîne. |
| `collect_accessible_connectors<I>(tools: I) -> Vec<AppInfo>` | **pub** | `accessible` | Agrège les `AccessibleConnectorTool` en `Vec<AppInfo>`, dédupliqués par `connector_id`, triés par accessibilité puis nom. |
| `filter_tool_suggest_discoverable_connectors(directory_connectors, accessible_connectors, discoverable_connector_ids, originator_value) -> Vec<AppInfo>` | **pub** | `filter` | Filtre les connecteurs non installés et découvrables (pour suggestion dans l'interface). |
| `filter_disallowed_connectors(connectors: Vec<AppInfo>, originator_value: &str) -> Vec<AppInfo>` | **pub** | `filter` | Supprime les connecteurs de la liste noire. |
| `is_first_party_chat_originator(originator_value: &str) -> bool` | privé | `filter` | Retourne `true` pour `"coder_atlas"` ou `"coder_chatgpt_desktop"`. |
| `is_connector_id_allowed(connector_id: &str, first_party_chat_originator: bool) -> bool` | privé | `filter` | Vérifie l'appartenance à la liste noire appropriée. |
| `merge_connectors(connectors: Vec<AppInfo>, accessible_connectors: Vec<AppInfo>) -> Vec<AppInfo>` | **pub** | `merge` | Fusionne répertoire + accessibles, corrige noms/logos, déduplique `plugin_display_names`. |
| `merge_plugin_connectors<I>(connectors: Vec<AppInfo>, plugin_app_ids: I) -> Vec<AppInfo>` | **pub** | `merge` | Ajoute des connecteurs « plugin » manquants à une liste existante. |
| `merge_plugin_connectors_with_accessible<I>(plugin_app_ids, accessible_connectors) -> Vec<AppInfo>` | **pub** | `merge` | Filtre les `plugin_app_ids` présents dans `accessible_connectors` puis fusionne. |
| `plugin_connector_to_app_info(connector_id: String) -> AppInfo` | **pub** | `merge` | Crée un `AppInfo` placeholder (nom = id) pour un connecteur plugin. |
| `connector_display_label(connector: &AppInfo) -> String` | **pub** | `metadata` | Retourne `connector.name`. |
| `connector_mention_slug(connector: &AppInfo) -> String` | **pub** | `metadata` | Slug de mention depuis le nom. |
| `connector_mention_slug_from_name(name: &str) -> String` | **pub** | `metadata` | Délègue à `connector_name_slug`. |
| `connector_install_url(name: &str, connector_id: &str) -> String` | **pub** | `metadata` | Délègue à la fonction privée de `lib.rs`. |
| `sanitize_name(name: &str) -> String` | **pub** | `metadata` | Slug avec `-` remplacés par `_`. |
| `sort_connectors_by_accessibility_and_name(connectors: &mut [AppInfo])` | privé(crate) | `metadata` | Tri : accessible desc, puis nom asc, puis id asc. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `CONNECTORS_CACHE_TTL` | **pub** `const Duration` | `lib.rs` | `Duration::from_secs(3600)` — TTL du cache mémoire. |
| `CONNECTOR_DIRECTORY_CACHE` | privé `static LazyLock<StdMutex<Option<CachedConnectorDirectory>>>` | `lib.rs` | Singleton de cache mémoire partagé entre appels. |
| `CONNECTOR_DIRECTORY_DISK_CACHE_SCHEMA_VERSION` | privé(crate) `const u8` | `directory_cache` | `1` — version de schéma JSON pour invalidation automatique. |
| `CONNECTOR_DIRECTORY_DISK_CACHE_DIR` | privé `const &str` | `directory_cache` | `"cache/coder_app_directory"` — sous-répertoire relatif au `coder_home`. |
| `DISALLOWED_CONNECTOR_IDS` | privé `const &[&str]` | `filter` | 6 identifiants de connecteurs interdits pour les originateurs non first-party. |
| `FIRST_PARTY_CHAT_DISALLOWED_CONNECTOR_IDS` | privé `const &[&str]` | `filter` | 1 identifiant interdit pour les originateurs first-party (`coder_atlas`, `coder_chatgpt_desktop`). |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `ConnectorDirectoryCacheContext` | `directory_cache::ConnectorDirectoryCacheContext` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_connectors"]
        LIB["lib.rs\nConnectorDirectoryCacheKey\nDirectoryListResponse / DirectoryApp\nlist_all_connectors_with_options\ncached_directory_connectors\nmerge / normalise / filtre internes"]
        ACC["mod accessible (pub)\ncollect_accessible_connectors\nAccessibleConnectorTool"]
        DCACHE["mod directory_cache (privé)\nConnectorDirectoryCacheContext\nload / write disk cache\nCachedConnectorDirectoryDiskLoad"]
        FILT["mod filter (pub)\nfilter_disallowed_connectors\nfilter_tool_suggest_discoverable_connectors"]
        MERGE["mod merge (pub)\nmerge_connectors\nmerge_plugin_connectors\nplugin_connector_to_app_info"]
        META["mod metadata (pub)\nconnector_display_label\nconnector_mention_slug\nconnector_install_url\nsanitize_name\nsort_connectors_by_accessibility_and_name"]
    end

    LIB --> DCACHE
    LIB --> ACC
    MERGE --> META
    ACC --> META
    FILT --> META

    subgraph ext["Dépendances externes"]
        PROTO["coder-app-server-protocol\nAppInfo / AppBranding / AppMetadata"]
        SHA1["sha1"]
        SERDE["serde / serde_json"]
        TRACING["tracing"]
        URLENC["urlencoding"]
    end

    LIB -.-> PROTO
    DCACHE -.-> SHA1
    LIB -.-> SERDE
    DCACHE -.-> SERDE
    DCACHE -.-> TRACING
    LIB -.-> URLENC
```

## 6. Diagramme de flux (récupération avec cache)

```mermaid
flowchart TD
    A["list_all_connectors_with_options(cache_context, is_workspace, force_refetch, fetch_page)"] --> B{"force_refetch = false\net cache mémoire non expiré ?"}
    B -->|Oui| Z1["Retourne Vec AppInfo (mémoire)"]
    B -->|Non| C["list_directory_connectors(fetch_page)\npagination /connectors/directory/list"]
    C --> D{"is_workspace_account ?"}
    D -->|Oui| E["list_workspace_connectors(fetch_page)\n/connectors/directory/list_workspace"]
    D -->|Non| F["merge_directory_apps(apps)\ndéduplique par id"]
    E --> F
    F --> G["directory_app_to_app_info\npour chaque app"]
    G --> H["normalize_connector_name\nnormalize_connector_value\nconnector_install_url"]
    H --> I["Tri alphabétique (nom, id)"]
    I --> J["write_cached_directory_connectors\n→ mémoire (TTL 1h) + disque JSON"]
    J --> Z2["Retourne Vec AppInfo"]

    subgraph "cached_directory_connectors (lecture seule)"
        R1["Cache mémoire (sans TTL) ?"] -->|Hit| Z3["Retourne Vec AppInfo"]
        R1 -->|Miss| R2["load_cached_directory_connectors_from_disk\nschema_version == 1 ?"]
        R2 -->|Hit| R3["write_cached_directory_connectors_in_memory\n(TTL=0)\nRetourne Vec AppInfo"]
        R2 -->|Invalid ou Missing| Z4["Retourne None"]
    end
```

## 7. Diagramme de séquence (appel initial puis utilisation du cache)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (coder-core)"
    participant Lib as "lib.rs"
    participant MemCache as "CONNECTOR_DIRECTORY_CACHE"
    participant DiskCache as "directory_cache"
    participant Network as "fetch_page (callback réseau)"

    Caller->>Lib: list_all_connectors_with_options(ctx, false, false, fetch_page)
    Lib->>MemCache: unexpired_directory_connectors_in_memory(key)
    MemCache-->>Lib: None (cache vide)
    Lib->>Network: GET /connectors/directory/list?external_logos=true
    Network-->>Lib: DirectoryListResponse { apps, next_token }
    loop pagination
        Lib->>Network: GET /connectors/directory/list?token=...
        Network-->>Lib: DirectoryListResponse { apps, next_token: None }
    end
    Lib->>Lib: merge_directory_apps + normalise + trie
    Lib->>MemCache: write (TTL 1h)
    Lib->>DiskCache: write_cached_directory_connectors_to_disk(JSON)
    Lib-->>Caller: Ok(Vec AppInfo)

    Note over Caller,MemCache: Appel suivant (dans la même heure)
    Caller->>Lib: list_all_connectors_with_options(ctx, false, false, fetch_page)
    Lib->>MemCache: unexpired_directory_connectors_in_memory(key)
    MemCache-->>Lib: Some(Vec AppInfo) (hit non expiré)
    Lib-->>Caller: Ok(Vec AppInfo) (aucun appel réseau)
```

## 8. Points d'attention

- **Singleton global et tests concurrents** : `CONNECTOR_DIRECTORY_CACHE` est
  partagé entre tous les tests ; les tests intégrés utilisent un
  `tokio::sync::Mutex` statique `CONNECTOR_DIRECTORY_CACHE_TEST_LOCK` avec
  `#[expect(clippy::await_holding_invalid_type)]` pour sérialiser l'accès.
  Toute modification parallèle du cache en production est protégée par
  `std::sync::Mutex` (stratégie `PoisonError::into_inner` sur empoisonnement).
- **TTL = 0 pour le warm-up depuis le disque** : lorsque
  `cached_directory_connectors` charge depuis le disque, il écrit le résultat
  en mémoire avec `ttl = Duration::ZERO`. Ainsi le prochain appel à
  `list_all_connectors_with_options` déclenche un vrai rafraîchissement réseau
  tout en permettant l'affichage immédiat de données obsolètes.
- **Versionnage de schéma disque** : la version `1` est vérifiée à la lecture ;
  toute incompatibilité supprime silencieusement le fichier. Penser à
  incrémenter `CONNECTOR_DIRECTORY_DISK_CACHE_SCHEMA_VERSION` à chaque
  changement de structure de `ConnectorDirectoryDiskCache`.
- **Listes noires hardcodées** : `DISALLOWED_CONNECTOR_IDS` et
  `FIRST_PARTY_CHAT_DISALLOWED_CONNECTOR_IDS` contiennent des identifiants
  opaques. La sémantique de ces interdictions n'est pas documentée dans le
  code.
- **`unwrap_or_default()` sur sérialisation de la clé de cache** : dans
  `cache_path()`, `serde_json::to_string(&self.cache_key).unwrap_or_default()`
  retourne une chaîne vide en cas d'échec, ce qui produirait un SHA-1 constant
  et une collision de clé. En pratique, `ConnectorDirectoryCacheKey` ne contient
  que des types trivialement sérialisables.
- **Absence d'`unwrap` strict** : le code contourne la règle clippy projet via
  `unwrap_or_else(std::sync::PoisonError::into_inner)` pour les mutex —
  comportement intentionnel documenté par le pattern.
