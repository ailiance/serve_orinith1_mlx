# coder-cloud-tasks-client

> Abstraction des opérations sur les tâches cloud (liste, résumé, diff, apply,
> création, sibling attempts) via le trait `CloudBackend` et son implémentation
> HTTP `HttpClient`.

| | |
|---|---|
| **Couche** | 13 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false`) |

---

## 1. Rôle et responsabilité

`coder-cloud-tasks-client` définit le **contrat d'accès aux tâches cloud** sous
forme de trait `async` (`CloudBackend`) et en fournit l'implémentation HTTP
(`HttpClient`) qui délègue au `coder-backend-client` pour les requêtes réseau
et à `coder-git-utils` pour l'application des patchs git en local.

Responsabilités principales :

- **Liste et navigation** : `list_tasks` (paginée par curseur), `get_task_summary`.
- **Contenu** : `get_task_diff` (diff unifié), `get_task_messages` (texte
  assistant), `get_task_text` (prompt + messages + métadonnées du tour).
- **Sibling attempts (best-of-N)** : `list_sibling_attempts` pour récupérer et
  trier les tentatives parallèles d'un tour.
- **Application locale** : `apply_task` et `apply_task_preflight` (dry-run),
  avec validation du format de patch et extraction du `DiffSummary`.
- **Création** : `create_task` avec support d'un diff de départ via la variable
  d'environnement `AILIANCE_CODER_STARTING_DIFF`.

**Ce que la crate ne fait PAS** : elle ne gère pas l'UI, ne connaît pas
`tracing` (hors `append_error_log` vers `error.log`), et ne définit pas le
format de présentation des tâches.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-api` — `SharedAuthProvider`.
  - `coder-backend-client` — `Client`, `CodeTaskDetailsResponseExt`,
    `PaginatedListTaskListItem`, `TaskListItem`, etc.
  - `coder-git-utils` — `apply_git_patch`, `ApplyGitRequest`.
- **Dépendances externes notables** :
  - `async-trait` — macros pour `CloudBackend`.
  - `chrono` (avec feature `serde`) — `DateTime<Utc>` dans les modèles.
  - `serde` + `serde_json` — (dé)sérialisation, manipulation de `Value` pour le
    parsing JSON dynamique des réponses.
  - `thiserror` — dérivation de `CloudTaskError`.
  - `anyhow` — propagation dans les chemins non-public.
