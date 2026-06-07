# coder-feedback

> Collecte de logs en anneau, structuration de métadonnées de tags, diagnostics
> de connectivité et envoi vers Sentry pour les rapports de feedback utilisateur.

| | |
|---|---|
| **Couche** | 10 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-feedback` fournit toute l'infrastructure nécessaire pour qu'une session
coder puisse **capturer**, **enrichir** et **envoyer** un rapport de feedback :

- Un **tampon anneau** (`RingBuffer`, 4 MiB par défaut) qui reçoit le flux de
  logs `tracing` complet (niveau TRACE) via un `MakeWriter` compatible
  `tracing_subscriber`.
- Une **couche de métadonnées** (`FeedbackMetadataLayer`) qui extrait les
  événements `tracing` ciblés (`target = "feedback_tags"`) et les stocke comme
  paires clé-valeur dans un `BTreeMap`.
- Des **diagnostics de connectivité** (`FeedbackDiagnostics`) détectant les
  variables d'environnement proxy susceptibles d'affecter les appels réseau.
- Un **snapshot** (`FeedbackSnapshot`) gelant l'état au moment de l'upload,
  avec gestion des pièces jointes (logs, rapport doctor, diagnostics, fichiers
  arbitraires).
- L'**envoi vers Sentry** via l'API `sentry::Client` (enveloppes structurées
  avec événements et pièces jointes).
- Des helpers pour émettre des **tags de requête auth** (`FeedbackRequestTags`)
  sous forme d'événements `tracing`.

**Ce que la crate ne fait PAS** : elle ne décide pas quand envoyer le feedback
(c'est la responsabilité du host), ne filtre pas les données sensibles dans les
logs, et ne gère pas le consentement utilisateur (délégué à l'appelant).

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-login` — `AuthEnvTelemetry` pour les tags d'environnement d'auth.
  - `coder-protocol` — `ThreadId`, `SessionSource`.
- **Dépendances externes notables** :
  - `sentry 0.46` — client Sentry (enveloppes, pièces jointes, DSN codé en dur).
  - `tracing` — émission d'événements et visiteurs de champs.
  - `tracing-subscriber` — couches `fmt` et `Targets`, trait `MakeWriter`.
  - `anyhow` — propagation d'erreurs pour `upload_feedback`.
  - `pretty_assertions` (dev).
- **Crates dépendantes** : `coder-app-server`, `coder-app-server-client`,
  `coder-core`, `coder-exec`, `coder-model-provider`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Tout le code principal : `CoderFeedback`, `FeedbackSnapshot`, `RingBuffer`, `FeedbackMetadataLayer`, helpers `emit_feedback_request_tags*`. |
