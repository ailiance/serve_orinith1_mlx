# coder-cloud-tasks-mock-client

> Implémentation factice (`MockClient`) du trait `CloudBackend` pour les tests
> et le développement hors-ligne, avec des données fictives stables et un
> calcul réel des stats de diff via `diffy`.

| | |
|---|---|
| **Couche** | 14 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false`) |

---

## 1. Rôle et responsabilité

`coder-cloud-tasks-mock-client` fournit une implémentation de `CloudBackend`
qui répond à toutes les méthodes du trait **sans aucun appel réseau**. Elle est
utilisée dans les tests d'intégration et dans les modes de développement qui
nécessitent un backend cloud simulé :

- **`list_tasks`** : retourne 2 à 3 tâches fictives selon le filtre `env`
  (`"env-A"`, `"env-B"`, ou globale), avec des stats de diff calculées par
  `diffy` sur les patchs synthétiques.
- **`get_task_summary`** : délègue sur `list_tasks` et cherche par `TaskId`.
- **`get_task_diff`** : retourne un diff unifié synthétique par `TaskId`.
- **`get_task_messages`** / **`get_task_text`** : retournent des messages fixes.
- **`apply_task`** / **`apply_task_preflight`** : retournent toujours
  `ApplyOutcome { applied: true/false, status: Success, … }` sans toucher au
  système de fichiers.
- **`list_sibling_attempts`** : retourne un sibling pour `"T-1000"` uniquement.
- **`create_task`** : génère un id basé sur le timestamp milliseconde.

**Ce que la crate ne fait PAS** : elle ne touche pas le réseau, le disque, ni
`git`. Aucune vérification de cohérence des arguments.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-cloud-tasks-client` — tous les types de l'API (`CloudBackend`,
    `TaskId`, `TaskSummary`, `ApplyOutcome`, `TurnAttempt`, etc.) et alias
    `Result`.
- **Dépendances externes notables** :
  - `async-trait` — macro `#[async_trait]`.
  - `chrono` — `Utc::now()` pour les timestamps fictifs.
  - `diffy` — parsing de patchs unifiés pour compter les lignes ajoutées /
    supprimées dans les diffs synthétiques.
- **Crates dépendantes** : `coder-cloud-tasks`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare `mock` ; réexporte `MockClient`. |
| `mock` | privé (`mod mock`) | `MockClient`, impl `CloudBackend`, helpers `mock_diff_for`, `count_from_unified`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct MockClient` | **pub** | `mock` | Struct unitaire cloneable (`Default`). Implémente `CloudBackend`. |
| `impl Default for MockClient` | **pub** | `mock` | Derivé automatiquement. |
| `impl CloudBackend for MockClient` | **pub** | `mock` | 9 méthodes async toutes présentes. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `MockClient::list_tasks(env, limit, cursor) -> Result<TaskListPage>` | **pub** (async) | `mock` | Varie le jeu de tâches selon `env`. Calcule les stats de diff avec `count_from_unified`. |
| `MockClient::get_task_summary(id) -> Result<TaskSummary>` | **pub** (async) | `mock` | Appelle `list_tasks(None, None, None)` et filtre par `id`. |
| `MockClient::get_task_diff(id) -> Result<Option<String>>` | **pub** (async) | `mock` | Retourne `Some(mock_diff_for(id))`. |
| `MockClient::get_task_messages(_id) -> Result<Vec<String>>` | **pub** (async) | `mock` | Retourne un message fixe. |
| `MockClient::get_task_text(_id) -> Result<TaskText>` | **pub** (async) | `mock` | `TaskText` avec prompt fixe, message fixe, `turn_id = "mock-turn"`, `attempt_placement = Some(0)`, `Completed`. |
| `MockClient::apply_task(id, _diff_override) -> Result<ApplyOutcome>` | **pub** (async) | `mock` | `applied = true`, `Success`, message `"Applied task <id> locally (mock)"`. |
| `MockClient::apply_task_preflight(id, _diff_override) -> Result<ApplyOutcome>` | **pub** (async) | `mock` | `applied = false`, `Success`, message preflight. |
| `MockClient::list_sibling_attempts(task, _turn_id) -> Result<Vec<TurnAttempt>>` | **pub** (async) | `mock` | Pour `"T-1000"` : un sibling avec `attempt_placement = Some(1)`, diff synthétique. Pour les autres : vecteur vide. |
| `MockClient::create_task(env_id, prompt, git_ref, qa_mode, best_of_n) -> Result<CreatedTask>` | **pub** (async) | `mock` | Génère `"task_local_<timestamp_ms>"`. Ignore tous les arguments (marqués `_`). |
| `mock_diff_for(id: &TaskId) -> String` | privé | `mock` | Retourne le diff synthétique pour `"T-1000"`, `"T-1001"` ou le cas général. |
| `count_from_unified(diff: &str) -> (usize, usize)` | privé | `mock` | Compte les lignes ajoutées/supprimées via `diffy::Patch::from_str` ; fallback par parsing manuel si `diffy` échoue. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| (aucune) | — | — | Les données fictives sont définies dans les corps des méthodes et dans `mock_diff_for`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `MockClient` | `mock::MockClient` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_cloud_tasks_mock_client"]
        LIB["lib.rs — pub use MockClient"]
        MOCK["mod mock\nMockClient\nimpl CloudBackend\nmock_diff_for\ncount_from_unified"]
    end

    LIB --> MOCK

    CTCLIENT["coder-cloud-tasks-client\nCloudBackend\nTaskId / TaskSummary / TurnAttempt\nApplyOutcome / CreatedTask / TaskText\nResult / DiffSummary…"]
    DIFFY["diffy\nPatch::from_str\nHunk::lines"]
    CHRONO["chrono\nUtc::now()"]

    MOCK -.->|"impl"| CTCLIENT
    MOCK -.->|"dépend"| DIFFY
    MOCK -.->|"dépend"| CHRONO

    CONSUMER["coder-cloud-tasks\n(tests / mode dev)"]
    CONSUMER -.->|"utilise"| LIB
```

