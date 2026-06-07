# coder-external-agent-sessions

> Import de sessions d'agents externes (Claude.ai, Codex CLI, etc.) au format
> JSONL : détection, lecture, conversion en `RolloutItem` du protocole coder,
> et suivi des imports via un registre signé par SHA-256.

| | |
|---|---|
| **Couche** | 6 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-external-agent-sessions` gère le cycle complet d'import d'une session
d'agent externe dans l'environnement coder :

1. **Détection** : parcours du répertoire `<external_agent_home>/projects/`
   à la recherche de fichiers `.jsonl` récents (< 30 jours), non encore
   importés à leur version courante.
2. **Lecture / résumé** : analyse ligne par ligne du JSONL sans chargement
   complet en mémoire (`summarize_session`), extraction du `cwd`, du
   `latest_timestamp` et du titre (custom-title > ai-title > premier message
   utilisateur).
3. **Export** : chargement complet et conversion des messages en séquence de
   `RolloutItem` (turns, messages, marqueur d'import, comptage de tokens
   approximatif).
4. **Ledger** : registre JSON persisté dans `<coder_home>/external_agent_session_imports.json`,
   indexé par chemin canonique + SHA-256 du contenu, permettant de re-détecter
   les sessions modifiées après import.
5. **Orchestration** : `prepare_pending_session_imports` (valide l'appartenance
   aux sessions détectées) et `prepare_validated_session_imports` (confiance
   implicite, sans vérification de détection).

**Frontières** : la crate ne fait aucun appel réseau. Elle n'alloue pas de
threads. La conversion JSONL est purement synchrone et séquentielle. Les types
de protocole (`RolloutItem`, `EventMsg`, etc.) proviennent de `coder-protocol`.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-protocol` — `RolloutItem`, `EventMsg`, `ThreadId`, types de
    contenu et d'usage des tokens.
  - `coder-utils-output-truncation` — `approx_tokens_from_byte_count_i64` pour
    l'estimation de tokens dans `token_count_item`.
- **Dépendances externes notables** :
  - `chrono` — parsing des timestamps RFC 3339.
  - `serde` + `serde_json` — lecture JSONL et sérialisation du ledger.
  - `sha2` — SHA-256 pour la signature de contenu du ledger.
- **Dépendances dev uniquement** :
  - `coder-app-server-protocol` — `build_turns_from_rollout_items`,
    `ThreadItem` (assertions de tests dans `export`).
  - `tempfile` — répertoires temporaires pour les tests.
