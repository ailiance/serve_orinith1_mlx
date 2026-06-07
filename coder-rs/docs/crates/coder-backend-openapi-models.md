# coder-backend-openapi-models

> Crate de modèles de données générés depuis la spécification OpenAPI du backend
> Coder. Expose les types Rust (`Serialize`/`Deserialize`) représentant les
> réponses de l'API : configuration livrée, tâches cloud, état des rate limits
> et du spend control.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`), tests désactivés (`test = false`) |

---

## 1. Rôle et responsabilité

`coder-backend-openapi-models` est une crate **de données pures** : elle ne
contient aucune logique métier, aucun appel réseau, aucun état global. Son
unique rôle est de fournir des types Rust sérialisables/désérialisables qui
correspondent exactement aux schémas JSON du backend Coder (version OpenAPI
`0.0.1`).

Les types sont regroupés en trois domaines fonctionnels :

- **Configuration livrée** : `ConfigBundleResponse`, `ConfigFileResponse`,
  `DeliveredConfigToml`, `DeliveredRequirementsToml`, `DeliveredTomlFragment` —
  représentent les fichiers de config TOML poussés par l'entreprise vers les
  clients.
- **Tâches cloud** : `CodeTaskDetailsResponse`, `TaskResponse`, `TaskListItem`,
  `PaginatedListTaskListItem`, `ExternalPullRequestResponse`, `GitPullRequest` —
  représentent les tâches de code pilotées par l'IA et leurs pull requests
  associées.
- **Contrôle d'accès/rate limits** : `RateLimitStatusPayload`,
  `RateLimitStatusDetails`, `RateLimitWindowSnapshot`,
  `AdditionalRateLimitDetails`, `CreditStatusDetails`,
  `SpendControlStatusDetails`, `SpendControlLimitDetails`, `PlanType`,
  `RateLimitReachedKind`, `RateLimitReachedType` — représentent l'état des
  limites d'usage et du plan de l'utilisateur.

**Ce que la crate ne fait pas** : elle ne valide pas les invariants métier, ne
fait aucune requête HTTP, et ne transforme pas les données.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `serde` (1, features = ["derive"]) — dérivation `Serialize`/`Deserialize`.
  - `serde_json` (1) — type `Value` utilisé pour les champs de forme libre
    (`comments`, `diff`, `user`, `task_status_display`, etc.).
  - `serde_with` (3) — macro `double_option` pour distinguer `null` JSON de
    l'absence de champ (`Option<Option<T>>`).
- **Crates dépendantes** (qui l'utilisent) : `coder-backend-client`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Attributs crate (`#![allow(clippy::unwrap_used, clippy::expect_used)]`), déclare `pub mod models`. |
| `models` | **pub** | Façade publique : `mod.rs` déclare chaque sous-module `pub(crate)` et réexporte les types via `pub use`. |
| `models::config_bundle_response` | `pub(crate)` | `ConfigBundleResponse` |
| `models::config_file_response` | `pub(crate)` | `ConfigFileResponse` |
| `models::delivered_config_toml` | `pub(crate)` | `DeliveredConfigToml` |
| `models::delivered_requirements_toml` | `pub(crate)` | `DeliveredRequirementsToml` |
| `models::delivered_toml_fragment` | `pub(crate)` | `DeliveredTomlFragment` |
| `models::code_task_details_response` | `pub(crate)` | `CodeTaskDetailsResponse` |
| `models::task_response` | `pub(crate)` | `TaskResponse` |
| `models::external_pull_request_response` | `pub(crate)` | `ExternalPullRequestResponse` |
| `models::git_pull_request` | `pub(crate)` | `GitPullRequest` |
| `models::task_list_item` | `pub(crate)` | `TaskListItem` |
| `models::paginated_list_task_list_item_` | `pub(crate)` | `PaginatedListTaskListItem` |
| `models::additional_rate_limit_details` | `pub(crate)` | `AdditionalRateLimitDetails` |
| `models::rate_limit_status_payload` | `pub(crate)` | `RateLimitStatusPayload`, `PlanType`, `RateLimitReachedKind`, `RateLimitReachedType` |
| `models::rate_limit_status_details` | `pub(crate)` | `RateLimitStatusDetails` |
| `models::rate_limit_window_snapshot` | `pub(crate)` | `RateLimitWindowSnapshot` |
| `models::credit_status_details` | `pub(crate)` | `CreditStatusDetails` |
| `models::spend_control_limit_details` | `pub(crate)` | `SpendControlLimitDetails` |
| `models::spend_control_status_details` | `pub(crate)` | `SpendControlStatusDetails` |

