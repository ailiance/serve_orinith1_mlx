# coder-cloud-config

> Chargement, mise en cache et rafraîchissement de la configuration hébergée
> dans le cloud (politiques d'entreprise) pour Coder : transport HTTP vers le
> backend, cache HMAC-signé sur disque (30 min TTL), et validation des bundles
> avant injection dans `coder-config`.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-cloud-config` est la couche qui va chercher les **bundles de configuration
cloud** (fragments TOML de configuration et de requirements gérés par l'entreprise)
et les met à disposition de `coder-config` via un `CloudConfigBundleLoader`.

Ses responsabilités sont :

- **Transport** (`backend.rs`) : interroger l'API `GET /config-bundle` du backend
  Coder via `coder-backend-client` et convertir la réponse en `CloudConfigBundle`.
  Classifier les erreurs en « retryable » ou « unauthorized ».
- **Service** (`service.rs`) : orchestrer le cycle complet — vérification
  d'éligibilité (plan payant + backend Coder), cache-first au démarrage, retries
  avec backoff exponentiel (5 tentatives max), récupération d'auth (refresh token),
  et boucle de rafraîchissement en arrière-plan (toutes les 5 minutes).
- **Cache** (`cache.rs`) : persister le bundle sur disque signé HMAC-SHA256,
  scopé à l'identité (chatgpt_user_id + account_id), TTL 30 min, version 1.
- **Validation** (`validation.rs`) : parser le bundle en `CloudConfigBundleLayers`
  et composer les requirements pour détecter les erreurs avant de l'utiliser.
- **Métriques** (`metrics.rs`) : émettre des compteurs OTEL pour chaque tentative
  de fetch, le résultat final et le chargement au démarrage/refresh.
- **Façade** (`bundle_loader.rs`) : construire le `CloudConfigBundleLoader`
  (tâche `tokio::spawn` + tâche de refresh) à partir d'un `AuthManager` et
  d'une URL de base.

**Ce que la crate ne fait PAS** :

- Elle ne parse pas ni ne compose la configuration Coder (c'est `coder-config`).
- Elle n'implémente pas l'authentification (c'est `coder-login`).
- Elle ne gère pas la politique de sandbox ni les permissions utilisateur.

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-backend-client` — `Client::from_auth`, `get_config_bundle()`,
    `ConfigBundleResponse`, `DeliveredTomlFragment`.
  - `coder-config` — `CloudConfigBundle`, `CloudConfigBundleLoader`,
    `CloudConfigBundleLoadError`, `CloudConfigBundleLoadErrorCode`,
    `CloudConfigBundleLayers`, `CloudConfigFragment`, `CloudRequirementsFragment`,
    `CloudConfigTomlBundle`, `CloudRequirementsTomlBundle`, `compose_requirements`,
    `AbsolutePathBuf`, `types::AuthCredentialsStoreMode`.
  - `coder-core` — `util::backoff` (délai exponentiel entre retries).
  - `coder-login` — `AuthManager`, `CoderAuth`, `UnauthorizedRecovery`,
    `RefreshTokenError`.
  - `coder-otel` — `global()` (métriques OTEL), `start_global_timer`.
  - `coder-protocol` — `account::PlanType` (éligibilité cloud config).
- **Dépendances externes notables** :
  - `base64` — encodage de la signature HMAC en Base64 standard.
  - `chrono` (feature `serde`) — `DateTime<Utc>` dans le cache (TTL, `cached_at`,
    `expires_at`).
  - `hmac` (0.12.1) + `sha2` — HMAC-SHA256 pour signer/vérifier le cache.
  - `serde` / `serde_json` — sérialisation du fichier de cache et des fragments.
  - `thiserror` — `CloudConfigBundleCacheError`, `CacheLoadStatus`.
  - `tokio` (features `fs`, `rt`, `sync`, `time`) — I/O asynchrone, timers,
    `timeout`, `sleep`.
  - `tracing` — logs structurés (`info!`, `warn!`, `error!`).
- **Crates dépendantes** : `coder-app-server`, `coder-exec`, `coder-tui`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les modules ; réexporte `cloud_config_bundle_loader` et `cloud_config_bundle_loader_for_storage`. |
| `backend` | privé (`mod backend`) | Trait `BundleClient`, impl `BackendBundleClient`, enum `BundleRequestError`, `RetryableFailureKind`, conversion `bundle_from_response`. |
| `bundle_loader` | privé (`mod bundle_loader`) | Façade publique : `cloud_config_bundle_loader` (avec `AuthManager` existant) et `cloud_config_bundle_loader_for_storage` (crée un `AuthManager` depuis le disque). Slot global pour la tâche de refresh. |
| `cache` | privé (`mod cache`) | `CloudConfigBundleCache`, `CacheLoadStatus`, `CloudConfigBundleCacheFile`, `CloudConfigBundleCacheSignedPayload`, `CloudConfigBundleCacheError`, fonctions HMAC `sign_cache_payload` / `verify_cache_signature`. |
| `metrics` | privé (`mod metrics`) | Fonctions `emit_fetch_attempt_metric`, `emit_fetch_final_metric`, `emit_load_metric`, `bundle_shape_tag`. |
| `service` | privé (`mod service`) | `CloudConfigBundleService<C>` : charge au démarrage, retries, auth recovery, refresh en arrière-plan. |
| `validation` | privé (`mod validation`) | `validate_bundle` : parse via `CloudConfigBundleLayers` + `compose_requirements`. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum RetryableFailureKind` | `pub(crate)` | `backend` | `BackendClientInit` ou `Request { status_code? }` — classification d'erreur retryable. |
| `enum BundleRequestError` | `pub(crate)` | `backend` | `Retryable(RetryableFailureKind)` ou `Unauthorized { status_code?, message }`. |
| `trait BundleClient` | `pub(crate)` | `backend` | `fn get_bundle(&self, auth: &CoderAuth) -> impl Future<Output = Result<CloudConfigBundle, BundleRequestError>> + Send`. |
| `struct BackendBundleClient` | `pub(crate)` | `backend` | `{ base_url: String }` — implémentation HTTP du trait `BundleClient`. |
| `struct CloudConfigBundleService<C>` | `pub(crate)` | `service` | Orchestrateur principal : `auth_manager`, `client: Arc<C>`, `cache`, `coder_home`, `timeout`. Clonable (`Arc` internes). |
| `enum CachedBundleLookup` | privé | `service` | `Hit(Option<CloudConfigBundle>)` ou `Miss`. |
| `enum UnauthorizedRecoveryAction` | privé | `service` | `RetrySameAttempt` ou `RetryNextAttempt`. |
| `struct CloudConfigBundleCache` | `pub(super)` | `cache` | `{ path: AbsolutePathBuf }` — accès au fichier cache. |
| `enum CacheLoadStatus` | `pub(super)` | `cache` | 9 variantes : `AuthIdentityIncomplete`, `CacheFileNotFound`, `CacheReadFailed(String)`, `CacheParseFailed(String)`, `CacheSignatureInvalid`, `CacheIdentityIncomplete`, `CacheIdentityMismatch`, `CacheVersionUnsupported(u32)`, `CacheExpired`, `CacheInvalidBundle`. Implémente `Display` via `thiserror`. |
| `struct CloudConfigBundleCacheError` | `pub(super)` | `cache` | Erreur unitaire d'écriture du cache. |
| `struct CloudConfigBundleCacheFile` | `pub(super)` | `cache` | `{ signed_payload, signature: String }` — fichier JSON sur disque. |
| `struct CloudConfigBundleCacheSignedPayload` | `pub(super)` | `cache` | `{ version, cached_at, expires_at, chatgpt_user_id?, account_id?, bundle }` — payload signé. |
| `type HmacSha256` | privé | `cache` | Alias `Hmac<Sha256>`. |

### 4.2 Fonctions et méthodes

**Fonctions publiques (réexportées par `lib.rs`)**

| Signature | Module | Rôle |
|-----------|--------|------|
| `fn cloud_config_bundle_loader(auth_manager, chatgpt_base_url, coder_home) -> CloudConfigBundleLoader` | `bundle_loader` | Construit le loader : spawn d'une tâche de chargement et d'une tâche de refresh (via slot global `OnceLock`). |
| `async fn cloud_config_bundle_loader_for_storage(coder_home, enable_coder_api_key_env, credentials_store_mode, chatgpt_base_url) -> CloudConfigBundleLoader` | `bundle_loader` | Crée un `AuthManager::shared` puis délègue à `cloud_config_bundle_loader`. |

**`BackendBundleClient`**

| Signature | Rôle |
|-----------|------|
| `fn new(base_url: String) -> Self` | Constructeur. |
| `async fn get_bundle(&self, auth) -> Result<CloudConfigBundle, BundleRequestError>` | Appelle `BackendClient::get_config_bundle()`, mappe les erreurs, convertit via `bundle_from_response`. |

**`bundle_from_response` (privé)**

| Signature | Rôle |
|-----------|------|
| `fn bundle_from_response(response: ConfigBundleResponse) -> CloudConfigBundle` | Extrait `enterprise_managed` des fragments config et requirements depuis la réponse backend. |

**`CloudConfigBundleService<C>`**

| Signature | Rôle |
|-----------|------|
| `fn new(auth_manager, client, coder_home, timeout) -> Self` | Initialise le service avec un cache lié au `coder_home`. |
| `async fn load_startup_bundle_with_timeout(&self) -> Result<Option<CloudConfigBundle>, CloudConfigBundleLoadError>` | Charge le bundle avec timeout global ; émet métriques et logs. |
| `async fn load_startup_bundle(&self) -> Result<…>` | Vérifie éligibilité → cache first → fetch remote avec retries. |
| `async fn load_valid_cached_bundle(&self, chatgpt_user_id?, account_id?) -> CachedBundleLookup` | Charge et valide le cache (signature + bundle). |
| `async fn fetch_remote_bundle_and_update_cache_with_retries(&self, auth, trigger) -> Result<…>` | Boucle de retry (5 max) avec gestion `Retryable` (backoff) et `Unauthorized` (recovery). |
| `async fn validate_and_cache_remote_bundle(&self, auth, trigger, attempt, bundle) -> Result<…>` | Valide + persiste dans le cache + émet la métrique finale succès. |
| `async fn retry_after_request_failure(&self, trigger, attempt, status) -> bool` | Attend `backoff(attempt)` si pas dernier essai. |
| `async fn handle_unauthorized(&self, auth, auth_recovery, …) -> Result<UnauthorizedRecoveryAction, …>` | Tente le refresh token ; distingue `Permanent` (erreur bloquante), `Transient` (retry), et absence de recovery. |
| `async fn refresh_cache_in_background(&self)` | Boucle infinie : sleep 5 min → `refresh_cache_once` avec timeout. |
| `async fn refresh_cache_once(&self) -> bool` | Vérifie éligibilité → fetch remote → mise à jour cache ; retourne `false` si non éligible (stoppe la boucle). |

**`CloudConfigBundleCache`**

| Signature | Rôle |
|-----------|------|
| `fn new(coder_home) -> Self` | Construit le chemin `cloud-config-bundle-cache.json`. |
| `fn path(&self) -> &Path` | Chemin du fichier cache. |
| `async fn load(&self, chatgpt_user_id?, account_id?) -> Result<CloudConfigBundleCacheSignedPayload, CacheLoadStatus>` | Lit, parse, vérifie la signature, version, identité et TTL. |
| `fn log_load_status(&self, status: &CacheLoadStatus)` | Log `warn` pour les erreurs, `info` pour les autres (pas de log pour `CacheFileNotFound`). |
| `async fn save(&self, chatgpt_user_id?, account_id?, bundle) -> Result<(), CloudConfigBundleCacheError>` | Signe + sérialise + écrit le fichier cache. |

**Fonctions HMAC (privées/pub(super))**

| Signature | Rôle |
|-----------|------|
| `fn cache_payload_bytes(payload) -> Option<Vec<u8>>` | Sérialise le payload pour signature. |
| `fn sign_cache_payload(bytes) -> Option<String>` | HMAC-SHA256 + base64. |
| `fn verify_cache_signature(bytes, signature) -> bool` | Vérifie contre toutes les clés de lecture (`CLOUD_CONFIG_BUNDLE_CACHE_READ_HMAC_KEYS`). |

**`validate_bundle`**

| Signature | Rôle |
|-----------|------|
| `fn validate_bundle(bundle, base_dir) -> Result<(), CloudConfigBundleLoadError>` | Parse via `CloudConfigBundleLayers` + `compose_requirements` ; retourne `InvalidBundle` si erreur. |

**Métriques**

| Signature | Rôle |
|-----------|------|
| `fn emit_fetch_attempt_metric(trigger, attempt, outcome, status_code?)` | Compteur `coder.cloud_config_bundle.fetch_attempt`. |
| `fn emit_fetch_final_metric(trigger, outcome, reason, attempt_count, status_code?, bundle?)` | Compteur `coder.cloud_config_bundle.fetch_final`. |
| `fn emit_load_metric(trigger, outcome, bundle?)` | Compteur `coder.cloud_config_bundle.load`. |
| `fn bundle_shape_tag(bundle?) -> String` | `"none"` / `"empty"` / `"enterprise_config"` / `"enterprise_requirements"` / `"enterprise_config,enterprise_requirements"`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `CLOUD_CONFIG_BUNDLE_TIMEOUT` | `pub(crate)` | `service` | `15 s` — timeout global de chargement au démarrage. |
| `CLOUD_CONFIG_BUNDLE_MAX_ATTEMPTS` | privé | `service` | `5` — nombre max de tentatives de fetch. |
| `CLOUD_CONFIG_BUNDLE_CACHE_REFRESH_INTERVAL` | privé | `service` | `5 min` — intervalle de rafraîchissement du cache. |
| `CLOUD_CONFIG_BUNDLE_LOAD_FAILED_MESSAGE` | privé | `service` | Message d'erreur terminal après épuisement des retries. |
| `CLOUD_CONFIG_BUNDLE_AUTH_RECOVERY_FAILED_MESSAGE` | privé | `service` | Message si le refresh token échoue définitivement. |
| `CLOUD_CONFIG_BUNDLE_CACHE_VERSION` | privé | `cache` | `1` — version du format de cache. |
| `CLOUD_CONFIG_BUNDLE_CACHE_FILENAME` | `pub(super)` | `cache` | `"cloud-config-bundle-cache.json"` |
| `CLOUD_CONFIG_BUNDLE_CACHE_TTL` | privé | `cache` | `30 min` — durée de vie d'une entrée cache. |
| `CLOUD_CONFIG_BUNDLE_CACHE_WRITE_HMAC_KEY` | privé | `cache` | Clé HMAC fixe (UUID embarqué) utilisée pour signer. |
| `CLOUD_CONFIG_BUNDLE_CACHE_READ_HMAC_KEYS` | privé | `cache` | Tableau de clés de lecture (actuellement = `[WRITE_KEY]`). |
| `CLOUD_CONFIG_BUNDLE_FETCH_ATTEMPT_METRIC` | privé | `metrics` | `"coder.cloud_config_bundle.fetch_attempt"` |
| `CLOUD_CONFIG_BUNDLE_FETCH_FINAL_METRIC` | privé | `metrics` | `"coder.cloud_config_bundle.fetch_final"` |
| `CLOUD_CONFIG_BUNDLE_LOAD_METRIC` | privé | `metrics` | `"coder.cloud_config_bundle.load"` |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `cloud_config_bundle_loader` | `bundle_loader::cloud_config_bundle_loader` |
| `cloud_config_bundle_loader_for_storage` | `bundle_loader::cloud_config_bundle_loader_for_storage` |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_cloud_config"]
        LIB["lib.rs\n(pub use facade)"]

        LOADER["bundle_loader.rs\ncloud_config_bundle_loader\ncloud_config_bundle_loader_for_storage\nrefresher_task_slot (OnceLock)"]

        SERVICE["service.rs\nCloudConfigBundleService\nload_startup_bundle_with_timeout\nfetch_remote_bundle_with_retries\nrefresh_cache_in_background"]

        BACKEND["backend.rs\ntrait BundleClient\nBackendBundleClient\nBundleRequestError\nbundle_from_response"]

        CACHE["cache.rs\nCloudConfigBundleCache\nCacheLoadStatus\nCloudConfigBundleCacheFile\nsign_cache_payload\nverify_cache_signature"]

        METRICS["metrics.rs\nemit_fetch_attempt_metric\nemit_fetch_final_metric\nemit_load_metric"]

        VALID["validation.rs\nvalidate_bundle"]
    end

    LIB --> LOADER
    LOADER --> SERVICE
    SERVICE --> BACKEND
    SERVICE --> CACHE
    SERVICE --> METRICS
    SERVICE --> VALID

    crate -.->|"get_config_bundle"| BC["coder-backend-client"]
    crate -.->|"CloudConfigBundle\nCloudConfigBundleLoader\ncompose_requirements"| CFG["coder-config"]
    crate -.->|"backoff()"| CCORE["coder-core"]
    crate -.->|"AuthManager · CoderAuth\nUnauthorizedRecovery"| LOGIN["coder-login"]
    crate -.->|"global() metrics\nstart_global_timer"| COTEL["coder-otel"]
    crate -.->|"PlanType"| PROTO["coder-protocol"]
    crate -.->|"HMAC-SHA256"| HMAC["hmac + sha2"]
    crate -.->|"TTL · timestamps"| CHRONO["chrono"]
    crate -.->|"signature Base64"| B64["base64"]
```

---

## 6. Diagramme de flux (chargement au démarrage)

```mermaid
flowchart TD
    A["cloud_config_bundle_loader(auth_manager, url, home)"] --> B["CloudConfigBundleService::new()"]
    B --> C["tokio::spawn(load_startup_bundle_with_timeout)"]
    B --> D["tokio::spawn(refresh_cache_in_background)\n→ refresher_task_slot"]

    C --> E["timeout(15s, load_startup_bundle())"]
    E --> F{"auth disponible\net éligible ?"}
    F -->|"non"| G["→ Ok(None)"]
    F -->|"oui"| H["load_valid_cached_bundle(identity)"]
    H -->|"Hit (valide)"| I["→ Ok(Some(bundle))"]
    H -->|"Miss"| J["fetch_remote_bundle_with_retries(auth, 'startup')"]

    J --> K{"client.get_bundle(auth)"}
    K -->|"Ok(bundle)"| L["validate_bundle()"]
    L -->|"Err"| M["→ Err(InvalidBundle)"]
    L -->|"Ok"| N["cache.save()"]
    N --> O["→ Ok(Some(bundle))"]
    K -->|"Retryable"| P{"attempt < 5 ?"}
    P -->|"oui"| Q["sleep(backoff(attempt))"]
    Q --> K
    P -->|"non"| R["→ Err(RequestFailed)"]
    K -->|"Unauthorized"| S{"auth_recovery.has_next() ?"}
    S -->|"oui"| T["auth_recovery.next()"]
    T -->|"Ok"| U["refresh auth"]
    U --> K
    T -->|"Permanent(err)"| V["→ Err(Auth)"]
    T -->|"Transient"| W["sleep + retry"]
    W --> K
    S -->|"non"| X["→ Err(Auth)"]
```

---

## 7. Diagramme de séquence (validation et mise en cache d'un bundle)

```mermaid
sequenceDiagram
    participant Service as "CloudConfigBundleService"
    participant Client as "BackendBundleClient"
    participant Backend as "API backend Coder"
    participant Cache as "CloudConfigBundleCache"
    participant Valid as "validate_bundle"

    Service->>Client: get_bundle(auth)
    Client->>Backend: GET /config-bundle (Bearer token)
    Backend-->>Client: ConfigBundleResponse\n{ config_toml, requirements_toml }
    Client->>Client: bundle_from_response()\nextrait enterprise_managed
    Client-->>Service: Ok(CloudConfigBundle)

    Service->>Valid: validate_bundle(bundle, coder_home)
    Valid->>Valid: CloudConfigBundleLayers::from_bundle()
    Valid->>Valid: compose_requirements(enterprise_managed_requirements)
    Valid-->>Service: Ok(())

    Service->>Cache: save(chatgpt_user_id, account_id, bundle)
    Cache->>Cache: calcul expires_at (now + 30min)
    Cache->>Cache: serde_json::to_vec(signed_payload) → payload_bytes
    Cache->>Cache: HMAC-SHA256(payload_bytes) → base64 signature
    Cache->>Cache: fs::write(cloud-config-bundle-cache.json)
    Cache-->>Service: Ok(())

    Service-->>Service: emit_fetch_final_metric("startup","success","none",...)
    Service-->>Service: Ok(Some(bundle))
```

---

## 8. Points d'attention

- **Clé HMAC statique** : `CLOUD_CONFIG_BUNDLE_CACHE_WRITE_HMAC_KEY` est une
  constante `&[u8]` embarquée dans le binaire. La sécurité du mécanisme repose
  sur l'intégrité du binaire, pas sur la confidentialité de la clé. Le tableau
  `CLOUD_CONFIG_BUNDLE_CACHE_READ_HMAC_KEYS` permet une rotation de clé sans
  casser les caches existants (lecture multi-clés, écriture sur la clé courante).

- **`refresher_task_slot` global** : `OnceLock<Mutex<Option<JoinHandle<()>>>>` —
  la tâche de refresh est globale (une seule par processus). Si
  `cloud_config_bundle_loader` est appelé plusieurs fois (tests, re-init), la
  tâche précédente est `abort()`ée. C'est une concession à la simplicité mais
  peut causer des surprises dans les tests d'intégration.

- **Éligibilité plan** : seuls `PlanType::Business`, `PlanType::BusinessPlus`
  (via `is_business_like()`), `PlanType::Enterprise` et `PlanType::Edu` sont
  éligibles. `uses_coder_backend()` filtre aussi les backends non-Coder
  (installations self-hosted). Un utilisateur sans plan ou sur plan gratuit
  obtient `Ok(None)` silencieusement.

- **Bundle vide = `None`** : `optional_bundle(bundle)` retourne `None` si le
  bundle est vide (`bundle.is_empty()`). Cela évite d'injecter un bundle nul
  dans `coder-config` et traite le cas d'un backend qui répond avec succès mais
  sans aucun fragment configuré.

- **Timeout de 15 s au démarrage** : si le backend est lent ou inaccessible,
  le démarrage de l'app attend jusqu'à 15 s. C'est délibéré pour garantir que
  les politiques d'entreprise sont appliquées avant la première session. Un
  timeout est logué en erreur et retourné comme `CloudConfigBundleLoadErrorCode::Timeout`.

- **Pas de cache sur identité incomplète** : si `chatgpt_user_id` ou `account_id`
  est `None` (auth partielle), le cache n'est ni lu ni écrit. La récupération
  distante est toujours tentée.

- **Fragilité de `compose_requirements` en validation** : `validate_bundle`
  appelle `compose_requirements` sur les requirements enterprise uniquement. Une
  erreur de composition (conflit, syntaxe TOML invalide) bloque le bundle entier.
  Les fragments config enterprise ne sont pas validés de la même façon (seule la
  parse via `CloudConfigBundleLayers` est vérifiée).