- **Crates dépendantes** : `coder-app-server`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique : types `ExternalAgentSessionMigration`, `ImportedExternalAgentSession`, `PendingSessionImport`, `PrepareSessionImportsError`, types internes `ConversationMessage`/`MessageRole`, helpers `summarize_for_label`, `truncate`, `now_unix_seconds`, fonctions d'orchestration `prepare_pending_session_imports` / `prepare_validated_session_imports`. |
| `detect` | privé (`mod`) | Parcours du FS pour détecter les sessions éligibles à l'import. |
| `export` | privé (`mod`) | Chargement complet d'une session et conversion en `Vec<RolloutItem>`. |
| `ledger` | privé (`mod`) | Persistance du registre d'imports (lecture, écriture, vérification). |
| `records` | privé (`mod`) | Lecture bas niveau du JSONL : `read_records`, `summarize_session`, extraction de titres, conversion de blocs de contenu en texte. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ExternalAgentSessionMigration` | **pub** | `lib.rs` | Représente une session candidate à l'import : `path`, `cwd`, `title`. Comparable (`PartialEq`). |
| `struct ImportedExternalAgentSession` | **pub** | `lib.rs` | Session entièrement chargée : `cwd`, `title`, `rollout_items: Vec<RolloutItem>`. |
| `struct PendingSessionImport` | **pub** | `lib.rs` | Session prête à être importée : `source_path` + `session`. |
| `enum PrepareSessionImportsError` | **pub** | `lib.rs` | Variante `SessionNotDetected(PathBuf)` — session demandée mais non trouvée lors de la détection. |
| `impl std::fmt::Display for PrepareSessionImportsError` | **pub** | `lib.rs` | Formate le message d'erreur avec le chemin. |
| `impl std::error::Error for PrepareSessionImportsError` | **pub** | `lib.rs` | Implémentation standard de `Error`. |
| `struct ConversationMessage` | privé | `lib.rs` | Message interne : `role: MessageRole`, `text: String`, `timestamp: Option<i64>`. |
| `enum MessageRole` | privé | `lib.rs` | `Assistant` ou `User`. |
| `struct SessionCandidate` | privé | `detect` | Candidat avec `latest_timestamp` et `migration`. |
| `struct ImportedExternalAgentSessionLedger` | privé(super) | `ledger` | Liste de `ImportedExternalAgentSessionRecord`. Sérialisable. |
| `struct ImportedExternalAgentSessionRecord` | privé | `ledger` | Entrée du registre : `source_path`, `content_sha256`, `imported_thread_id`, `imported_at: i64`. |
| `impl ImportedExternalAgentSessionLedger` | privé(super) | `ledger` | `contains_current_source(path) -> io::Result<bool>`. |
| `struct SessionSummary` | **pub** | `records` | Résumé d'une session : `latest_timestamp: i64`, `migration: ExternalAgentSessionMigration`. |
| `struct ExtractedMessage` | privé | `records` | Texte extrait et flag `only_tool_result`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `prepare_pending_session_imports(coder_home, requested, detected) -> Result<Vec<PendingSessionImport>, PrepareSessionImportsError>` | **pub** | `lib.rs` | Orchestre l'import avec validation que chaque session demandée a bien été détectée (ou déjà importée). |
| `prepare_validated_session_imports(coder_home, requested) -> Vec<PendingSessionImport>` | **pub** | `lib.rs` | Import sans vérification de détection (confiance implicite). |
| `pending_session_import(coder_home, session) -> Option<PendingSessionImport>` | privé | `lib.rs` | Charge une session individuelle si non encore importée et valide. |
| `load_importable_session(path) -> io::Result<Option<ImportedExternalAgentSession>>` | privé | `lib.rs` | Charge la session et vérifie que le `cwd` est un répertoire existant. |
| `summarize_for_label(text: &str) -> String` | privé | `lib.rs` | Première ligne du texte, tronquée à `SESSION_TITLE_MAX_LEN` (120 caractères). |
| `truncate(text: &str, max_len: usize) -> String` | privé | `lib.rs` | Troncature UTF-8 avec suffixe `"..."`. |
| `now_unix_seconds() -> i64` | privé | `lib.rs` | Timestamp Unix courant (secondes). |
| `detect_recent_sessions(external_agent_home, coder_home) -> io::Result<Vec<ExternalAgentSessionMigration>>` | **pub** | `detect` | Parcourt `<home>/projects/`, filtre par âge et ledger, trie par timestamp décroissant, plafonne à 50 résultats. |
| `is_recent_enough(now: i64, latest_timestamp: i64) -> bool` | privé | `detect` | Vérifie que `latest_timestamp >= now - 30j`. |
| `load_session_for_import(path: &Path) -> io::Result<Option<ImportedExternalAgentSession>>` | **pub** | `export` | Lit les records, extrait le `cwd`, convertit les messages en `RolloutItem`. Retourne `None` si pas de messages. |
| `rollout_items_from_messages(messages: &[ConversationMessage]) -> Vec<RolloutItem>` | privé | `export` | Construit la séquence de `RolloutItem` : `TurnStarted`, `ResponseItem`, `UserMessage`/`AgentMessage`, marqueur d'import, `TokenCount`, `TurnComplete`. |
| `external_session_imported_marker_item() -> RolloutItem` | privé | `export` | Émet un `AgentMessage` avec le marqueur `"<EXTERNAL SESSION IMPORTED>"`. |
| `response_item(message: &ConversationMessage) -> ResponseItem` | privé | `export` | Convertit un message en `ResponseItem::Message` avec `ContentItem::InputText` ou `OutputText`. |
| `token_count_item(response_items: &[ResponseItem]) -> RolloutItem` | privé | `export` | Estime les tokens cumulés jusqu'au dernier message assistant et émet un `TokenCountEvent`. |
| `estimate_response_items_token_count(response_items: &[ResponseItem]) -> i64` | privé | `export` | Sérialise chaque item en JSON et somme les tokens estimés. |
| `turn_complete_item(turn_id, last_agent_message, completed_at) -> RolloutItem` | privé | `export` | Émet un `TurnCompleteEvent`. |
| `has_current_session_been_imported(coder_home, source_path) -> io::Result<bool>` | **pub** | `ledger` | Délègue à `load_import_ledger` + `contains_current_source`. |
| `record_imported_session(coder_home, source_path, imported_thread_id) -> io::Result<()>` | **pub** | `ledger` | Ajoute une entrée au registre (idempotent si `source_path + sha256` identiques). |
| `load_import_ledger(coder_home) -> io::Result<ImportedExternalAgentSessionLedger>` | privé(super) | `ledger` | Lit et désérialise le fichier ledger (retourne vide si absent). |
| `save_import_ledger(coder_home, ledger) -> io::Result<()>` | privé | `ledger` | Sérialise et écrit le ledger. Crée le répertoire si nécessaire. |
| `import_ledger_path(coder_home) -> PathBuf` | privé | `ledger` | `coder_home.join("external_agent_session_imports.json")`. |
| `canonical_source_path(path) -> io::Result<PathBuf>` | privé | `ledger` | `fs::canonicalize(path)`. |
| `session_content_sha256(path) -> io::Result<String>` | privé | `ledger` | SHA-256 hex du contenu du fichier. |
| `summarize_session(path: &Path) -> io::Result<Option<SessionSummary>>` | **pub** | `records` | Lecture streaming : extrait `cwd`, titres (custom > ai > premier user), `latest_timestamp`. `None` si pas de `cwd` ou pas de message ou pas de timestamp. |
| `source_title_from_records(records: &[JsonValue]) -> Option<String>` | privé(super) | `records` | Dernier custom-title ou dernier ai-title parmi les records. |
| `read_records(path: &Path) -> io::Result<Vec<JsonValue>>` | privé(super) | `records` | Lit toutes les lignes JSONL non vides et valides comme objets JSON. |
| `project_root_from_records(records: &[JsonValue]) -> Option<PathBuf>` | privé(super) | `records` | Premier champ `"cwd"` rencontré. |
| `conversation_messages(records: &[JsonValue]) -> Vec<ConversationMessage>` | privé(super) | `records` | Filtre et convertit les records en `ConversationMessage`. |
| `latest_title_from_records<'a>(records, title_from_record) -> Option<String>` | privé | `records` | Dernier titre extrait par la fonction passée en argument. |
| `custom_title_from_record(record) -> Option<&str>` | privé | `records` | Extrait `customTitle` des records de type `"custom-title"`. |
| `ai_title_from_record(record) -> Option<&str>` | privé | `records` | Extrait `aiTitle` des records de type `"ai-title"`. |
| `title_from_record<'a>(record, record_type, field) -> Option<&'a str>` | privé | `records` | Générique : vérifie le type et retourne le champ, trimé, non vide. |
| `conversation_message_from_record(record: &JsonValue) -> Option<ConversationMessage>` | privé | `records` | Convertit un record `user`/`assistant` en `ConversationMessage`. Ignore `isMeta` et `isSidechain`. |
| `extract_message_text(content: &JsonValue) -> Option<ExtractedMessage>` | privé | `records` | Extrait le texte depuis un contenu de message (string ou tableau de blocs). |
| `content_blocks(content: &JsonValue) -> Vec<JsonValue>` | privé | `records` | Normalise le contenu en tableau de blocs (`text`, `tool_use`, `tool_result`, etc.). |
| `tool_call_note(block: &JsonValue) -> String` | privé | `records` | Formate un bloc `tool_use` en note balisée `[external_agent_tool_call: name]...[/...]`. |
| `tool_result_note(block: &JsonValue) -> String` | privé | `records` | Formate un bloc `tool_result` en note balisée `[external_agent_tool_result]...[/...]`. |
| `tool_result_text(content: Option<&JsonValue>) -> String` | privé | `records` | Extrait le texte brut d'un contenu de résultat d'outil (string ou tableau). |
| `parse_timestamp(timestamp: &str) -> Option<i64>` | privé | `records` | Parse un timestamp RFC 3339 en secondes Unix. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `SESSION_TITLE_MAX_LEN` | privé `const usize` | `lib.rs` | `120` — longueur max du titre d'une session. |
| `SESSION_IMPORT_MAX_COUNT` | privé `const usize` | `detect` | `50` — nombre maximum de sessions retournées par `detect_recent_sessions`. |
| `SESSION_IMPORT_MAX_AGE` | privé `const Duration` | `detect` | `30 * 24 * 60 * 60` secondes (30 jours) — âge max d'une session détectable. |
| `SESSION_IMPORT_LEDGER_FILE` | privé `const &str` | `ledger` | `"external_agent_session_imports.json"` — nom du fichier registre. |
| `EXTERNAL_SESSION_IMPORTED_MARKER` | privé `const &str` | `export` | `"<EXTERNAL SESSION IMPORTED>"` — message marqueur inséré à la fin de la session importée. |
| `NOTE_MAX_LEN` | privé `const usize` | `records` | `2_000` — longueur max d'une note de bloc `tool_use`. |
| `TOOL_RESULT_MAX_LEN` | privé `const usize` | `records` | `4_000` — longueur max d'une note de résultat d'outil. |
| `EXTERNAL_AGENT_TOOL_CALL_TAG` | privé `const &str` | `records` | `"external_agent_tool_call"` — tag XML des appels d'outil. |
| `EXTERNAL_AGENT_TOOL_RESULT_TAG` | privé `const &str` | `records` | `"external_agent_tool_result"` — tag XML des résultats d'outil. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `detect_recent_sessions` | `detect::detect_recent_sessions` |
| `load_session_for_import` | `export::load_session_for_import` |
| `has_current_session_been_imported` | `ledger::has_current_session_been_imported` |
| `record_imported_session` | `ledger::record_imported_session` |
| `SessionSummary` | `records::SessionSummary` |
| `summarize_session` | `records::summarize_session` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_external_agent_sessions"]
        LIB["lib.rs (façade)\nExternalAgentSessionMigration\nImportedExternalAgentSession\nPendingSessionImport\nprepare_pending_session_imports\nprepare_validated_session_imports"]
        DET["mod detect\ndetect_recent_sessions\nSessionCandidate"]
        EXP["mod export\nload_session_for_import\nrollout_items_from_messages\ntoken_count_item"]
        LED["mod ledger\nhas_current_session_been_imported\nrecord_imported_session\nImportedExternalAgentSessionLedger"]
        REC["mod records\nsummarize_session (streaming)\nread_records\nconversation_messages\nextract_message_text\ntool_call_note / tool_result_note"]
    end

    LIB --> DET
    LIB --> EXP
    LIB --> LED
    LIB --> REC
    DET --> LED
    DET --> REC
    EXP --> REC

    subgraph deps["Dépendances internes"]
        PROTO["coder-protocol\nRolloutItem / EventMsg / TokenUsage\nThreadId / ResponseItem / ContentItem"]
        TRUNC["coder-utils-output-truncation\napprox_tokens_from_byte_count_i64"]
    end

    EXP -.-> PROTO
    LIB -.-> PROTO
    EXP -.-> TRUNC
    LED -.-> PROTO

    subgraph ext["Dépendances externes"]
        CHRONO["chrono (parse RFC 3339)"]
        SERDE["serde / serde_json (JSONL + ledger)"]
        SHA2["sha2 (SHA-256 ledger)"]
    end

    REC -.-> CHRONO
    REC -.-> SERDE
    LED -.-> SHA2
    LED -.-> SERDE