> Les modules de modèles sont déclarés `pub(crate)` dans `mod.rs` ; seuls les
> types sont réexportés `pub` vers l'extérieur.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

Tous les types sont **pub** (réexportés depuis `models`). Dérivations communes :
`Clone`, `Default`, `Debug`, `PartialEq`, `Serialize`, `Deserialize`.

#### Groupe Config

| Symbole | Module | Champs principaux |
|---------|--------|------------------|
| `struct ConfigBundleResponse` | `config_bundle_response` | `config_toml: Option<Option<Box<DeliveredConfigToml>>>`, `requirements_toml: Option<Option<Box<DeliveredRequirementsToml>>>` |
| `struct ConfigFileResponse` | `config_file_response` | `contents: Option<String>`, `sha256: Option<String>`, `updated_at: Option<String>`, `updated_by_user_id: Option<String>` |
| `struct DeliveredConfigToml` | `delivered_config_toml` | `enterprise_managed: Option<Option<Vec<DeliveredTomlFragment>>>` |
| `struct DeliveredRequirementsToml` | `delivered_requirements_toml` | `enterprise_managed: Option<Option<Vec<DeliveredTomlFragment>>>` |
| `struct DeliveredTomlFragment` | `delivered_toml_fragment` | `id: String`, `name: String`, `contents: String` |

#### Groupe Tâches cloud

| Symbole | Module | Champs principaux |
|---------|--------|------------------|
| `struct CodeTaskDetailsResponse` | `code_task_details_response` | `task: Box<TaskResponse>`, `current_user_turn: Option<HashMap<String, Value>>`, `current_assistant_turn: Option<HashMap<String, Value>>`, `current_diff_task_turn: Option<HashMap<String, Value>>` |
| `struct TaskResponse` | `task_response` | `id: String`, `title: String`, `archived: bool`, `external_pull_requests: Vec<ExternalPullRequestResponse>`, `created_at: Option<f64>`, `has_generated_title: Option<bool>`, `current_turn_id: Option<String>`, `has_unread_turn: Option<bool>`, `denormalized_metadata: Option<HashMap<String, Value>>` |
| `struct TaskListItem` | `task_list_item` | `id: String`, `title: String`, `archived: bool`, `has_unread_turn: bool`, `has_generated_title: Option<bool>`, `updated_at: Option<f64>`, `created_at: Option<f64>`, `task_status_display: Option<HashMap<String, Value>>`, `pull_requests: Option<Vec<ExternalPullRequestResponse>>` |
| `struct PaginatedListTaskListItem` | `paginated_list_task_list_item_` | `items: Vec<TaskListItem>`, `cursor: Option<String>` |
| `struct ExternalPullRequestResponse` | `external_pull_request_response` | `id: String`, `assistant_turn_id: String`, `pull_request: Box<GitPullRequest>`, `coder_updated_sha: Option<String>` |
| `struct GitPullRequest` | `git_pull_request` | `number: i32`, `url: String`, `state: String`, `merged: bool`, `mergeable: bool`, et optionnels : `draft`, `title`, `body`, `base`, `head`, `base_sha`, `head_sha`, `merge_commit_sha`, `comments: Option<Value>`, `diff: Option<Value>`, `user: Option<Value>` |

#### Groupe Rate Limits / Spend Control

