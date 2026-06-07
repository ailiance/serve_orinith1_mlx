# coder-lmstudio

> Client pour un serveur LM Studio local : vérification de disponibilité,
> téléchargement de modèles via la CLI `lms`, chargement en mémoire et
> préparation de l'environnement OSS.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-lmstudio` est le pendant LM Studio de `coder-ollama`. Elle gère
l'intégration avec un serveur LM Studio local pour le mode open-source
(`--oss`). Elle :

- Vérifie qu'un serveur LM Studio est accessible (probe HTTP sur `/models`).
- Liste les modèles disponibles localement (`GET /models` → tableau `data`).
- Télécharge un modèle absent via la commande système `lms get --yes <model>`
  (localisée dans `$PATH` ou `~/.lmstudio/bin/lms`).
- Charge un modèle en mémoire via un appel `POST /responses` avec `max_output_tokens=1`.
- Expose `ensure_oss_ready` : prépare l'environnement complet et lance le
  chargement du modèle en tâche Tokio background.

**Ce que la crate ne fait pas** : elle n'implémente pas d'API d'inférence, ne
surveille pas l'état du modèle après chargement, et ne gère pas la progression
du téléchargement (la sortie est héritée de `lms`).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-core` — `Config`, `model_providers`,
    `spawn::AILIANCE_CODER_SANDBOX_NETWORK_DISABLED_ENV_VAR`
  - `coder-model-provider-info` — `LMSTUDIO_OSS_PROVIDER_ID`
- **Dépendances externes notables** :
  - `reqwest` (0.12, json + stream) — client HTTP
  - `serde_json` — parsing JSON des réponses
  - `tokio` (rt) — spawn background pour `load_model`
  - `tracing` (log)
  - `which` (8.0) — recherche de `lms` dans `$PATH`
  - `wiremock` (dev) — serveur HTTP mock pour les tests
- **Note** : le `Cargo.toml` de cette crate utilise des **versions explicites**
  (non issues du workspace) pour `reqwest`, `serde_json`, `tokio`, `tracing`,
  `which` et `wiremock`. C'est une divergence par rapport aux autres crates de
  couche 15 qui utilisent `workspace = true`.
- **Crates dépendantes** (signalées par les instructions) : `coder-utils-oss`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare `mod client` ; réexporte `LMStudioClient` ; expose `DEFAULT_OSS_MODEL` et `ensure_oss_ready`. |
| `client` | privé | `LMStudioClient` : `try_from_provider`, `check_server`, `load_model`, `fetch_models`, `find_lms`, `find_lms_with_home_dir`, `download_model`. Tests. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct LMStudioClient` | **pub** | `client` | Client HTTP pour LM Studio : `client: reqwest::Client`, `base_url: String`. Clone. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `ensure_oss_ready(config: &Config) -> io::Result<()>` | **pub** | `lib.rs` | Vérifie le serveur, liste les modèles, télécharge si absent, lance le chargement en background. |
| `LMStudioClient::try_from_provider(config: &Config) -> io::Result<Self>` | **pub** | `client` | Cherche `LMSTUDIO_OSS_PROVIDER_ID`, extrait `base_url`, construit et sonde le client. |
| `LMStudioClient::check_server(&self) -> io::Result<()>` | privé | `client` | GET `/models` ; retourne `Ok` si 2xx. |
| `LMStudioClient::load_model(&self, model: &str) -> io::Result<()>` | **pub** | `client` | POST `/responses` `{model, input:"", max_output_tokens:1}` pour charger en mémoire. |
| `LMStudioClient::fetch_models(&self) -> io::Result<Vec<String>>` | **pub** | `client` | GET `/models` → `data[].id`. |
| `LMStudioClient::find_lms() -> io::Result<String>` | privé | `client` | Cherche `lms` dans `$PATH` puis dans `~/.lmstudio/bin/lms` (platform-specific). |
| `LMStudioClient::find_lms_with_home_dir(home_dir: Option<&str>) -> io::Result<String>` | privé | `client` | Comme `find_lms` mais avec répertoire home injecté (testabilité). |
| `LMStudioClient::download_model(&self, model: &str) -> io::Result<()>` | **pub** | `client` | `lms get --yes <model>` (stdout hérité, stderr null). |
| `LMStudioClient::from_host_root(host_root: impl Into<String>) -> Self` | privé (`#[cfg(test)]`) | `client` | Constructeur test sans probe. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DEFAULT_OSS_MODEL` | **pub** `const &str` | `lib.rs` | `"openai/gpt-oss-20b"` — modèle OSS par défaut (format LM Studio). |
| `LMSTUDIO_CONNECTION_ERROR` | privé `const &str` | `client` | Message d'erreur avec instructions d'installation et de démarrage du serveur. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `LMStudioClient` | `client::LMStudioClient` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_lmstudio"]
        LIB["lib.rs (racine)\nDEFAULT_OSS_MODEL\nensure_oss_ready\npub use LMStudioClient"]
        CLI["mod client (privé)\nLMStudioClient\ntry_from_provider\ncheck_server\nload_model\nfetch_models\nfind_lms\ndownload_model"]
    end

    LIB --> CLI

    LIB -.->|"Config"| CCORE["coder-core"]
    CLI -.->|"LMSTUDIO_OSS_PROVIDER_ID"| CMPINFO["coder-model-provider-info"]
    CLI -.->|"reqwest"| REQWEST["reqwest 0.12"]
    CLI -.->|"which::which"| WHICH["which 8.0"]
    CLI -.->|"tokio::spawn (background)"| TOKIO["tokio"]
    CLI -.->|"lms CLI (process)"| LMS["lms (binaire système)"]
```