| `feedback_diagnostics` | `pub(crate)` (accessible via `pub use`) | `FeedbackDiagnostics`, `FeedbackDiagnostic`, collecte des variables proxy. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct FeedbackRequestTags<'a>` | **pub** | racine | Champs de tags de requête auth à émettre via `tracing`. 14 champs `Option<…>`. |
| `struct FeedbackRequestSnapshot<'a>` | privé | racine | Version normalisée (sans `Option`) de `FeedbackRequestTags`, utilisée pour l'émission. |
| `impl<'a> FeedbackRequestSnapshot<'a>` | privé | racine | `from_tags(tags) -> Self`. |
| `struct CoderFeedback` | **pub** | racine | Handle clonable sur un `Arc<FeedbackInner>`. |
| `impl Default for CoderFeedback` | **pub** | racine | Délègue à `new()`. |
| `impl CoderFeedback` | **pub** | racine | `new`, `with_capacity` (pub crate), `make_writer`, `logger_layer`, `metadata_layer`, `snapshot`. |
| `struct FeedbackInner` | privé | racine | Noyau partagé : `ring: Mutex<RingBuffer>`, `tags: Mutex<BTreeMap<String,String>>`. |
| `impl FeedbackInner` | privé | racine | `new(max_bytes)`. |
| `struct FeedbackMakeWriter` | **pub** | racine | `Arc<FeedbackInner>` ; impl `MakeWriter<'a>` retournant `FeedbackWriter`. |
| `impl<'a> MakeWriter<'a> for FeedbackMakeWriter` | **pub** | racine | `make_writer() -> FeedbackWriter`. |
| `struct FeedbackWriter` | **pub** | racine | `Arc<FeedbackInner>` ; impl `std::io::Write`. |
| `impl Write for FeedbackWriter` | **pub** | racine | `write` → `ring.push_bytes` ; `flush` → no-op. |
| `struct RingBuffer` | privé | racine | `max: usize`, `buf: VecDeque<u8>`. |
| `impl RingBuffer` | privé | racine | `new`, `len`, `push_bytes`, `snapshot_bytes`. |
| `struct FeedbackSnapshot` | **pub** | racine | Gel d'un instant : `bytes`, `tags`, `feedback_diagnostics`, `thread_id` (pub). |
| `impl FeedbackSnapshot` | **pub** | racine | `as_bytes` (pub crate), `feedback_diagnostics`, `with_feedback_diagnostics`, `feedback_diagnostics_attachment_text`, `save_to_temp_file`, `upload_feedback`. |
| `struct FeedbackAttachmentPath` | **pub** | racine | Chemin vers une pièce jointe fichier : `path: PathBuf`, `attachment_filename_override: Option<String>`. |
| `struct FeedbackAttachment` | **pub** | racine | Pièce jointe en mémoire : `filename`, `content_type`, `buffer: Vec<u8>`. |
| `struct FeedbackUploadOptions<'a>` | **pub** | racine | Paramètres d'un upload Sentry : `classification`, `reason`, `tags`, `include_logs`, `extra_attachments`, `extra_attachment_paths`, `session_source`, `logs_override`. |
| `struct FeedbackMetadataLayer` | privé | racine | Couche `tracing_subscriber` qui extrait les tags. Champ `inner: Arc<FeedbackInner>`. |
| `impl<S> Layer<S> for FeedbackMetadataLayer` | privé | racine | `on_event` : filtre par target, visite les champs, insère dans `tags` (max 64). |
| `struct FeedbackTagsVisitor` | privé | racine | `tags: BTreeMap<String,String>` ; impl `tracing::field::Visit`. |
| `impl Visit for FeedbackTagsVisitor` | privé | racine | `record_i64`, `record_u64`, `record_bool`, `record_f64`, `record_str`, `record_debug`. |
| `struct FeedbackDiagnostics` | **pub** | `feedback_diagnostics` | `diagnostics: Vec<FeedbackDiagnostic>`. |
| `impl FeedbackDiagnostics` | **pub** | `feedback_diagnostics` | `new`, `collect_from_env`, `collect_from_pairs` (privé), `is_empty`, `diagnostics`, `attachment_text`. |
| `struct FeedbackDiagnostic` | **pub** | `feedback_diagnostics` | `headline: String`, `details: Vec<String>`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `emit_feedback_request_tags(tags: &FeedbackRequestTags<'_>)` | **pub** | racine | Émet un événement `tracing::info!` ciblé `"feedback_tags"` avec tous les champs auth. |
| `emit_feedback_request_tags_with_auth_env(tags, auth_env)` | **pub** | racine | Idem + champs `AuthEnvTelemetry` (présence des variables d'env). |
| `CoderFeedback::new() -> Self` | **pub** | racine | Crée avec capacité par défaut (4 MiB). |
| `CoderFeedback::with_capacity(max_bytes) -> Self` | `pub(crate)` | racine | Capacité configurable (utilisé dans les tests). |
| `CoderFeedback::make_writer(&self) -> FeedbackMakeWriter` | **pub** | racine | Crée un writer partagé vers l'anneau. |
| `CoderFeedback::logger_layer<S>(&self) -> impl Layer<S>` | **pub** | racine | Couche `tracing_subscriber::fmt` capturant tout (TRACE), sans ANSI, avec timestamp système. |
| `CoderFeedback::metadata_layer<S>(&self) -> impl Layer<S>` | **pub** | racine | Couche collectant les événements `"feedback_tags"`. |
| `CoderFeedback::snapshot(&self, session_id: Option<ThreadId>) -> FeedbackSnapshot` | **pub** | racine | Prend un instantané thread-safe des bytes et des tags. |
| `FeedbackSnapshot::save_to_temp_file(&self) -> io::Result<PathBuf>` | **pub** | racine | Écrit les bytes dans `<tempdir>/coder-feedback-<thread_id>.log`. |
| `FeedbackSnapshot::upload_feedback(&self, options) -> Result<()>` | **pub** | racine | Construit et envoie une enveloppe Sentry avec les pièces jointes. |
| `FeedbackSnapshot::upload_tags(…) -> BTreeMap<String,String>` | privé | racine | Fusionne tags réservés + client_tags + tags collectés (priorité décroissante). |
| `FeedbackSnapshot::feedback_attachments(…) -> Vec<sentry::protocol::Attachment>` | privé | racine | Assemble la liste des pièces jointes dans l'ordre défini. |
| `display_classification(classification: &str) -> String` | privé | racine | Traduit les codes internes (`"bug"`, `"bad_result"`, etc.) en libellés. |
| `RingBuffer::new(capacity) -> Self` | privé | racine | Alloue le `VecDeque`. |
| `RingBuffer::push_bytes(&mut self, data: &[u8])` | privé | racine | Insère les octets ; évince le front si dépassement de capacité. |
| `RingBuffer::snapshot_bytes(&self) -> Vec<u8>` | privé | racine | Copie le contenu en `Vec<u8>`. |
| `FeedbackDiagnostics::collect_from_env() -> Self` | **pub** | `feedback_diagnostics` | Collecte depuis `std::env::vars()`. |
| `FeedbackDiagnostics::collect_from_pairs<I,K,V>(pairs) -> Self` | privé | `feedback_diagnostics` | Filtre les variables proxy parmi les paires fournies. |
| `FeedbackDiagnostics::attachment_text(&self) -> Option<String>` | **pub** | `feedback_diagnostics` | Formate les diagnostics en texte lisible pour pièce jointe Sentry. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DOCTOR_REPORT_ATTACHMENT_FILENAME` | **pub** `&str` | racine | `"coder-doctor-report.json"` |
| `WINDOWS_SANDBOX_LOG_ATTACHMENT_FILENAME` | **pub** `&str` | racine | `"windows-sandbox.log"` |
| `DEFAULT_MAX_BYTES` | privé `usize` | racine | `4 * 1024 * 1024` (4 MiB) — capacité par défaut de l'anneau. |
| `SENTRY_DSN` | privé `&str` | racine | DSN Sentry codé en dur (`o33249.ingest.us.sentry.io/…`). |
| `UPLOAD_TIMEOUT_SECS` | privé `u64` | racine | `10` — timeout de flush Sentry. |
| `FEEDBACK_TAGS_TARGET` | privé `&str` | racine | `"feedback_tags"` — target `tracing` dédié aux tags. |
| `MAX_FEEDBACK_TAGS` | privé `usize` | racine | `64` — nombre maximum de tags stockés. |
| `FEEDBACK_DIAGNOSTICS_ATTACHMENT_FILENAME` | **pub** `&str` | `feedback_diagnostics` | `"coder-connectivity-diagnostics.txt"` |
| `PROXY_ENV_VARS` | privé `&[&str]` | `feedback_diagnostics` | `["HTTP_PROXY", "http_proxy", "HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"]` |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `FEEDBACK_DIAGNOSTICS_ATTACHMENT_FILENAME` | `feedback_diagnostics` |
| `FeedbackDiagnostic` | `feedback_diagnostics` |
| `FeedbackDiagnostics` | `feedback_diagnostics` |

> `FeedbackMakeWriter`, `FeedbackWriter`, `FeedbackSnapshot`,
> `FeedbackAttachmentPath`, `FeedbackAttachment`, `FeedbackUploadOptions`,
> `CoderFeedback`, `FeedbackRequestTags`, `emit_feedback_request_tags`,
> `emit_feedback_request_tags_with_auth_env`, `DOCTOR_REPORT_ATTACHMENT_FILENAME`,
> `WINDOWS_SANDBOX_LOG_ATTACHMENT_FILENAME` sont définis directement dans `lib.rs`
> et sont publics sans `pub use`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_feedback"]
        LIB["lib.rs\nCoderFeedback\nFeedbackSnapshot\nRingBuffer\nFeedbackMetadataLayer\nFeedbackMakeWriter / FeedbackWriter\nFeedbackRequestTags\nemit_feedback_request_tags*"]
        DIAG["mod feedback_diagnostics\nFeedbackDiagnostics\nFeedbackDiagnostic"]
    end

    LIB -->|"pub use"| DIAG
    LIB -.->|"dépend"| SENTRY["sentry 0.46"]
    LIB -.->|"dépend"| TRACING["tracing\ntracing-subscriber"]
    LIB -.->|"dépend"| LOGIN["coder-login\nAuthEnvTelemetry"]
    LIB -.->|"dépend"| PROT["coder-protocol\nThreadId / SessionSource"]
    DIAG -.->|"std::env::vars"| ENV["Variables d'environnement (proxy)"]
```

## 6. Diagramme de flux (capture de logs → upload Sentry)

```mermaid
flowchart LR
    APP["Application (tracing events)"] -->|"fmt layer\n(TRACE, tous targets)"| RB["RingBuffer\n(anneau 4 MiB)"]
    APP -->|"metadata layer\n(target=feedback_tags)"| TAGS["BTreeMap tags\n(max 64 entrées)"]

    USER["Utilisateur demande feedback"] --> SNAP["CoderFeedback::snapshot()"]
    RB --> SNAP
    TAGS --> SNAP
    ENV2["std::env::vars"] --> DIAG2["FeedbackDiagnostics::collect_from_env()"]
    DIAG2 --> SNAP
    SNAP --> FS["FeedbackSnapshot"]

    FS -->|"upload_feedback(options)"| BUILD["Enveloppe Sentry\n(Event + tags + pièces jointes)"]
    BUILD --> ATTACH["pièces jointes\ncoder-logs.log\ndoctor-report.json\nconnectivity-diagnostics.txt\nfichiers extra"]
    BUILD --> SENTRYIO["Sentry (ingest.us.sentry.io)"]
```

## 7. Diagramme de séquence (snapshot + upload)

```mermaid
sequenceDiagram
    participant Host as "Host (coder-app-server)"
    participant CF as "CoderFeedback"
    participant FS as "FeedbackSnapshot"
    participant Sentry as "sentry::Client"

    Host->>CF: snapshot(Some(thread_id))
    CF->>CF: ring.lock() → snapshot_bytes()
    CF->>CF: tags.lock() → clone()
    CF->>CF: FeedbackDiagnostics::collect_from_env()
    CF-->>Host: FeedbackSnapshot

    Host->>FS: with_feedback_diagnostics(custom_diag)
    Host->>FS: upload_feedback(FeedbackUploadOptions { classification, include_logs, … })
    FS->>FS: upload_tags(classification, reason, client_tags, session_source)
    FS->>FS: feedback_attachments(include_logs, extra_attachments, paths, logs_override)
    FS->>Sentry: Client::from_config(SENTRY_DSN)
    FS->>Sentry: send_envelope(envelope)
    Sentry->>Sentry: flush(10s timeout)
    Sentry-->>FS: ()
    FS-->>Host: Ok(())
```

## 8. Points d'attention

- **DSN Sentry codé en dur** (`SENTRY_DSN`) : aucune configuration runtime possible. Toute migration vers un autre projet Sentry nécessite une modification du code source.
- **`#[allow(clippy::expect_used)]`** utilisé explicitement sur les `lock().expect("mutex poisoned")` dans `snapshot()` et `on_event()` — seuls endroits dans la crate qui contournent la règle projet.
- **Priorité des tags** dans `upload_tags` : les champs réservés (`thread_id`, `classification`, `cli_version`, `session_source`, `reason`) sont protégés contre l'écrasement par les tags client ou collectés. L'ordre est : réservés > client_tags > tags collectés.
- **Ordre des pièces jointes** : `coder-logs.log` → pièces jointes `extra_attachments` → `connectivity-diagnostics.txt` (si non vide) → fichiers sur disque (`extra_attachment_paths`). Un échec de lecture d'un fichier sur disque est logué en warning et ignoré (pas d'erreur fatale).
- **`RingBuffer::push_bytes`** : si un chunk entrant dépasse la capacité totale, seuls les derniers `max` octets sont conservés (troncature par le début). La capacité `max` est strictement respectée.
- **`MAX_FEEDBACK_TAGS = 64`** : les tags au-delà de ce plafond sont silencieusement ignorés (sauf si la clé existait déjà — un remplacement de clé existante est toujours accepté).
- **`PROXY_ENV_VARS`** : les variables proxy sont rapportées **sans redaction** (valeurs brutes incluant credentials éventuels dans l'URL). Le module assume que le host applique son propre filtrage avant d'inclure les diagnostics dans l'upload.