| Symbole | Module | Champs principaux |
|---------|--------|------------------|
| `struct RateLimitStatusPayload` | `rate_limit_status_payload` | `plan_type: PlanType`, `rate_limit: Option<Option<Box<RateLimitStatusDetails>>>`, `credits: Option<Option<Box<CreditStatusDetails>>>`, `spend_control: Option<Option<Box<SpendControlStatusDetails>>>`, `additional_rate_limits: Option<Option<Vec<AdditionalRateLimitDetails>>>`, `rate_limit_reached_type: Option<Option<RateLimitReachedType>>` |
| `struct RateLimitReachedType` | `rate_limit_status_payload` | `kind: RateLimitReachedKind` (champ sérialisé `"type"`) |
| `enum RateLimitReachedKind` | `rate_limit_status_payload` | `RateLimitReached`, `WorkspaceOwnerCreditsDepleted`, `WorkspaceMemberCreditsDepleted`, `WorkspaceOwnerUsageLimitReached`, `WorkspaceMemberUsageLimitReached`, `Unknown` (default, `other`) |
| `enum PlanType` | `rate_limit_status_payload` | `Guest` (default), `Free`, `Go`, `Plus`, `Pro`, `ProLite`, `FreeWorkspace`, `Team`, `SelfServeBusinessUsageBased`, `Business`, `EnterpriseCbpUsageBased`, `Education`, `Quorum`, `K12`, `Enterprise`, `Edu`, `Unknown` (`other`) |
| `struct RateLimitStatusDetails` | `rate_limit_status_details` | `allowed: bool`, `limit_reached: bool`, `primary_window: Option<Option<Box<RateLimitWindowSnapshot>>>`, `secondary_window: Option<Option<Box<RateLimitWindowSnapshot>>>` |
| `struct RateLimitWindowSnapshot` | `rate_limit_window_snapshot` | `used_percent: i32`, `limit_window_seconds: i32`, `reset_after_seconds: i32`, `reset_at: i32` |
| `struct AdditionalRateLimitDetails` | `additional_rate_limit_details` | `limit_name: String`, `metered_feature: String`, `rate_limit: Option<Option<Box<RateLimitStatusDetails>>>` |
| `struct CreditStatusDetails` | `credit_status_details` | `has_credits: bool`, `unlimited: bool`, `balance: Option<Option<String>>`, `approx_local_messages: Option<Option<Vec<Value>>>`, `approx_cloud_messages: Option<Option<Vec<Value>>>` |
| `struct SpendControlStatusDetails` | `spend_control_status_details` | `reached: bool`, `individual_limit: Option<Option<Box<SpendControlLimitDetails>>>` |
| `struct SpendControlLimitDetails` | `spend_control_limit_details` | `limit: String`, `used: String`, `remaining: String`, `used_percent: i32`, `remaining_percent: i32`, `reset_after_seconds: i32`, `reset_at: i32`, `source: Option<Option<String>>` |

### 4.2 Fonctions et méthodes

Chaque struct expose exactement un constructeur `::new(...)` avec les champs
obligatoires comme paramètres ; les champs optionnels sont initialisés à `None`.

| Signature | Struct | Paramètres obligatoires |
|-----------|--------|------------------------|
| `ConfigBundleResponse::new() -> Self` | `ConfigBundleResponse` | aucun |
| `ConfigFileResponse::new(contents, sha256, updated_at, updated_by_user_id) -> Self` | `ConfigFileResponse` | 4 `Option<String>` |
| `DeliveredConfigToml::new() -> Self` | `DeliveredConfigToml` | aucun |
| `DeliveredRequirementsToml::new() -> Self` | `DeliveredRequirementsToml` | aucun |
| `DeliveredTomlFragment::new(id, name, contents) -> Self` | `DeliveredTomlFragment` | 3 `String` |
| `CodeTaskDetailsResponse::new(task: TaskResponse) -> Self` | `CodeTaskDetailsResponse` | 1 |
| `TaskResponse::new(id, title, archived, external_pull_requests) -> Self` | `TaskResponse` | 4 |
| `TaskListItem::new(id, title, has_generated_title, archived, has_unread_turn) -> Self` | `TaskListItem` | 5 |
| `PaginatedListTaskListItem::new(items) -> Self` | `PaginatedListTaskListItem` | 1 `Vec` |
| `ExternalPullRequestResponse::new(id, assistant_turn_id, pull_request) -> Self` | `ExternalPullRequestResponse` | 3 |
| `GitPullRequest::new(number, url, state, merged, mergeable) -> Self` | `GitPullRequest` | 5 |
| `RateLimitStatusPayload::new(plan_type: PlanType) -> Self` | `RateLimitStatusPayload` | 1 |
| `RateLimitStatusDetails::new(allowed, limit_reached) -> Self` | `RateLimitStatusDetails` | 2 `bool` |
| `RateLimitWindowSnapshot::new(used_percent, limit_window_seconds, reset_after_seconds, reset_at) -> Self` | `RateLimitWindowSnapshot` | 4 `i32` |
| `AdditionalRateLimitDetails::new(limit_name, metered_feature) -> Self` | `AdditionalRateLimitDetails` | 2 `String` |
| `CreditStatusDetails::new(has_credits, unlimited) -> Self` | `CreditStatusDetails` | 2 `bool` |
| `SpendControlStatusDetails::new(reached: bool) -> Self` | `SpendControlStatusDetails` | 1 |
| `SpendControlLimitDetails::new(limit, used, remaining, used_percent, remaining_percent, reset_after_seconds, reset_at) -> Self` | `SpendControlLimitDetails` | 7 |

