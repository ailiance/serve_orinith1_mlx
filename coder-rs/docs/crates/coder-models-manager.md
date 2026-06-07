# coder-models-manager

> Gestionnaire de catalogue de modèles IA : découverte distante via `/models`,
> cache disque à TTL, fusion avec le catalogue groupé, présélection par
> stratégie de rafraîchissement et presets de modes de collaboration.

| | |
|---|---|
| **Couche** | 10 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-models-manager` centralise la logique de **découverte et de mise en cache
des modèles** disponibles auprès d'un backend IA. Elle expose :

1. **Le trait `ModelsManager`** et deux implémentations concrètes :
   - `OpenAiModelsManager` — interroge un endpoint `/models` via
     `ModelsEndpointClient`, maintient un cache disque JSON horodaté
     (`models_cache.json`, TTL 5 min), fusionne avec le catalogue groupé, et
     gère les stratégies `Online` / `Offline` / `OnlineIfUncached`.
   - `StaticModelsManager` — catalogue autoritatif en mémoire (utilisé pour
     Amazon Bedrock et les tests).

2. **Le trait `ModelsEndpointClient`** — interface d'accès réseau injectable,
   permettant les tests sans I/O réseau.

3. **La logique de sélection des modèles** (`model_info.rs`) — correspondance
   longest-prefix, matching namespace/suffix, fallback sur métadonnées
   synthétiques, application des surcharges de configuration
   (`ModelsManagerConfig`).

4. **Les presets de modes de collaboration** (`collaboration_mode_presets.rs`) —
   deux presets statiques (Plan, Default) avec instructions et niveau
   de raisonnement.

5. **Des helpers pour les tests** (`test_support`) — construction hors-ligne de
   `ModelInfo` et sélection du modèle par défaut sans état distant.

**Ce que la crate ne fait PAS** : elle n'envoie pas de requêtes de complétion,
ne gère pas l'authentification (déléguée à `ModelsEndpointClient`), et ne stocke
pas de configuration utilisateur (c'est `coder-config`).

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-app-server-protocol` — `AuthMode` (filtrage ChatGPT vs API key).
  - `coder-collaboration-mode-templates` — templates de texte des modes
    `DEFAULT` et `PLAN`.
  - `coder-login` — `AuthManager` (filtre auth picker).
  - `coder-otel` — `start_global_timer` (métriques de durée cache/fetch).
  - `coder-protocol` — `ModelInfo`, `ModelPreset`, `ModelsResponse`,
    `CollaborationModeMask`, `ModeKind`, types de configuration.
  - `coder-utils-output-truncation` — `approx_bytes_for_tokens` (conversion
    token → octets pour `truncation_policy`).
  - `coder-utils-template` — `Template` (rendu du template de mode Default).
- **Dépendances externes notables** :
  - `async-trait` — macros pour les traits async.
  - `chrono` (feature `serde`) — horodatages du cache (`DateTime<Utc>`).
  - `serde` + `serde_json` — sérialisation du cache disque et du catalogue groupé.
  - `tokio` (features `fs`, `sync`, `time`) — `RwLock`, `fs::read`/`write`.
  - `tracing` — logs structurés (`info`, `error`).
  - (dev) `pretty_assertions`, `tempfile`.
- **Crates dépendantes** :
  `coder-app-server`, `coder-cli`, `coder-core`, `coder-core-api`,
  `coder-memories-write`, `coder-model-provider`, `coder-tui`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | pub | Façade : déclare les modules, `pub use` de `AuthMode` et `ModelsManagerConfig`, fonctions `bundled_models_response()` et `client_version_to_whole()`. |