```

## 6. Diagramme de flux (import d'une session)

```mermaid
flowchart TD
    A["detect_recent_sessions(external_agent_home, coder_home)"] --> B["Parcours projects/*/session*.jsonl"]
    B --> C{"summarize_session → ok ?"}
    C -->|Non| B
    C -->|Oui| D{"ledger.contains_current_source ?"}
    D -->|Oui déjà importé| B
    D -->|Non| E{"is_recent_enough (< 30j) ?"}
    E -->|Non| B
    E -->|Oui| F{"migration.cwd.is_dir() ?"}
    F -->|Non| B
    F -->|Oui| G["Ajoute à candidates"]
    G --> H["Tri par timestamp desc, truncate 50"]
    H --> I["Vec ExternalAgentSessionMigration"]

    I --> J["prepare_pending_session_imports"]
    J --> K{"has_current_session_been_imported ?"}
    K -->|Oui| L["skip"]
    K -->|Non| M{"path dans detected_sessions ?"}
    M -->|Non| N["Err SessionNotDetected"]
    M -->|Oui| O["load_importable_session(path)"]
    O --> P{"cwd.is_dir() ?"}
    P -->|Non| L
    P -->|Oui| Q["PendingSessionImport"]

    Q --> R["load_session_for_import(path)"]
    R --> S["read_records → Vec JsonValue"]
    S --> T["project_root_from_records\nconversation_messages\nsource_title_from_records"]
    T --> U["rollout_items_from_messages\n(TurnStarted, ResponseItems, TurnComplete,\nMarqueur import, TokenCount)"]
    U --> V["ImportedExternalAgentSession"]

    V --> W["record_imported_session(coder_home, path, thread_id)"]
    W --> X["SHA-256 du fichier + ledger.push + save"]