### 4.3 Constantes / statiques

Aucune constante ni statique dans cette crate.

### 4.4 API publique exportée (`pub use`)

Tous les réexports viennent de `src/models/mod.rs` :

| Réexport | Source |
|----------|--------|
| `ConfigBundleResponse` | `models::config_bundle_response` |
| `ConfigFileResponse` | `models::config_file_response` |
| `DeliveredConfigToml` | `models::delivered_config_toml` |
| `DeliveredRequirementsToml` | `models::delivered_requirements_toml` |
| `DeliveredTomlFragment` | `models::delivered_toml_fragment` |
| `CodeTaskDetailsResponse` | `models::code_task_details_response` |
| `TaskResponse` | `models::task_response` |
| `ExternalPullRequestResponse` | `models::external_pull_request_response` |
| `GitPullRequest` | `models::git_pull_request` |
| `TaskListItem` | `models::task_list_item` |
| `PaginatedListTaskListItem` | `models::paginated_list_task_list_item_` |
| `AdditionalRateLimitDetails` | `models::additional_rate_limit_details` |
| `RateLimitStatusPayload` | `models::rate_limit_status_payload` |
| `PlanType` | `models::rate_limit_status_payload` |
| `RateLimitReachedKind` | `models::rate_limit_status_payload` |
| `RateLimitReachedType` | `models::rate_limit_status_payload` |
| `RateLimitStatusDetails` | `models::rate_limit_status_details` |
| `RateLimitWindowSnapshot` | `models::rate_limit_window_snapshot` |
| `CreditStatusDetails` | `models::credit_status_details` |
| `SpendControlLimitDetails` | `models::spend_control_limit_details` |
| `SpendControlStatusDetails` | `models::spend_control_status_details` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_backend_openapi_models"]
        LIB["lib.rs\n(pub mod models)"]
        subgraph modmod["mod models (pub)"]
            MOD["mod.rs\n(pub use réexports)"]
            subgraph grpconfig["Groupe Config"]
                CBR["ConfigBundleResponse"]
                CFR["ConfigFileResponse"]
                DCT["DeliveredConfigToml"]
                DRT["DeliveredRequirementsToml"]
                DTF["DeliveredTomlFragment"]
            end
            subgraph grptasks["Groupe Tâches cloud"]
                CTDR["CodeTaskDetailsResponse"]
                TR["TaskResponse"]
                TLI["TaskListItem"]
                PLT["PaginatedListTaskListItem"]
                EPR["ExternalPullRequestResponse"]
                GPR["GitPullRequest"]
            end
            subgraph grprl["Groupe Rate Limits"]
                RLSP["RateLimitStatusPayload"]
                RLSD["RateLimitStatusDetails"]
                RLWS["RateLimitWindowSnapshot"]
                ARLD["AdditionalRateLimitDetails"]
                CSD["CreditStatusDetails"]
                SCSD["SpendControlStatusDetails"]
                SCLD["SpendControlLimitDetails"]
                PT["enum PlanType"]
                RRK["enum RateLimitReachedKind"]
                RRT["RateLimitReachedType"]
            end
        end
    end

    LIB --> MOD
    MOD --> grpconfig
    MOD --> grptasks
    MOD --> grprl

    CTDR --> TR
    TR --> EPR
    EPR --> GPR
    TLI --> EPR
    PLT --> TLI
    RLSP --> RLSD
    RLSP --> CSD
    RLSP --> SCSD
    RLSP --> ARLD
    RLSP --> RRT
    RLSP --> PT
    RRT --> RRK
    RLSD --> RLWS
    ARLD --> RLSD
    SCSD --> SCLD
    CBR --> DCT
    CBR --> DRT
    DCT --> DTF
    DRT --> DTF
```

## 6. Diagramme de flux (désérialisation d'un payload de rate limit)

```mermaid
flowchart TD
    A["JSON bytes (réponse HTTP backend)"] --> B["serde_json::from_slice / from_str"]
    B --> C["RateLimitStatusPayload::deserialize"]
    C --> D["plan_type: PlanType (enum avec variante other=Unknown)"]
    C --> E{"rate_limit présent dans JSON ?"}
    E -->|absent| F["None (champ omis)"]
    E -->|null| G["Some(None) via double_option"]
    E -->|objet| H["Some(Some(Box RateLimitStatusDetails))"]
    H --> I["RateLimitStatusDetails::deserialize"]
    I --> J["primary_window / secondary_window\n(même pattern double_option)"]
    J --> K["RateLimitWindowSnapshot"]
    C --> L{"spend_control présent ?"}
    L -->|objet| M["SpendControlStatusDetails"]
    M --> N{"individual_limit présent ?"}
    N -->|objet| O["SpendControlLimitDetails"]
    C --> P{"rate_limit_reached_type présent ?"}
    P -->|objet| Q["RateLimitReachedType { kind: RateLimitReachedKind }"]
    Q --> R["variante connue ou Unknown (other)"]