| `manager` | **pub** | Traits `ModelsManager` + `ModelsEndpointClient`, implémentations `OpenAiModelsManager` et `StaticModelsManager`, logique de stratégie et de sélection. |
| `cache` | `pub(crate)` | `ModelsCacheManager` : chargement/écriture/renouvellement du cache `models_cache.json`; struct `ModelsCache` sérialisable. |
| `config` | `pub(crate)` | `ModelsManagerConfig` : struct de configuration des surcharges (fenêtre de contexte, instructions, token limits…). |
| `model_info` | **pub** | `with_config_overrides`, `model_info_from_slug` (fallback), `BASE_INSTRUCTIONS` (embed). |
| `model_presets` | **pub** | Constantes de clés de config legacy (`HIDE_GPT5_1_MIGRATION_PROMPT_CONFIG`, etc.). |
| `collaboration_mode_presets` | **pub** | `builtin_collaboration_mode_presets()` — presets Plan et Default. |
| `test_support` | **pub** | `get_model_offline_for_tests`, `construct_model_info_offline_for_tests`. |
| `manager_tests` | privé (`cfg(test)`) | Tests d'intégration du manager (stratégies, cache, auth, fusion). |
| `model_info_tests` | privé (`cfg(test)`) | Tests du fallback `model_info_from_slug`. |
| `model_info_overrides_tests` | privé (`cfg(test)`) | Tests de `with_config_overrides`. |
| `collaboration_mode_presets_tests` | privé (`cfg(test)`) | Tests des presets de modes. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `trait ModelsEndpointClient` | **pub** | `manager` | Interface async d'accès réseau : `has_command_auth()`, `uses_coder_backend()`, `list_models(client_version)`. Dérive `async_trait`. |
| `enum RefreshStrategy` | **pub** | `manager` | Stratégie de rafraîchissement : `Online`, `Offline`, `OnlineIfUncached`. Impl `Display`, `Copy`. |
| `trait ModelsManager` | **pub** | `manager` | Interface async du gestionnaire : `raw_model_catalog`, `get_remote_models`, `try_get_remote_models`, `auth_manager`, `list_models` (défaut), `build_available_models` (défaut), `list_collaboration_modes`, `try_list_models` (défaut), `get_default_model` (défaut), `get_model_info` (défaut), `refresh_if_new_etag`. Dérive `async_trait`. |
| `type SharedModelsManager` | **pub** | `manager` | `Arc<dyn ModelsManager>`. |
| `struct OpenAiModelsManager` | **pub** | `manager` | Impl `ModelsManager` avec cache disque, endpoint réseau et `RwLock<Vec<ModelInfo>>`. |
| `struct StaticModelsManager` | **pub** | `manager` | Impl `ModelsManager` depuis un catalogue en mémoire immuable. |
| `type SharedModelsEndpointClient` | privé | `manager` | `Arc<dyn ModelsEndpointClient>` (alias interne). |
| `struct ModelsCacheManager` | `pub(crate)` | `cache` | Gestion du cache disque : `cache_path: PathBuf`, `cache_ttl: Duration`. |
| `struct ModelsCache` | `pub(crate)` | `cache` | Entrée de cache sérialisable : `fetched_at: DateTime<Utc>`, `etag: Option<String>`, `client_version: Option<String>`, `models: Vec<ModelInfo>`. |
| `struct ModelsManagerConfig` | **pub** | `config` | Configuration des surcharges appliquées à `ModelInfo` : `model_context_window`, `model_auto_compact_token_limit`, `tool_output_token_limit`, `base_instructions`, `personality_enabled`, `model_supports_reasoning_summaries`, `model_catalog`. Dérive `Default`. |

### 4.2 Fonctions et méthodes