```

## 7. Diagramme de séquence (cycle complet : détection → import → enregistrement)

```mermaid
sequenceDiagram
    participant App as "coder-app-server"
    participant Lib as "lib.rs"
    participant Det as "detect"
    participant Led as "ledger"
    participant Rec as "records"
    participant Exp as "export"

    App->>Lib: detect_recent_sessions(agent_home, coder_home)
    Lib->>Led: load_import_ledger(coder_home)
    Led-->>Lib: ImportedExternalAgentSessionLedger
    loop chaque fichier .jsonl
        Lib->>Rec: summarize_session(path)
        Rec-->>Lib: Some(SessionSummary) ou None
        Lib->>Led: ledger.contains_current_source(path)
        Led-->>Lib: bool
    end
    Lib-->>App: Vec ExternalAgentSessionMigration (max 50, triés)

    App->>Lib: prepare_pending_session_imports(coder_home, requested, detected)
    loop chaque session demandée
        Lib->>Led: has_current_session_been_imported(path)
        Led-->>Lib: false
        Lib->>Exp: load_session_for_import(path)
        Exp->>Rec: read_records(path)
        Rec-->>Exp: Vec JsonValue
        Exp->>Rec: conversation_messages + project_root_from_records
        Rec-->>Exp: Vec ConversationMessage + PathBuf
        Exp->>Exp: rollout_items_from_messages
        Exp-->>Lib: ImportedExternalAgentSession
    end
    Lib-->>App: Vec PendingSessionImport

    App->>Led: record_imported_session(coder_home, path, thread_id)
    Led->>Led: session_content_sha256(path)
    Led->>Led: load + push + save_import_ledger
    Led-->>App: Ok(())
