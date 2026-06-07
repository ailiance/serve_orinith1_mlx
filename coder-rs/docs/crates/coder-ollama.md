# coder-ollama

> Client pour un serveur Ollama local : découverte et pull de modèles avec
> progression, vérification de la version minimale requise pour la Responses API,
> et préparation de l'environnement OSS.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-ollama` gère l'intégration avec un serveur Ollama local pour le mode
open-source (flag `--oss`). Elle :

- Détecte si un serveur Ollama est accessible (probe HTTP sur `/api/tags` ou
  `/v1/models` selon le mode de compatibilité OpenAI).
- Liste les modèles disponibles localement (`/api/tags`).
- Interroge la version du serveur (`/api/version`) et valide qu'elle supporte
  la Responses API (minimum 0.13.4).
- Déclenche un pull de modèle avec streaming NDJSON et notifie la progression
  via le trait `PullProgressReporter` (implémentations `CliProgressReporter` et
  `TuiProgressReporter`).
- Expose deux fonctions de haut niveau : `ensure_oss_ready` (préparation
  complète) et `ensure_responses_supported` (vérification de version seule).

**Ce que la crate ne fait pas** : elle n'implémente pas d'API d'inférence
(pas de requêtes de complétion), ne persiste pas d'état et ne gère pas
l'installation d'Ollama.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-core` — `Config`, `model_providers`, `spawn::AILIANCE_CODER_SANDBOX_NETWORK_DISABLED_ENV_VAR`
  - `coder-model-provider-info` — `ModelProviderInfo`, `OLLAMA_OSS_PROVIDER_ID`,
    `WireApi` (test), `create_oss_provider_with_base_url` (test)
- **Dépendances externes notables** :
  - `async-stream` — macro `stream!` pour le streaming de pull
  - `bytes` / `BytesMut` — buffer de bytes pour le parsing NDJSON
  - `futures` — `StreamExt`, `BoxStream`
  - `reqwest` (json + stream) — client HTTP
  - `semver` — parsing et comparaison de version Ollama
  - `serde_json` — parsing JSON des réponses
  - `tokio` (io-std, macros, process, rt-multi-thread, signal)
  - `tracing` (log)
  - `wiremock` — serveur HTTP mock pour les tests
  - `assert_matches` / `pretty_assertions` (dev)
- **Crates dépendantes** (signalées par les instructions) : `coder-utils-oss`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade : réexporte `OllamaClient`, `CliProgressReporter`, `PullEvent`, `PullProgressReporter`, `TuiProgressReporter`. Fonctions `ensure_oss_ready`, `ensure_responses_supported`, `min_responses_version`, `supports_responses`. Tests unitaires de version. |
| `client` | privé | `OllamaClient` : probe serveur, liste modèles, version, pull streaming, pull avec reporter. |
| `parser` | privé | `pull_events_from_value` : décode un objet JSON de pull en `Vec<PullEvent>`. Tests unitaires. |
| `pull` | privé | `PullEvent`, `PullProgressReporter`, `CliProgressReporter`, `TuiProgressReporter`. |
| `url` | privé | `is_openai_compatible_base_url`, `base_url_to_host_root`. Tests unitaires. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct OllamaClient` | **pub** | `client` | Client HTTP pour Ollama : `client: reqwest::Client`, `host_root: String`, `uses_openai_compat: bool`. |
| `enum PullEvent` | **pub** | `pull` | Événements de pull : `Status(String)`, `ChunkProgress { digest, total, completed }`, `Success`, `Error(String)`. |
| `trait PullProgressReporter` | **pub** | `pull` | Observateur de progression : `on_event(&mut self, event: &PullEvent) -> io::Result<()>`. |
| `struct CliProgressReporter` | **pub** | `pull` | Reporter CLI inline sur stderr : suivi de progression multi-digest avec vitesse MB/s. |
| `impl Default for CliProgressReporter` | **pub** | `pull` | Délègue à `new()`. |
| `struct TuiProgressReporter(CliProgressReporter)` | **pub** | `pull` | Tuple-struct déléguant au reporter CLI (placeholder TUI). |
| `impl Default for TuiProgressReporter` | **pub** | `pull` | Délègue via `Default` de `CliProgressReporter`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `ensure_oss_ready(config: &Config) -> io::Result<()>` | **pub** | `lib.rs` | Vérifie le serveur, liste les modèles, pull si absent. |
| `ensure_responses_supported(provider: &ModelProviderInfo) -> io::Result<()>` | **pub** | `lib.rs` | Vérifie la version Ollama (≥ 0.13.4 ou `0.0.0`). |
| `min_responses_version() -> Version` | privé | `lib.rs` | `Version::new(0, 13, 4)`. |
| `supports_responses(version: &Version) -> bool` | privé | `lib.rs` | `version == 0.0.0 || version >= 0.13.4`. |
| `OllamaClient::try_from_oss_provider(config: &Config) -> io::Result<Self>` | **pub** | `client` | Cherche `OLLAMA_OSS_PROVIDER_ID` dans la config, délègue à `try_from_provider`. |
| `OllamaClient::try_from_provider(provider: &ModelProviderInfo) -> io::Result<Self>` | `pub(crate)` | `client` | Construit le client depuis `base_url`, sonde le serveur. |
| `OllamaClient::try_from_provider_with_base_url(base_url: &str) -> io::Result<Self>` | privé (`#[cfg(test)]`) | `client` | Constructeur test. |
| `OllamaClient::probe_server(&self) -> io::Result<()>` | privé | `client` | GET `/api/tags` (natif) ou `/v1/models` (compat OpenAI). |
| `OllamaClient::fetch_models(&self) -> io::Result<Vec<String>>` | **pub** | `client` | GET `/api/tags`, extrait les noms. |
| `OllamaClient::fetch_version(&self) -> io::Result<Option<Version>>` | **pub** | `client` | GET `/api/version`, parse la version semver (tolère `v` en préfixe). |
| `OllamaClient::pull_model_stream(&self, model: &str) -> io::Result<BoxStream<'static, PullEvent>>` | **pub** | `client` | POST `/api/pull` + streaming NDJSON → `BoxStream<PullEvent>`. |
| `OllamaClient::pull_with_reporter(&self, model: &str, reporter: &mut dyn PullProgressReporter) -> io::Result<()>` | **pub** | `client` | Pull complet avec boucle d'événements et délégation au reporter. |
| `OllamaClient::from_host_root(host_root: impl Into<String>) -> Self` | privé (`#[cfg(test)]`) | `client` | Constructeur test sans probe. |
| `CliProgressReporter::new() -> Self` | **pub** | `pull` | Constructeur. |
| `pull_events_from_value(value: &JsonValue) -> Vec<PullEvent>` | `pub(crate)` | `parser` | Décode `status`, `digest`, `total`, `completed` depuis un objet JSON de pull. |
| `is_openai_compatible_base_url(base_url: &str) -> bool` | `pub(crate)` | `url` | Détecte si `base_url` se termine par `/v1`. |
| `base_url_to_host_root(base_url: &str) -> String` | **pub** | `url` | Retire `/v1` terminal pour obtenir la racine native Ollama. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DEFAULT_OSS_MODEL` | **pub** `const &str` | `lib.rs` | `"gpt-oss:20b"` — modèle OSS par défaut. |
| `OLLAMA_CONNECTION_ERROR` | privé `const &str` | `client` | Message d'erreur de connexion avec instructions d'installation. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `OllamaClient` | `client::OllamaClient` |
| `CliProgressReporter` | `pull::CliProgressReporter` |
| `PullEvent` | `pull::PullEvent` |
| `PullProgressReporter` | `pull::PullProgressReporter` |
| `TuiProgressReporter` | `pull::TuiProgressReporter` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_ollama"]
        LIB["lib.rs (racine)\nensure_oss_ready\nensure_responses_supported\nDEFAULT_OSS_MODEL\npub use"]
        CLI["mod client (privé)\nOllamaClient\ntry_from_oss_provider\ntry_from_provider\nfetch_models / fetch_version\npull_model_stream\npull_with_reporter"]
        PULL["mod pull (privé)\nPullEvent\nPullProgressReporter (trait)\nCliProgressReporter\nTuiProgressReporter"]
        PARSER["mod parser (privé)\npull_events_from_value"]
        URL["mod url (privé)\nis_openai_compatible_base_url\nbase_url_to_host_root"]
    end

    LIB --> CLI
    LIB --> PULL
    CLI --> PULL
    CLI --> PARSER
    CLI --> URL

    LIB -.->|"Config\nmodel_providers"| CCORE["coder-core"]
    LIB -.->|"ModelProviderInfo"| CMPINFO["coder-model-provider-info"]
    CLI -.->|"reqwest"| REQWEST["reqwest"]
    CLI -.->|"semver::Version"| SEMVER["semver"]
    CLI -.->|"async-stream\nfutures\nbytes"| ASYNC["async-stream\nfutures\nbytes"]
```