**`lib.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `bundled_models_response() -> Result<ModelsResponse, serde_json::Error>` | **pub** | Désérialise le catalogue `models.json` embarqué (`include_str!`). |
| `client_version_to_whole() -> String` | **pub** | Retourne `"MAJOR.MINOR.PATCH"` depuis les variables `CARGO_PKG_VERSION_*`. |

**`manager.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `RefreshStrategy::as_str(self) -> &'static str` | privé `const` | Retourne `"online"`, `"offline"` ou `"online_if_uncached"`. |
| `ModelsManager::list_models(&self, strategy) -> Vec<ModelPreset>` | **pub** async (défaut) | Appelle `raw_model_catalog` puis `build_available_models`. Instrumenté tracing. |
| `ModelsManager::raw_model_catalog(&self, strategy) -> ModelsResponse` | **pub** async (trait) | Retourne le catalogue brut après rafraîchissement éventuel. |
| `ModelsManager::get_remote_models(&self) -> Vec<ModelInfo>` | **pub** async (trait) | Retourne le snapshot en mémoire sans refresh. |
| `ModelsManager::try_get_remote_models(&self) -> Result<Vec<ModelInfo>, TryLockError>` | **pub** (trait) | Accès non-bloquant au snapshot. |
| `ModelsManager::auth_manager(&self) -> Option<&AuthManager>` | **pub** (trait) | Retourne le manager d'auth pour le filtrage picker. |
| `ModelsManager::build_available_models(&self, remote_models) -> Vec<ModelPreset>` | **pub** (défaut) | Trie par priorité, filtre par auth mode, marque le défaut picker. |
| `ModelsManager::list_collaboration_modes(&self) -> Vec<CollaborationModeMask>` | **pub** (trait) | Retourne les presets de modes de collaboration. |
| `ModelsManager::try_list_models(&self) -> Result<Vec<ModelPreset>, TryLockError>` | **pub** (défaut) | Non-bloquant : `try_get_remote_models` + `build_available_models`. |
| `ModelsManager::get_default_model(&self, model, strategy) -> String` | **pub** async (défaut) | Si `model` fourni, le retourne directement ; sinon sélectionne le défaut depuis `list_models`. |
| `ModelsManager::get_model_info(&self, model, config) -> ModelInfo` | **pub** async (défaut) | Récupère `get_remote_models`, construit `ModelInfo` via `construct_model_info_from_candidates`. |
| `ModelsManager::refresh_if_new_etag(&self, etag)` | **pub** async (trait) | Renouvelle le TTL si ETag identique ; sinon force un refresh `Online`. |
| `OpenAiModelsManager::new(coder_home, endpoint_client, auth_manager) -> Self` | **pub** | Construit avec cache path `{coder_home}/models_cache.json`, TTL 300 s, modèles initialisés depuis `bundled_models_response`. |
| `OpenAiModelsManager::refresh_available_models(&self, strategy) -> CoreResult<()>` | privé async | Implémente les trois branches de stratégie : Offline, OnlineIfUncached, Online. |
| `OpenAiModelsManager::fetch_and_update_models(&self) -> CoreResult<()>` | privé async | Appelle `endpoint.list_models`, applique `apply_remote_models`, persiste le cache. |
| `OpenAiModelsManager::should_refresh_models(&self) -> bool` | privé async | Vrai si `uses_coder_backend` ou `has_command_auth`. |
| `OpenAiModelsManager::get_etag(&self) -> Option<String>` | privé async | Lit le verrou `etag`. |
| `OpenAiModelsManager::apply_remote_models(&self, models)` | privé async | Logique de fusion : si ChatGPT auth + au moins un modèle visible → catalogue distants seulement ; sinon merge avec le catalogue groupé (slug → upsert). |
| `OpenAiModelsManager::try_load_cache(&self) -> bool` | privé async | Charge et applique le cache si version et TTL valides. Émet une métrique OTel de durée. |
| `StaticModelsManager::new(auth_manager, model_catalog) -> Self` | **pub** | Construit depuis un `ModelsResponse` autoritatif. |
| `construct_model_info_from_candidates(model, candidates, config) -> ModelInfo` | `pub(crate)` | Longest-prefix match → namespace/suffix retry → fallback `model_info_from_slug` → `with_config_overrides`. |
| `find_model_by_longest_prefix(model, candidates) -> Option<ModelInfo>` | privé | Cherche le candidat dont le slug est le plus long préfixe du modèle demandé. |
| `find_model_by_namespaced_suffix(model, candidates) -> Option<ModelInfo>` | privé | Tente `namespace/slug` → strip namespace → `find_model_by_longest_prefix`. Rejette les namespaces multi-segments ou invalides. |
| `load_remote_models_from_file() -> Result<Vec<ModelInfo>, io::Error>` | privé | `bundled_models_response()?.models`. |
| `default_model_from_available(available) -> String` | privé | Premier modèle `is_default`, sinon premier de la liste, sinon `""`. |