## 6. Diagramme de flux (ensure_oss_ready)

```mermaid
flowchart TD
    A["ensure_oss_ready(config)"] --> B["résoudre model\n(config.model ou DEFAULT_OSS_MODEL)"]
    B --> C["LMStudioClient::try_from_provider(config)"]
    C --> D["GET /models (check_server)"]
    D --> E{"serveur accessible ?"}
    E -->|non| ERR1["Err LMSTUDIO_CONNECTION_ERROR"]
    E -->|oui| F["fetch_models()"]
    F --> G{"modèle présent ?"}
    G -->|non| H["download_model(model)\nlms get --yes model"]
    H --> I{"succès ?"}
    I -->|non| ERR2["Err 'Model download failed'"]
    I -->|oui| J
    G -->|oui| J["tokio::spawn {\nclient.load_model(model)\n}"]
    J --> K["POST /responses\n{model, input:'', max_output_tokens:1}"]
    K --> L{"load OK ?"}
    L -->|non| WARN["tracing::warn\n(non fatal, background)"]
    L -->|oui| LOG["tracing::info 'loaded'"]
    J --> RETURN["return Ok(())\n(sans attendre le spawn)"]
```

## 7. Diagramme de séquence (téléchargement et chargement du modèle)

```mermaid
sequenceDiagram
    participant APP as "Caller (main --oss)"
    participant LIB as "ensure_oss_ready"
    participant CLI as "LMStudioClient"
    participant SRV as "Serveur LM Studio"
    participant LMS as "lms (CLI système)"

    APP->>LIB: ensure_oss_ready(config)
    LIB->>CLI: try_from_provider(config)
    CLI->>SRV: GET /models
    SRV-->>CLI: 200 OK
    CLI-->>LIB: Ok(LMStudioClient)
    LIB->>CLI: fetch_models()
    CLI->>SRV: GET /models
    SRV-->>CLI: {"data":[...]}
    CLI-->>LIB: Vec<String>
    alt modèle absent
        LIB->>CLI: download_model(model)
        CLI->>LMS: lms get --yes model\n(stdout hérité)
        LMS-->>CLI: exit 0
        CLI-->>LIB: Ok(())
    end
    LIB->>LIB: tokio::spawn(load_model)
    Note over LIB,SRV: chargement asynchrone en background
    LIB-->>APP: Ok(()) [immédiat]
    LIB->>CLI: load_model(model) [background]
    CLI->>SRV: POST /responses {model, input:"", max_output_tokens:1}
    SRV-->>CLI: 200 OK
    CLI->>CLI: tracing::info "loaded"
```

## 8. Points d'attention

- **Dépendances hors workspace** : `coder-lmstudio` référence ses dépendances
  directement (`path = "../core"`, versions fixées), contrairement aux autres
  crates de couche 15 qui utilisent `workspace = true`. Dette technique à
  harmoniser.
- **Chargement background non attendu** : `load_model` est lancé dans un
  `tokio::spawn` ; les erreurs sont tracées en `warn` mais silencieusement
  ignorées. Si le modèle n'est pas chargé à temps pour la première requête,
  l'erreur remonte au niveau de l'inférence.
- **`find_lms` recherche dans `$HOME/.lmstudio/bin/lms`** : chemin de
  l'installation par défaut de LM Studio. Si l'utilisateur a installé LM Studio
  ailleurs, la détection échoue. Il n'y a pas de variable d'environnement
  configurable.
- **`download_model` via processus système** : `stderr` est redirigé vers
  `/dev/null` (`Stdio::null()`), ce qui masque les erreurs de téléchargement de
  `lms`. Seul le code de retour est vérifié.
- **Pas de streaming de progression** : contrairement à `coder-ollama` qui
  affiche une progression en temps réel, `coder-lmstudio` lance simplement
  `lms` avec la sortie héritée — la progression s'affiche directement dans le
  terminal sans agrégation.
- **`#[allow(clippy::expect_used, clippy::unwrap_used)]`** dans le module de
  tests : dérogation locale aux règles de sécurité pour simplifier les tests.
- **Format du modèle différent** : `"openai/gpt-oss-20b"` (format LM Studio)
  vs `"gpt-oss:20b"` (format Ollama). Les deux crates utilisent le même modèle
  sous-jacent mais avec des identifiants distincts.
- **Pas de `ensure_responses_supported`** : contrairement à `coder-ollama`,
  cette crate ne vérifie pas la version du serveur LM Studio. La compatibilité
  est supposée acquise.
