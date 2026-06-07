# coder-core-api

> Façade d'agrégation de l'API publique de gestion de threads : réexporte en un
> point d'entrée unique tous les symboles nécessaires pour instancier et piloter
> un `ThreadManager` Coder, sans exposer les détails d'implémentation des crates
> internes.

| | |
|---|---|
| **Couche** | 22 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false`) |

---

## 1. Rôle et responsabilité

`coder-core-api` est une **crate façade** (ou _re-export crate_) : elle ne
contient aucune logique propre. Son seul fichier source (`src/lib.rs`, ~79 LOC)
est intégralement constitué de `pub use` qui aspirent les symboles publics de
treize crates internes et les réexposent à plat sous un seul espace de noms.

**Pourquoi cette façade existe-t-elle ?**

- **Isolation** : les consommateurs (notamment `coder-thread-manager-sample`)
  n'ont besoin de déclarer qu'une seule dépendance (`coder-core-api`) au lieu
  de treize.
- **Surface stable** : les réorganisations internes des crates sources ne
  cassent pas les callers tant que la façade reste à jour.
- **Point de contrôle** : le commentaire dans le `Cargo.toml` de
  `coder-thread-manager-sample` le formule explicitement — toute nouvelle
  surface Coder doit passer par cette façade plutôt que d'ajouter des
  dépendances directes dans les exemples/outils.

**Ce que la crate ne fait PAS** : elle ne définit aucun type, n'exécute aucune
logique, et n'expose aucune macro. Elle n'a pas de tests (`test = false`).

Le lint `#![deny(private_bounds, private_interfaces, unreachable_pub)]` est
activé pour garantir que tout symbole réexporté est effectivement atteignable
depuis l'extérieur.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace — sources des réexports) :
  - `coder-analytics` — `AnalyticsEventsClient`
  - `coder-app-server-protocol` — `ServerNotification`, `item_event_to_server_notification`
  - `coder-arg0` — `Arg0DispatchPaths`, `arg0_dispatch_or_else`
  - `coder-config` — `ConfigLayerStack`, types de configuration (`ProjectConfig`,
    `RealtimeAudioConfig`, `RealtimeConfig`, `AuthCredentialsStoreMode`,
    `History`, `MemoriesConfig`, `ModelAvailabilityNuxConfig`, `Notice`,
    `OAuthCredentialsStoreMode`, `OtelConfig`, `SessionPickerViewMode`,
    `ToolSuggestConfig`, `TuiKeymap`, `TuiNotificationSettings`, `TuiPetAnchor`,
    `UriBasedFileOpener`)
  - `coder-core` — `CoderThread`, `ForkSnapshot`, `McpManager`, `NewThread`,
    `StartThreadOptions`, `StateDbHandle`, `ThreadManager`, `ThreadShutdownReport`,
    types de config core, `init_state_db`, `resolve_installation_id`,
    `SkillsManager`, `thread_store_from_config`
  - `coder-exec-server` — `EnvironmentManager`, `ExecServerRuntimePaths`
  - `coder-extension-api` — `empty_extension_registry`
  - `coder-features` — `Feature`, `Features`
  - `coder-login` — `AuthManager`, `set_default_originator`
  - `coder-model-provider-info` — `OPENAI_PROVIDER_ID`, `built_in_model_providers`
  - `coder-models-manager` — `RefreshStrategy`, `SharedModelsManager`
  - `coder-protocol` — `ThreadId`, nombreux types de configuration et de protocole
  - `coder-utils-absolute-path` — `AbsolutePathBuf`