**`cache.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `ModelsCacheManager::new(cache_path, cache_ttl) -> Self` | `pub(crate)` | Constructeur. |
| `ModelsCacheManager::load_fresh(&self, expected_version) -> Option<ModelsCache>` | `pub(crate)` async | Charge le cache si version match et TTL non expiré. Logs détaillés. |
| `ModelsCacheManager::persist_cache(&self, models, etag, client_version)` | `pub(crate)` async | Sérialise et écrit le cache (crée les répertoires si nécessaire). Absorbe les erreurs. |
| `ModelsCacheManager::renew_cache_ttl(&self) -> io::Result<()>` | `pub(crate)` async | Met à jour `fetched_at` à `now()` sans changer les modèles. |
| `ModelsCacheManager::load(&self) -> io::Result<Option<ModelsCache>>` | privé async | Lecture brute du fichier JSON. |
| `ModelsCacheManager::save_internal(&self, cache) -> io::Result<()>` | privé async | Écriture atomique via `tokio::fs::write`. |
| `ModelsCacheManager::set_ttl(&mut self, ttl)` | `pub(crate)` `#[cfg(test)]` | Modifie le TTL pour les tests. |
| `ModelsCacheManager::manipulate_cache_for_test<F>(&self, f)` | `pub(crate)` `#[cfg(test)]` async | Charge, applique `f(&mut fetched_at)`, réécrit. |
| `ModelsCacheManager::mutate_cache_for_test<F>(&self, f)` | `pub(crate)` `#[cfg(test)]` async | Charge, applique `f(&mut cache)`, réécrit. |
| `ModelsCache::is_fresh(&self, ttl) -> bool` | privé | `age = now - fetched_at ≤ ttl` (retourne `false` si `ttl == 0`). |

**`model_info.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `with_config_overrides(model, config) -> ModelInfo` | **pub** | Applique les surcharges : `supports_reasoning_summaries` (uniquement `true`), `context_window` (clamp sur `max_context_window`), `auto_compact_token_limit`, `truncation_policy`, `base_instructions`, `model_messages` (si `personality_enabled`). |
| `model_info_from_slug(slug) -> ModelInfo` | **pub** | Génère un `ModelInfo` de fallback avec valeurs par défaut raisonnables. Log `warn`. |
| `local_personality_messages_for_slug(slug) -> Option<ModelMessages>` | privé | Retourne les messages de personnalité pour `"gpt-5.2-coder"` et `"exp-coder-personality"`. |

**`model_presets.rs`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `HIDE_GPT5_1_MIGRATION_PROMPT_CONFIG` | **pub** `const &str` | `"hide_gpt5_1_migration_prompt"` — clé de config legacy. |
| `HIDE_GPT_5_1_AILIANCE_CODER_MAX_MIGRATION_PROMPT_CONFIG` | **pub** `const &str` | `"hide_gpt-5.1-coder-max_migration_prompt"` — clé de config legacy. |

**`collaboration_mode_presets.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `builtin_collaboration_mode_presets() -> Vec<CollaborationModeMask>` | **pub** | Retourne `[plan_preset(), default_preset()]`. |
| `plan_preset() -> CollaborationModeMask` | privé | Preset Plan : `ModeKind::Plan`, `reasoning_effort: Medium`, instructions `COLLABORATION_MODE_PLAN`. |
| `default_preset() -> CollaborationModeMask` | privé | Preset Default : `ModeKind::Default`, instructions rendues depuis template avec liste des modes TUI visibles. |
| `default_mode_instructions() -> String` | privé | Rend `COLLABORATION_MODE_DEFAULT_TEMPLATE` avec `KNOWN_MODE_NAMES`. |
| `format_mode_names(modes) -> String` | privé | Formate une liste de modes : `""none"`, `"A"`, `"A and B"`, `"A, B, C"`. |