```

## 7. Diagramme de séquence (cycle de régénération et consommation)

```mermaid
sequenceDiagram
    participant OAS as Schéma OpenAPI (backend)
    participant Gen as openapi-generator-tech
    participant Crate as coder-backend-openapi-models
    participant Mod as models/mod.rs
    participant Client as coder-backend-client

    OAS->>Gen: openapi spec 0.0.1
    Gen->>Crate: génère src/models/*.rs
    Gen->>Mod: écrit les pub use (liste triée)
    note over Crate: mod.rs commentaire:\n"Curated minimal export list\nfor current workspace usage"
    Crate-->>Client: types pub via use coder_backend_openapi_models::models::*
    Client->>Client: reqwest GET /api/rate-limit-status
    Client->>Crate: serde_json::from_str::<RateLimitStatusPayload>(&body)
    Crate-->>Client: Ok(RateLimitStatusPayload { ... })
    Client->>Client: inspecte plan_type, rate_limit, credits...
```

## 8. Points d'attention

- **Code généré par openapi-generator-tech** : l'en-tête `Generated by:
  https://openapi-generator.tech` est présent dans **tous** les fichiers de
  modèles. Le commentaire dans `mod.rs` précise cependant que la liste
  d'exports est désormais **maintenue manuellement** (« Curated minimal export
  list »), ce qui signifie que la régénération automatique nécessite de
  resynchroniser `mod.rs` manuellement.

- **`#![allow(clippy::unwrap_used, clippy::expect_used)]`** dans `lib.rs` :
  exemption explicite des lints workspace, documentée dans `Cargo.toml`
  (`# Important: generated code often violates our workspace lints`). Cette
  exception est nécessaire car le générateur produit du code qui peut utiliser
  `unwrap`/`expect`. Ne pas la supprimer sans auditer les modèles générés.

- **Pattern `Option<Option<T>>` avec `serde_with::double_option`** : utilisé
  systématiquement pour les champs nullable-et-omissibles. `None` = champ
  absent du JSON (`skip_serializing_if = "Option::is_none"`), `Some(None)` =
  champ présent avec valeur `null`. Ce pattern est non-intuitif mais nécessaire
  pour distinguer les deux cas côté backend.

- **Champs de forme libre (`serde_json::Value`)** : plusieurs champs
  (`comments`, `diff`, `user` dans `GitPullRequest` ; `current_user_turn`,
  `current_assistant_turn`, `current_diff_task_turn` dans
  `CodeTaskDetailsResponse` ; `task_status_display` dans `TaskListItem` ;
  `denormalized_metadata` dans `TaskResponse`) sont typés `Value` ou
  `HashMap<String, Value>`. Cela reflète des schémas backend non-stabilisés ou
  volontairement flexibles.

- **Enum `PlanType` et `RateLimitReachedKind` avec variante `other`** : les
  deux enums utilisent `#[serde(other)]` sur la variante `Unknown`, ce qui
  garantit la rétrocompatibilité si le backend ajoute de nouveaux types de plan
  ou de raison de blocage. `PlanType` est `Default = Guest`.

- **Aucun test** (`test = false` dans `Cargo.toml`) : la validité des modèles
  est vérifiée uniquement par les tests d'intégration de `coder-backend-client`
  qui les consomme. Un test de désérialisation de fixtures JSON serait utile
  pour détecter les régressions lors des régénérations.

- **`Box<T>` sur les champs récursifs ou volumineux** : utilisé pour
  `TaskResponse` dans `CodeTaskDetailsResponse`, `GitPullRequest` dans
  `ExternalPullRequestResponse`, etc. Évite une allocation de pile excessive
  pour les types imbriqués.

- **Nom de fichier `paginated_list_task_list_item_.rs`** : le suffixe `_`
  est un artefact de l'OpenAPI generator (collision de nommage ou convention
  interne). À ne pas renommer sans mettre à jour `mod.rs`.