- **Dépendances externes notables** : aucune (pas de crate externe directe).
- **Crates dépendantes** (qui l'utilisent) :
  `coder-thread-manager-sample` (exemple référence, dépendance unique intentionnelle).

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier source. Intégralement constitué de `pub use` et du lint de module. Aucun sous-module. |

## 4. Inventaire complet (pub + privé)

Cette crate ne définit aucun symbole propre. Tous les items sont des réexports.

### 4.1 Types (structs / enums / traits / impls)

_Aucun type défini dans cette crate._ Voir §4.4 pour les réexports.

### 4.2 Fonctions et méthodes

_Aucune fonction définie dans cette crate._ Voir §4.4 pour les réexports.

### 4.3 Constantes / statiques

_Aucune constante définie dans cette crate._ Voir §4.4 pour les réexports.

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `AnalyticsEventsClient` | `coder_analytics::AnalyticsEventsClient` |
| `ServerNotification` | `coder_app_server_protocol::ServerNotification` |
| `item_event_to_server_notification` | `coder_app_server_protocol::item_event_to_server_notification` |
| `Arg0DispatchPaths` | `coder_arg0::Arg0DispatchPaths` |
| `arg0_dispatch_or_else` | `coder_arg0::arg0_dispatch_or_else` |
| `ConfigLayerStack` | `coder_config::ConfigLayerStack` |
| `ProjectConfig` | `coder_config::config_toml::ProjectConfig` |
| `RealtimeAudioConfig` | `coder_config::config_toml::RealtimeAudioConfig` |
| `RealtimeConfig` | `coder_config::config_toml::RealtimeConfig` |
| `AuthCredentialsStoreMode` | `coder_config::types::AuthCredentialsStoreMode` |
| `History` | `coder_config::types::History` |
| `MemoriesConfig` | `coder_config::types::MemoriesConfig` |
| `ModelAvailabilityNuxConfig` | `coder_config::types::ModelAvailabilityNuxConfig` |
| `Notice` | `coder_config::types::Notice` |
| `OAuthCredentialsStoreMode` | `coder_config::types::OAuthCredentialsStoreMode` |
| `OtelConfig` | `coder_config::types::OtelConfig` |
| `SessionPickerViewMode` | `coder_config::types::SessionPickerViewMode` |
| `ToolSuggestConfig` | `coder_config::types::ToolSuggestConfig` |
| `TuiKeymap` | `coder_config::types::TuiKeymap` |
| `TuiNotificationSettings` | `coder_config::types::TuiNotificationSettings` |
| `TuiPetAnchor` | `coder_config::types::TuiPetAnchor` |
| `UriBasedFileOpener` | `coder_config::types::UriBasedFileOpener` |
| `CoderThread` | `coder_core::CoderThread` |
| `ForkSnapshot` | `coder_core::ForkSnapshot` |
| `McpManager` | `coder_core::McpManager` |
| `NewThread` | `coder_core::NewThread` |
| `StartThreadOptions` | `coder_core::StartThreadOptions` |
| `StateDbHandle` | `coder_core::StateDbHandle` |
| `ThreadManager` | `coder_core::ThreadManager` |
| `ThreadShutdownReport` | `coder_core::ThreadShutdownReport` |
| `Config` | `coder_core::config::Config` |
| `Constrained` | `coder_core::config::Constrained` |
| `GhostSnapshotConfig` | `coder_core::config::GhostSnapshotConfig` |
| `MultiAgentV2Config` | `coder_core::config::MultiAgentV2Config` |
| `Permissions` | `coder_core::config::Permissions` |
| `TerminalResizeReflowConfig` | `coder_core::config::TerminalResizeReflowConfig` |
| `ThreadStoreConfig` | `coder_core::config::ThreadStoreConfig` |
| `find_coder_home` | `coder_core::config::find_coder_home` |
| `init_state_db` | `coder_core::init_state_db` |
| `resolve_installation_id` | `coder_core::resolve_installation_id` |
| `SkillsManager` | `coder_core::skills::SkillsManager` |
| `thread_store_from_config` | `coder_core::thread_store_from_config` |
| `EnvironmentManager` | `coder_exec_server::EnvironmentManager` |
| `ExecServerRuntimePaths` | `coder_exec_server::ExecServerRuntimePaths` |
| `empty_extension_registry` | `coder_extension_api::empty_extension_registry` |
| `Feature` | `coder_features::Feature` |
| `Features` | `coder_features::Features` |
| `AuthManager` | `coder_login::AuthManager` |
| `set_default_originator` | `coder_login::default_client::set_default_originator` |
| `OPENAI_PROVIDER_ID` | `coder_model_provider_info::OPENAI_PROVIDER_ID` |
| `built_in_model_providers` | `coder_model_provider_info::built_in_model_providers` |
| `RefreshStrategy` | `coder_models_manager::manager::RefreshStrategy` |
| `SharedModelsManager` | `coder_models_manager::manager::SharedModelsManager` |
| `ThreadId` | `coder_protocol::ThreadId` |
| `AltScreenMode` | `coder_protocol::config_types::AltScreenMode` |
| `ApprovalsReviewer` | `coder_protocol::config_types::ApprovalsReviewer` |
| `AutoCompactTokenLimitScope` | `coder_protocol::config_types::AutoCompactTokenLimitScope` |
| `CollaborationModeMask` | `coder_protocol::config_types::CollaborationModeMask` |
| `ShellEnvironmentPolicy` | `coder_protocol::config_types::ShellEnvironmentPolicy` |
| `WebSearchMode` | `coder_protocol::config_types::WebSearchMode` |
| `DynamicToolSpec` | `coder_protocol::dynamic_tools::DynamicToolSpec` |
| `CoderResult` | `coder_protocol::error::Result` |
| `PermissionProfile` | `coder_protocol::models::PermissionProfile` |
| `ModelPreset` | `coder_protocol::openai_models::ModelPreset` |
| `AskForApproval` | `coder_protocol::protocol::AskForApproval` |
| `EventMsg` | `coder_protocol::protocol::EventMsg` |
| `InitialHistory` | `coder_protocol::protocol::InitialHistory` |
| `McpServerRefreshConfig` | `coder_protocol::protocol::McpServerRefreshConfig` |
| `Op` | `coder_protocol::protocol::Op` |
| `SessionConfiguredEvent` | `coder_protocol::protocol::SessionConfiguredEvent` |
| `SessionSource` | `coder_protocol::protocol::SessionSource` |
| `TurnEnvironmentSelection` | `coder_protocol::protocol::TurnEnvironmentSelection` |
| `W3cTraceContext` | `coder_protocol::protocol::W3cTraceContext` |
| `UserInput` | `coder_protocol::user_input::UserInput` |
| `AbsolutePathBuf` | `coder_utils_absolute_path::AbsolutePathBuf` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    FACADE["coder-core-api\n(lib.rs — 100% pub use)"]

    FACADE -->|réexporte| CA["coder-analytics\nAnalyticsEventsClient"]
    FACADE -->|réexporte| CAP["coder-app-server-protocol\nServerNotification\nitem_event_to_server_notification"]
    FACADE -->|réexporte| ARG["coder-arg0\nArg0DispatchPaths\narg0_dispatch_or_else"]
    FACADE -->|réexporte| CFG["coder-config\nConfigLayerStack + 13 types"]
    FACADE -->|réexporte| CORE["coder-core\nThreadManager, CoderThread\nNewThread, Config, ..."]
    FACADE -->|réexporte| EXEC["coder-exec-server\nEnvironmentManager\nExecServerRuntimePaths"]
    FACADE -->|réexporte| EXT["coder-extension-api\nempty_extension_registry"]
    FACADE -->|réexporte| FEAT["coder-features\nFeature, Features"]
    FACADE -->|réexporte| LOGIN["coder-login\nAuthManager\nset_default_originator"]
    FACADE -->|réexporte| MPI["coder-model-provider-info\nOPENAI_PROVIDER_ID\nbuilt_in_model_providers"]
    FACADE -->|réexporte| MM["coder-models-manager\nRefreshStrategy\nSharedModelsManager"]
    FACADE -->|réexporte| PROTO["coder-protocol\nThreadId, Op, EventMsg\nUserInput, Config types..."]
    FACADE -->|réexporte| AP["coder-utils-absolute-path\nAbsolutePathBuf"]

    TMS["coder-thread-manager-sample\n(seul consommateur déclaré)"] -->|dépend de| FACADE
```

## 6. Diagramme de flux (utilisation par un consommateur)

```mermaid
flowchart LR
    A["Consommateur\n(ex. thread-manager-sample)"] -->|"use coder_core_api::ThreadManager"| B["coder-core-api\n(façade)"]
    B -->|résout vers| C["coder_core::ThreadManager"]
    A -->|"use coder_core_api::Config"| B
    B -->|résout vers| D["coder_core::config::Config"]
    A -->|"use coder_core_api::AuthManager"| B
    B -->|résout vers| E["coder_login::AuthManager"]
    A -->|"use coder_core_api::AbsolutePathBuf"| B
    B -->|résout vers| F["coder_utils_absolute_path::AbsolutePathBuf"]
```

## 7. Diagramme de séquence (initialisation d'un ThreadManager via la façade)

```mermaid
sequenceDiagram
    participant App as "Consommateur"
    participant API as "coder_core_api (façade)"
    participant Core as "coder_core::ThreadManager"
    participant Login as "coder_login::AuthManager"
    participant Exec as "coder_exec_server::EnvironmentManager"

    App->>API: find_coder_home()
    API->>Core: coder_core::config::find_coder_home()
    Core-->>App: AbsolutePathBuf

    App->>API: init_state_db(&config)
    API->>Core: coder_core::init_state_db(...)
    Core-->>App: StateDbHandle

    App->>API: AuthManager::shared_from_config(...)
    API->>Login: AuthManager::shared_from_config(...)
    Login-->>App: AuthManager

    App->>API: EnvironmentManager::from_coder_home(...)
    API->>Exec: EnvironmentManager::from_coder_home(...)
    Exec-->>App: EnvironmentManager

    App->>API: ThreadManager::new(...)
    API->>Core: ThreadManager::new(...)
    Core-->>App: ThreadManager

    App->>API: thread_manager.start_thread(config)
    API->>Core: ThreadManager::start_thread(...)
    Core-->>App: NewThread { thread_id, thread, ... }
```

## 8. Points d'attention

- **Façade pure, zéro logique** : toute modification de comportement doit être
  apportée dans les crates sources. `coder-core-api` ne doit jamais introduire
  de logique, de type propre ou de test.

- **Contrainte de dépendance unique** : le `Cargo.toml` de
  `coder-thread-manager-sample` commente explicitement que `coder-core-api`
  doit rester la **seule** dépendance Coder de cet exemple. Toute nouvelle
  surface doit être ajoutée à la façade, pas en dépendance directe dans le
  binaire exemple.

- **Lint `unreachable_pub`** : le deny garantit qu'un réexport pointant vers un
  item non-public dans la crate source échoue à la compilation plutôt que de
  passer silencieusement. C'est la principale garde-fou de cohérence de la
  façade.

- **Pas de tests ni de doctests** (`test = false`, `doctest = false`) : la
  crate n'est pas testée indépendamment. La couverture fonctionnelle dépend
  entièrement des tests des crates sources.

- **Évolutivité** : la façade regroupe 13 crates internes et exporte ~75
  symboles. À chaque ajout de dépendance dans une crate consommatrice, vérifier
  si le symbole nécessaire n'est pas déjà accessible via `coder-core-api` avant
  d'ajouter une dépendance directe.

- **`CoderResult`** est un alias de `coder_protocol::error::Result` — son nom
  différent du type source (`Result`) permet d'éviter la collision avec
  `std::result::Result` chez les consommateurs.