**`test_support.rs`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `get_model_offline_for_tests(model) -> String` | **pub** | Si `model` fourni, le retourne ; sinon sélectionne le premier modèle visible dans `bundled_models_response`. |
| `construct_model_info_offline_for_tests(model, config) -> ModelInfo` | **pub** | Appelle `construct_model_info_from_candidates` avec le `model_catalog` de config ou une liste vide. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `MODEL_CACHE_FILE` | privé `const &str` | `manager` | `"models_cache.json"` — nom du fichier de cache dans `coder_home`. |
| `DEFAULT_MODEL_CACHE_TTL` | privé `const Duration` | `manager` | `Duration::from_secs(300)` — TTL du cache (5 minutes). |
| `BASE_INSTRUCTIONS` | **pub** `const &str` | `model_info` | Contenu de `../prompt.md` embarqué via `include_str!`. Instructions de base du modèle par défaut. |
| `DEFAULT_PERSONALITY_HEADER` | privé `const &str` | `model_info` | En-tête d'identité pour les modèles avec personnalité (`"You are Coder…"`). |
| `LOCAL_FRIENDLY_TEMPLATE` | privé `const &str` | `model_info` | Template de personnalité `"friendly"` pour `gpt-5.2-coder`. |
| `LOCAL_PRAGMATIC_TEMPLATE` | privé `const &str` | `model_info` | Template de personnalité `"pragmatic"` pour `gpt-5.2-coder`. |
| `PERSONALITY_PLACEHOLDER` | privé `const &str` | `model_info` | `"{{ personality }}"` — marqueur de substitution dans le template d'instructions. |
| `KNOWN_MODE_NAMES_TEMPLATE_KEY` | privé `const &str` | `collaboration_mode_presets` | `"KNOWN_MODE_NAMES"` — clé de substitution du template Default. |
| `COLLABORATION_MODE_DEFAULT_TEMPLATE` | privé `static LazyLock<Template>` | `collaboration_mode_presets` | Template parsé une fois (panic à l'init si invalide). |
| `HIDE_GPT5_1_MIGRATION_PROMPT_CONFIG` | **pub** `const &str` | `model_presets` | `"hide_gpt5_1_migration_prompt"`. |
| `HIDE_GPT_5_1_AILIANCE_CODER_MAX_MIGRATION_PROMPT_CONFIG` | **pub** `const &str` | `model_presets` | `"hide_gpt-5.1-coder-max_migration_prompt"`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `AuthMode` | `coder_app_server_protocol::AuthMode` |
| `ModelsManagerConfig` | `config::ModelsManagerConfig` |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_models_manager"]
        LIB["lib.rs\nbundled_models_response\nclient_version_to_whole\npub use AuthMode, ModelsManagerConfig"]

        subgraph mgr["manager.rs"]
            TRAIT["trait ModelsManager\n(list_models, raw_model_catalog,\nget_remote_models, ...)"]
            OPENAI["OpenAiModelsManager\n(RwLock remote_models, etag\nModelsCacheManager\nSharedModelsEndpointClient)"]
            STATIC["StaticModelsManager\n(Vec remote_models)"]
            ENDPOINT["trait ModelsEndpointClient\n(has_command_auth, uses_coder_backend,\nlist_models)"]
            STRAT["RefreshStrategy\n(Online/Offline/OnlineIfUncached)"]
            OPENAI -->|"impl"| TRAIT
            STATIC -->|"impl"| TRAIT
        end

        subgraph cache["cache.rs"]
            CACHE["ModelsCacheManager\nload_fresh / persist_cache\nrenew_cache_ttl"]
            CACHEOBJ["ModelsCache\nfetched_at / etag / client_version / models"]
            CACHE --> CACHEOBJ
        end

        subgraph minfo["model_info.rs"]
            OVERRIDES["with_config_overrides"]
            FALLBACK["model_info_from_slug\n(BASE_INSTRUCTIONS embed)"]
        end

        subgraph collab["collaboration_mode_presets.rs"]
            PRESETS["builtin_collaboration_mode_presets\nplan_preset / default_preset"]
        end

        subgraph tsup["test_support.rs"]
            TESTHELP["get_model_offline_for_tests\nconstruct_model_info_offline_for_tests"]
        end

        OPENAI --> CACHE
        OPENAI --> minfo
        STATIC --> minfo
        TRAIT -->|"défaut"| collab
        LIB --> mgr
        LIB --> minfo
        LIB --> tsup
    end

    PROTOCOL["coder-protocol\nModelInfo / ModelPreset / ModelsResponse"]
    LOGIN["coder-login\nAuthManager"]
    OTEL["coder-otel\nstart_global_timer"]
    COLLABTPL["coder-collaboration-mode-templates\nDEFAULT / PLAN"]
    TRUNCUTIL["coder-utils-output-truncation\napprox_bytes_for_tokens"]

    mgr -.->|"types"| PROTOCOL
    mgr -.->|"filtrage auth"| LOGIN
    cache -.->|"métriques"| OTEL
    collab -.->|"templates"| COLLABTPL
    minfo -.->|"token→bytes"| TRUNCUTIL
```

---

## 6. Diagramme de flux (rafraîchissement `OnlineIfUncached`)

```mermaid
flowchart TD
    A["raw_model_catalog(OnlineIfUncached)"] --> B["refresh_available_models(OnlineIfUncached)"]
    B --> C{"should_refresh_models ?\n(uses_coder_backend ou has_command_auth)"}
    C -->|non| D["try_load_cache()\n(si Offline ou OnlineIfUncached)"]
    D --> Z0["retourne modèles en mémoire"]
    C -->|oui| E{"stratégie = OnlineIfUncached"}
    E -->|oui| F["try_load_cache()"]
    F --> G{"cache valide\n(version + TTL) ?"}
    G -->|oui| Z1["cache hit → retourne sans fetch réseau"]
    G -->|non| H["fetch_and_update_models()"]
    H --> I["endpoint.list_models(client_version)"]
    I --> J["apply_remote_models(models)"]
    J --> K{"auth ChatGPT ET\nau moins 1 modèle visible ?"}
    K -->|oui| L["remote_models = models distants seulement"]
    K -->|non| M["Merge : bundled + distants\n(upsert par slug)"]
    L --> N["persist_cache(models, etag)"]
    M --> N
    N --> Z2["retourne modèles mis à jour"]
```

---

## 7. Diagramme de séquence (sélection du modèle par défaut)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (ex. coder-core)"
    participant MM as "ModelsManager"
    participant Endpoint as "ModelsEndpointClient"
    participant Cache as "ModelsCacheManager"
    participant MI as "model_info"

    Caller->>MM: get_default_model(None, OnlineIfUncached)
    MM->>MM: list_models(OnlineIfUncached)
    MM->>MM: raw_model_catalog(OnlineIfUncached)
    MM->>Endpoint: uses_coder_backend() / has_command_auth()
    Endpoint-->>MM: bool
    alt refresh nécessaire
        MM->>Cache: load_fresh(client_version)
        Cache-->>MM: Option<ModelsCache>
        alt cache miss
            MM->>Endpoint: list_models(client_version)
            Endpoint-->>MM: (Vec<ModelInfo>, Option<String>)
            MM->>Cache: persist_cache(models, etag)
        end
    end
    MM->>MM: build_available_models(remote_models)
    Note over MM: trie par priorité, filtre auth,\nmarque is_default
    MM-->>Caller: default_model_from_available(presets) → String

    Caller->>MM: get_model_info(model_slug, config)
    MM->>MM: get_remote_models()
    MM->>MI: construct_model_info_from_candidates(slug, candidates, config)
    MI->>MI: find_model_by_longest_prefix
    alt pas trouvé
        MI->>MI: find_model_by_namespaced_suffix
    end
    alt toujours pas trouvé
        MI->>MI: model_info_from_slug (fallback, warn log)
    end
    MI->>MI: with_config_overrides(model_info, config)
    MI-->>MM: ModelInfo
    MM-->>Caller: ModelInfo
```

---

## 8. Points d'attention

- **Catalogue groupé (`models.json`) comme socle** : lors d'une fusion avec
  des modèles distants (mode non-ChatGPT), `apply_remote_models` recharge le
  catalogue groupé à chaque appel (`load_remote_models_from_file`), puis
  applique un upsert par slug. Cela garantit que les modèles supprimés de la
  liste distante disparaissent du catalogue actif. En revanche, un `unwrap` sur
  `bundled_models_response()` dans `load_remote_models_from_file` panique si
  `models.json` ne parse pas — mais ce fichier est embarqué et validé par les
  tests de roundtrip.

- **Mode ChatGPT : liste distante autoritaire** : si l'auth courante est
  `ChatGPT` ou `ChatgptAuthTokens` **et** qu'au moins un modèle distant a
  `visibility = List`, la liste distante remplace intégralement le catalogue
  en mémoire. Toute suppression côté serveur est immédiatement reflétée — mais
  un modèle présent uniquement dans `models.json` (non renvoyé par le serveur)
  sera invisible en mode ChatGPT.

- **TTL du cache non partagé entre providers** : TODO documenté dans le code
  (`// TODO(celia-oai): Include provider identity in cache eligibility`). Si
  l'utilisateur change de provider, un cache frais d'un autre provider peut
  être consommé jusqu'à expiration du TTL (5 min).

- **`try_load_cache` vs. `should_refresh_models`** : le cache n'est consulté
  que si `should_refresh_models()` retourne `true`. Pour un provider sans auth
  (`uses_coder_backend = false`, `has_command_auth = false`), le cache n'est
  jamais chargé et les modèles restent ceux du catalogue groupé.

- **`COLLABORATION_MODE_DEFAULT_TEMPLATE` panique à l'initialisation** : le
  `LazyLock` appelle `unwrap_or_else(|err| panic!(…))`. Une régression dans le
  template `coder-collaboration-mode-templates` cassera le démarrage.

- **`model_info_from_slug` sert de filet de sécurité** : les valeurs par défaut
  (`context_window: 272_000`, `truncation_policy: bytes(10_000)`,
  `visibility: None`) sont conservatrices. Tout modèle non répertorié sera
  fonctionnel mais avec des métadonnées réduites. Le champ
  `used_fallback_model_metadata: true` permet aux appelants de détecter ce cas.

- **`test_support` est public** : le module `test_support` est exposé avec
  visibilité `pub` et non `#[cfg(test)]`. Il est destiné aux tests des crates
  dépendantes. Le commentaire de module avertit explicitement de ne pas en
  dépendre en production.

- **Surcharge `model_supports_reasoning_summaries`** : la config ne peut
  qu'**activer** le support (`Some(true)`) — `Some(false)` est ignoré si le
  modèle déclare déjà `supports_reasoning_summaries = true`. C'est intentionnel
  (cf. tests `reasoning_summaries_override_false_does_not_disable_support`).