## 6. Diagramme de flux (pull d'un modèle avec reporter)

```mermaid
flowchart TD
    A["pull_with_reporter(model, reporter)"] --> B["reporter.on_event(Status 'Pulling model...')"]
    B --> C["pull_model_stream(model)\nPOST /api/pull stream=true"]
    C --> D{"HTTP OK ?"}
    D -->|non| ERHTTP["Err 'failed to start pull: HTTP N'"]
    D -->|oui| E["Boucle bytes_stream"]
    E --> F["BytesMut: accumuler chunks"]
    F --> G["Découper sur '\\n'\n→ lignes NDJSON"]
    G --> H["serde_json::from_str → JsonValue"]
    H --> I["pull_events_from_value(value)\n→ Vec PullEvent"]
    I --> J["yield chaque PullEvent"]
    J --> K{"type d'événement ?"}
    K -->|"Status 'success'"| L["yield Success, return"]
    K -->|"error field"| M["yield Error(msg), return"]
    K -->|"total/completed"| N["yield ChunkProgress"]
    N --> E
    J --> O["reporter.on_event(event)"]
    O --> P{"PullEvent ?"}
    P -->|"Success"| FINISH["return Ok(())"]
    P -->|"Error(err)"| ERRERR["return Err 'Pull failed: err'"]
    P -->|"ChunkProgress / Status"| E
    E --> ENDSTR["stream fermé sans success\nErr 'ended unexpectedly'"]
```