- **Crates dépendantes** : `coder-cloud-tasks`, `coder-cloud-tasks-mock-client`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare `api` et `http` ; réexporte toute l'API. |
| `api` | privé (`mod api`) | Modèles de données (`TaskId`, `TaskStatus`, `TaskSummary`, `TurnAttempt`, `ApplyOutcome`, `CreatedTask`, `TaskListPage`, `DiffSummary`, `TaskText`, `AttemptStatus`, `CloudTaskError`), alias `Result`, trait `CloudBackend`. |
| `http` | privé (`mod http`) | `HttpClient` : implémentation de `CloudBackend` ; sous-module `api` interne (privé) avec `Tasks`, `Attempts`, `Apply` + helpers de parsing JSON dynamique ; `append_error_log`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum CloudTaskError` | **pub** | `api` | `Unimplemented(&'static str)`, `Http(String)`, `Io(String)`, `Msg(String)`. Impl `thiserror::Error`. |
| `struct TaskId` | **pub** | `api` | Newtype `String` sérialisable (transparent). |
| `enum TaskStatus` | **pub** | `api` | `Pending`, `Ready`, `Applied`, `Error` (kebab-case). |
| `struct TaskSummary` | **pub** | `api` | Résumé d'une tâche : `id`, `title`, `status`, `updated_at`, `environment_id`, `environment_label`, `summary`, `is_review`, `attempt_total`. |
| `enum AttemptStatus` | **pub** | `api` | `Pending`, `InProgress`, `Completed`, `Failed`, `Cancelled`, `Unknown` (default). |
| `struct TurnAttempt` | **pub** | `api` | Tentative d'un tour : `turn_id`, `attempt_placement`, `created_at`, `status`, `diff`, `messages`. |
| `enum ApplyStatus` | **pub** | `api` | `Success`, `Partial`, `Error` (lowercase). |
| `struct ApplyOutcome` | **pub** | `api` | Résultat d'application : `applied`, `status`, `message`, `skipped_paths`, `conflict_paths`. |
| `struct CreatedTask` | **pub** | `api` | `id: TaskId`. |
| `struct TaskListPage` | **pub** | `api` | `tasks: Vec<TaskSummary>`, `cursor: Option<String>`. |
| `struct DiffSummary` | **pub** | `api` | `files_changed`, `lines_added`, `lines_removed` (Default: tous à 0). |
| `struct TaskText` | **pub** | `api` | `prompt`, `messages`, `turn_id`, `sibling_turn_ids`, `attempt_placement`, `attempt_status`. |
| `impl Default for TaskText` | **pub** | `api` | Tous les champs à `None`/vide/`Unknown`. |
| `trait CloudBackend` | **pub** | `api` | Trait async `Send + Sync` : 9 méthodes couvrant liste, détails, diff, messages, texte, sibling attempts, apply (preflight + réel), création. |
| `struct HttpClient` | **pub** | `http` | Wraps `base_url: String` + `backend: backend::Client`. Cloneable. |
| `impl HttpClient` | **pub** | `http` | `new`, `with_user_agent`, `with_auth_provider`, `with_chatgpt_account_id` (builders). |
| `impl CloudBackend for HttpClient` | **pub** | `http` | Délègue sur `Tasks`, `Attempts`, `Apply` internes. |
| `struct Tasks<'a>` | privé | `http::api` | Regroupe les méthodes sur les tâches (`list`, `summary`, `diff`, `messages`, `task_text`, `create`, `details_with_body`). |
| `struct Attempts<'a>` | privé | `http::api` | `list(task, turn_id) -> Vec<TurnAttempt>`. |
| `struct Apply<'a>` | privé | `http::api` | `run(task_id, diff_override, preflight) -> ApplyOutcome`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `HttpClient::new(base_url) -> anyhow::Result<Self>` | **pub** | `http` | Construit avec `backend::Client::new`. |
| `HttpClient::with_user_agent(self, ua) -> Self` | **pub** | `http` | Builder : User-Agent. |
| `HttpClient::with_auth_provider(self, auth) -> Self` | **pub** | `http` | Builder : provider d'auth. |
| `HttpClient::with_chatgpt_account_id(self, id) -> Self` | **pub** | `http` | Builder : compte ChatGPT. |
| `Tasks::list(env, limit, cursor) -> Result<TaskListPage>` | privé (async) | `http::api` | `list_tasks` → `map_task_list_item_to_summary` + log. |
| `Tasks::summary(id) -> Result<TaskSummary>` | privé (async) | `http::api` | Parsing JSON dynamique (task obj, status_display, diff_summary, timestamps). |
| `Tasks::diff(id) -> Result<Option<String>>` | privé (async) | `http::api` | `unified_diff()` depuis `CodeTaskDetailsResponseExt`. |
| `Tasks::messages(id) -> Result<Vec<String>>` | privé (async) | `http::api` | Texte assistant ou fallback via `extract_assistant_messages_from_body`. |
| `Tasks::task_text(id) -> Result<TaskText>` | privé (async) | `http::api` | Prompt + messages + métadonnées de `current_assistant_turn`. |
| `Tasks::create(env_id, prompt, git_ref, qa_mode, best_of_n) -> Result<CreatedTask>` | privé (async) | `http::api` | POST JSON ; supporte `AILIANCE_CODER_STARTING_DIFF` et `best_of_n > 1`. |
| `Tasks::details_with_body(id) -> anyhow::Result<(…, String, String)>` | privé (async) | `http::api` | Délègue sur `backend.get_task_details_with_body`. |
| `Attempts::list(task, turn_id) -> Result<Vec<TurnAttempt>>` | privé (async) | `http::api` | `list_sibling_turns` → `turn_attempt_from_map` → tri par `compare_attempts`. |
| `Apply::run(task_id, diff_override, preflight) -> Result<ApplyOutcome>` | privé (async) | `http::api` | Récupère le diff si absent, valide le format, appelle `apply_git_patch`, construit `ApplyOutcome`. |
| `details_path(base_url, id) -> Option<String>` | privé | `http::api` | Construit l'URL debug selon le style de chemin. |
| `extract_assistant_messages_from_body(body) -> Vec<String>` | privé | `http::api` | Parsing JSON dynamique du `worklog.messages` de `current_assistant_turn`. |
| `turn_attempt_from_map(turn) -> Option<TurnAttempt>` | privé | `http::api` | Extrait un `TurnAttempt` depuis `HashMap<String, Value>`. |
| `compare_attempts(a, b) -> Ordering` | privé | `http::api` | Trie par `attempt_placement` puis `created_at` puis `turn_id`. |
| `extract_diff_from_turn(turn) -> Option<String>` | privé | `http::api` | Cherche le diff dans `output_items` (types `output_diff` ou `pr`). |
| `extract_assistant_messages_from_turn(turn) -> Vec<String>` | privé | `http::api` | Texte des items `message` de `output_items`. |
| `attempt_status_from_str(raw) -> AttemptStatus` | privé | `http::api` | `"failed"/"completed"/"in_progress"/"pending"` → variants ; autres → `Pending`. |
| `parse_timestamp_value(v) -> Option<DateTime<Utc>>` | privé | `http::api` | Timestamp Unix flottant → `DateTime<Utc>`. |
| `map_task_list_item_to_summary(src) -> TaskSummary` | privé | `http::api` | Convertit `backend::TaskListItem` en `TaskSummary`. |
| `map_status(v) -> TaskStatus` | privé | `http::api` | Extrait le status depuis `latest_turn_status_display` ou `state`. |
| `parse_updated_at(ts) -> DateTime<Utc>` | privé | `http::api` | Timestamp ou `Utc::now()`. |
| `env_label_from_status_display(v) -> Option<String>` | privé | `http::api` | Label d'environnement. |
| `diff_summary_from_diff(diff) -> DiffSummary` | privé | `http::api` | Compte fichiers/lignes en parsant le diff unifié ligne par ligne. |
| `diff_summary_from_status_display(v) -> DiffSummary` | privé | `http::api` | Extrait `diff_stats` de `latest_turn_status_display`. |
| `latest_turn_timestamp(v) -> Option<f64>` | privé | `http::api` | `updated_at` ou `created_at` du `latest_turn_status_display`. |
| `attempt_total_from_status_display(v) -> Option<usize>` | privé | `http::api` | Longueur de `sibling_turn_ids` + 1. |
| `is_unified_diff(diff) -> bool` | privé | `http::api` | Détecte `diff --git`, ou `--- / +++ / @@`. |
| `tail(s, max) -> String` | privé | `http::api` | Derniers `max` octets d'une chaîne (pour les logs). |
| `summarize_patch_for_logging(patch) -> String` | privé | `http::api` | Résumé lisible : kind (`coder-patch`, `git-diff`, `unified-diff`, `unknown`), lignes, chars, cwd, head (20 lignes, tronqué à 800 chars). |
| `append_error_log(message)` | privé | `http` | Appende dans `error.log` (cwd) avec timestamp RFC 3339. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `type Result<T>` | **pub** | `api` | Alias `std::result::Result<T, CloudTaskError>`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `ApplyOutcome` | `api::ApplyOutcome` |
| `ApplyStatus` | `api::ApplyStatus` |
| `AttemptStatus` | `api::AttemptStatus` |
| `CloudBackend` | `api::CloudBackend` |
| `CloudTaskError` | `api::CloudTaskError` |
| `CreatedTask` | `api::CreatedTask` |
| `DiffSummary` | `api::DiffSummary` |
| `Result` | `api::Result` |
| `TaskId` | `api::TaskId` |
| `TaskListPage` | `api::TaskListPage` |
| `TaskStatus` | `api::TaskStatus` |
| `TaskSummary` | `api::TaskSummary` |
| `TaskText` | `api::TaskText` |
| `TurnAttempt` | `api::TurnAttempt` |
| `HttpClient` | `http::HttpClient` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_cloud_tasks_client"]
        LIB["lib.rs — pub use"]
        API["mod api\nCloudBackend (trait)\nTaskId / TaskStatus / TaskSummary\nTurnAttempt / ApplyOutcome\nCreatedTask / TaskListPage\nDiffSummary / TaskText\nAttemptStatus / CloudTaskError"]
        HTTP["mod http\nHttpClient\nimpl CloudBackend for HttpClient"]
        subgraph httpapi["http::api (privé)"]
            TASKS["struct Tasks — list/summary/diff/messages/task_text/create"]
            ATTEMPTS["struct Attempts — list sibling attempts"]
            APPLY["struct Apply — run (preflight + réel)"]
            HELPERS["Helpers JSON dynamiques\nparse_timestamp_value\nmap_status / diff_summary_from_*\nattempt_status_from_str…"]
        end
        ERRLOG["append_error_log (error.log)"]
    end

    LIB --> API
    LIB --> HTTP
    HTTP --> httpapi
    httpapi --> ERRLOG

    BACKEND["coder-backend-client\nClient / CodeTaskDetailsResponseExt"]
    GITUTILS["coder-git-utils\napply_git_patch"]
    CODERAPI["coder-api\nSharedAuthProvider"]

    HTTP -.->|"dépend"| BACKEND
    APPLY -.->|"dépend"| GITUTILS
    HTTP -.->|"dépend"| CODERAPI
```

## 6. Diagramme de flux (apply_task → ApplyOutcome)

```mermaid
flowchart LR
    A["apply_task(id, diff_override)"] --> B{"diff_override ?"}
    B -->|"Some(diff)"| D["is_unified_diff ?"]
    B -->|"None"| C["backend.get_task_details(id)\n→ unified_diff()"]
    C --> D
    D -->|"non"| E["ApplyOutcome Error\n(format incompatible)"]
    D -->|"oui"| F["apply_git_patch(ApplyGitRequest\npreflight=false)"]
    F --> G{"exit_code == 0 ?"}
    G -->|"oui"| H["ApplyStatus::Success\napplied=true"]
    G -->|"non, partial"| I["ApplyStatus::Partial\napplied=false"]
    G -->|"non, aucun path"| J["ApplyStatus::Error\napplied=false"]
    H --> K["ApplyOutcome + log si partial/error"]
    I --> K
    J --> K
```

## 7. Diagramme de séquence (list_sibling_attempts)

```mermaid
sequenceDiagram
    participant Caller as "coder-cloud-tasks (CLI)"
    participant HC as "HttpClient"
    participant AT as "Attempts"
    participant BK as "backend::Client"

    Caller->>HC: list_sibling_attempts(task_id, turn_id)
    HC->>AT: Attempts::new(self)
    HC->>AT: list(task_id, turn_id)
    AT->>BK: list_sibling_turns(task_id.0, turn_id)
    BK-->>AT: TurnAttemptsSiblingTurnsResponse
    AT->>AT: turn_attempt_from_map pour chaque sibling_turn
    AT->>AT: sort_by(compare_attempts)
    AT-->>HC: Vec<TurnAttempt>
    HC-->>Caller: Result<Vec<TurnAttempt>>
```

## 8. Points d'attention

- **`append_error_log`** écrit dans `./error.log` (cwd au moment de l'appel) sans rotation ni limite de taille. C'est un mécanisme de debug bas niveau, non intégré à `tracing`. À surveiller dans les environnements de production.
- **`AILIANCE_CODER_STARTING_DIFF`** : variable d'environnement non documentée publiquement, injectée dans le payload de création de tâche comme `pre_apply_patch`. Nom lié au branding « ailiance_coder » visible dans la branche git.
- **Parsing JSON dynamique** dans `Tasks::summary` : le backend peut retourner des structures hétérogènes selon le contexte (format natif vs ChatGPT). L'absence de types Rust stricts pour ces réponses est compensée par une navigation `Value::as_object/as_str/as_f64` défensive.
- **`attempt_status_from_str`** : le cas `"cancelled"` est absent de la liste des cases et retournerait `Pending` via le catch-all `_` — probablement un oubli.
- **`DiffSummary` depuis le diff brut** : le calcul de `diff_summary_from_diff` est un fallback quand `diff_stats` est absent du `status_display`. Il parcourt les lignes du diff unifié directement sans parser les métadonnées git — peut sur/sous-compter selon le format.
- **Tri des `TurnAttempt`** : `compare_attempts` trie par `attempt_placement` (ascendant) puis `created_at` puis `turn_id` en lexicographique. Les attempts sans `attempt_placement` sont placés après ceux qui en ont.
- **`test = false`** dans `Cargo.toml` : la crate n'a pas de suite de tests unitaires propre.