## 6. Diagramme de flux (list_tasks avec calcul de stats)

```mermaid
flowchart LR
    A["list_tasks(env, limit, cursor)"] --> B{"env ?"}
    B -->|"Some(env-A)"| C["rows = [(T-2000, …, Ready)]"]
    B -->|"Some(env-B)"| D["rows = [(T-3000, Ready), (T-3001, Pending)]"]
    B -->|"None ou autre"| E["rows = [(T-1000, Ready), (T-1001, Pending), (T-1002, Ready)]"]

    C --> F["pour chaque row : mock_diff_for(id)"]
    D --> F
    E --> F

    F --> G["count_from_unified(diff)"]
    G -->|"diffy ok"| H["Patch::from_str → compter Insert/Delete"]
    G -->|"diffy ko"| I["parsing manuel ligne par ligne"]
    H --> J["(lines_added, lines_removed)"]
    I --> J
    J --> K["TaskSummary { id, title, status, summary: DiffSummary, … }"]
    K --> L["TaskListPage { tasks, cursor: None }"]
```

## 7. Diagramme de séquence (get_task_summary via list_tasks)

```mermaid
sequenceDiagram
    participant Caller as "coder-cloud-tasks"
    participant MC as "MockClient"

    Caller->>MC: get_task_summary(TaskId("T-1001"))
    MC->>MC: list_tasks(None, None, None)
    MC->>MC: mock_diff_for("T-1000"), mock_diff_for("T-1001"), mock_diff_for("T-1002")
    MC->>MC: count_from_unified pour chaque diff
    MC-->>MC: TaskListPage { tasks: [T-1000, T-1001, T-1002], cursor: None }
    MC->>MC: tasks.into_iter().find(|t| t.id == TaskId("T-1001"))
    MC-->>Caller: Ok(TaskSummary { id: "T-1001", title: "Fix clippy warnings in core", … })
```

## 8. Points d'attention

- **Tâche `T-1000` spéciale** : c'est la seule tâche pour laquelle `list_sibling_attempts` retourne un sibling et `attempt_total = Some(2)`. Les tests qui vérifient le comportement best-of-N doivent utiliser cet identifiant.
- **`limit` et `cursor` ignorés** : `list_tasks` retourne toujours l'ensemble complet pour l'env donné, sans pagination. Ne convient pas aux tests vérifiant le comportement de curseur.
- **`count_from_unified` fallback** : si `diffy::Patch::from_str` échoue (diff malformé), le comptage revient à un parcours naïf. Les lignes `+++`, `---`, `@@` sont exclues du compte.
- **Timestamps `Utc::now()`** : tous les champs `updated_at` et `created_at` sont générés au moment de l'appel. Les tests sensibles à l'ordre temporel doivent le prendre en compte.
- **`create_task` ignore tous ses arguments** : l'id retourné est `"task_local_<ms>"` ; le prompt, le git ref et les options best-of-N sont ignorés. Toute vérification de ces paramètres doit passer par une implémentation mock personnalisée.
- **`test = false`** dans `Cargo.toml` : la crate n'expose pas de tests unitaires propres ; sa validation est assurée par `coder-cloud-tasks`.