## 7. Diagramme de séquence (ensure_oss_ready)

```mermaid
sequenceDiagram
    participant APP as "Caller (main --oss)"
    participant LIB as "ensure_oss_ready(config)"
    participant CLI as "OllamaClient"
    participant SRV as "Serveur Ollama local"
    participant REP as "CliProgressReporter"

    APP->>LIB: ensure_oss_ready(config)
    LIB->>LIB: résoudre model depuis config\n(ou DEFAULT_OSS_MODEL)
    LIB->>CLI: OllamaClient::try_from_oss_provider(config)
    CLI->>SRV: GET /api/tags (ou /v1/models)
    SRV-->>CLI: 200 OK
    CLI-->>LIB: Ok(OllamaClient)
    LIB->>CLI: fetch_models()
    CLI->>SRV: GET /api/tags
    SRV-->>CLI: {models: [...]}
    CLI-->>LIB: Vec<String>
    alt modèle absent
        LIB->>REP: new CliProgressReporter
        LIB->>CLI: pull_with_reporter(model, reporter)
        CLI->>SRV: POST /api/pull {stream:true}
        loop événements NDJSON
            SRV-->>CLI: {status, digest, total, completed}
            CLI->>REP: on_event(ChunkProgress / Status)
            REP->>REP: afficher progression stderr
        end
        SRV-->>CLI: {status:"success"}
        CLI->>REP: on_event(Success)
        REP->>REP: écrire newline stderr
        CLI-->>LIB: Ok(())
    end
    LIB-->>APP: Ok(())
```

## 8. Points d'attention

- **`#[expect(clippy::expect_used)]`** dans `try_from_provider` : le `expect`
  sur `base_url` est justifié car un provider OSS sans `base_url` est une
  erreur de configuration au moment de la compilation.
- **Version `0.0.0` traitée comme supportée** : la version de développement est
  acceptée sans contrainte pour faciliter les tests avec des builds non versionnés.
- **Probe dual-mode** : `probe_server` utilise `/api/tags` pour le mode natif
  Ollama et `/v1/models` pour le mode compatible OpenAI. La détection est basée
  sur le suffixe `/v1` de la `base_url`.
- **Ollama retourne HTTP 200 même en cas d'erreur de pull** : la crate vérifie
  l'événement `error` dans le stream NDJSON plutôt que le statut HTTP (comportement
  documenté par un commentaire dans `pull_with_reporter`).
- **`TuiProgressReporter` délègue au CLI** : c'est un placeholder. L'intégration
  TUI dédiée n'est pas encore implémentée.
- **Tests réseau conditionnels** : les tests de `client` vérifient la variable
  d'environnement `AILIANCE_CODER_SANDBOX_NETWORK_DISABLED_ENV_VAR` et se sautent
  automatiquement dans les sandbox sans réseau.
- **`wiremock` en dépendance de production** (pas seulement dev) : présent dans
  `[dependencies]`, ce qui alourdit légèrement le binaire final mais permet de
  l'utiliser dans les tests intégrés.
- **`DEFAULT_OSS_MODEL = "gpt-oss:20b"`** : le nom est spécifique au format
  Ollama. `coder-lmstudio` utilise un format différent (`"openai/gpt-oss-20b"`).