```

## 8. Points d'attention

- **Idempotence du ledger** : `record_imported_session` vérifie si un
  enregistrement identique (`source_path + content_sha256`) existe déjà avant
  d'ajouter — l'opération est donc sûre à appeler plusieurs fois. En revanche,
  si le fichier est modifié entre deux imports, un nouveau SHA-256 est calculé
  et la session est re-détectable : comportement intentionnel (cf. test
  `redetects_sessions_when_source_contents_change_after_import`).
- **`canonical_source_path` peut échouer** : si le fichier source est supprimé
  entre la détection et l'appel à `record_imported_session`, `fs::canonicalize`
  retourne une erreur. Les appelants doivent gérer ce cas.
- **Estimation de tokens grossière** : `token_count_item` sérialise chaque
  `ResponseItem` en JSON et applique l'heuristique `⌈bytes / 4⌉` de
  `coder-utils-output-truncation`. Le total est présenté comme
  `last_token_usage` et `total_token_usage` du `TokenCountEvent` — approximation
  volontaire pour l'affichage uniquement.
- **Lecture streaming vs lecture complète** : `summarize_session` lit le fichier
  ligne par ligne pour la détection (efficacité mémoire sur de grands historiques),
  tandis que `load_session_for_import` via `read_records` charge tout en mémoire.
  Pour des fichiers très volumineux, la limite de 4 000 octets sur les résultats
  d'outils (`TOOL_RESULT_MAX_LEN`) atténue partiellement le problème.
- **`only_tool_result`** : si un message `user` ne contient que des blocs
  `tool_result` (réponse d'outil sans texte libre), `conversation_message_from_record`
  reclasse le message comme `MessageRole::Assistant`. Ce comportement modélise
  le fait que les résultats d'outils sont conceptuellement du côté assistant dans
  l'historique importé.
- **Titre priorité** : custom-title (dernier) > ai-title (dernier) > premier
  message utilisateur. La priorité est appliquée de manière cohérente entre
  `summarize_session` (streaming) et `source_title_from_records` (batch).
- **Pas de `unsafe`** : la crate est entièrement safe Rust. Les `unwrap_or_default()`
  sur `SystemTime::duration_since` et l'évaluation silencieuse des erreurs I/O
  dans `detect_recent_sessions` sont des choix délibérés pour ne pas bloquer
  la détection sur des entrées non lisibles.
- **`#[expect(clippy::await_holding_invalid_type)]` absent** : les tests de
  cette crate n'utilisent pas de tokio et n'ont pas besoin de mutex de test
  partagés (contrairement à `coder-connectors`).
