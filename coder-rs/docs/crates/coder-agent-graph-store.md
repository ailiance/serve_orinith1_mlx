# coder-agent-graph-store

> Abstraction de stockage pour la topologie parent/enfant des agents
> multi-threads : trait `AgentGraphStore`, implémentation SQLite locale via
> `coder-state`, types d'arêtes et gestion d'erreurs.

| | |
|---|---|
| **Couche** | 7 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-agent-graph-store` modélise le graphe orienté acyclique (DAG) des
threads d'agents spawned : chaque arête relie un thread parent à un thread
enfant et porte un statut de cycle de vie (`Open` ou `Closed`).

Responsabilités :

- **`AgentGraphStore`** : trait async `Send + Sync` définissant les quatre
  opérations sur le graphe (upsert d'arête, mise à jour de statut, liste des
  enfants directs, liste des descendants en largeur d'abord).
- **`LocalAgentGraphStore`** : implémentation concrète utilisant un
  `Arc<StateRuntime>` (SQLite local de `coder-state`), avec mapping de statut
  entre les types de la crate et ceux de `coder-state`.
- **`ThreadSpawnEdgeStatus`** : enum `Open` / `Closed`, sérialisable en
  snake_case JSON.
- **`AgentGraphStoreError`** / **`AgentGraphStoreResult`** : types d'erreur
  unifiés via `thiserror`.

**Frontières** : la crate ne gère pas la logique d'orchestration des agents,
ne connaît pas le contenu des threads, et ne pilote pas les transitions de
statut — elle persiste uniquement les arêtes telles qu'on les lui communique.

**Statut d'utilisation** : aucun dépendant direct n'est recensé dans le
workspace au moment de cette documentation. La crate est un composant
d'infrastructure en attente d'intégration (ou récemment découplé).

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-protocol` — `ThreadId`
  - `coder-state` — `StateRuntime`, `DirectionalThreadSpawnEdgeStatus`
- **Dépendances externes notables** :
  - `async-trait` — macro `#[async_trait]` pour les méthodes async dans les traits
  - `serde` — `Serialize`/`Deserialize` sur `ThreadSpawnEdgeStatus`
  - `thiserror` — dérivation `#[derive(thiserror::Error)]` sur `AgentGraphStoreError`
  - `tokio` (dev, features `macros`, `rt-multi-thread`) — runtime async pour les tests
- **Crates dépendantes** : **aucune** — crate feuille côté consommateurs.
  Point de vigilance : signaler ce fait aux mainteneurs.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les quatre modules privés, réexporte l'API publique. |
| `error` | privé | `AgentGraphStoreError`, `AgentGraphStoreResult`. |
| `store` | privé | Trait `AgentGraphStore` avec ses quatre méthodes async. |
| `types` | privé | `ThreadSpawnEdgeStatus` + tests de sérialisation. |
| `local` | privé | `LocalAgentGraphStore`, mapping vers `coder-state`, tests d'intégration async. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum AgentGraphStoreError` | **pub** | `error` | `InvalidRequest { message }` et `Internal { message }`. Dérive `Debug`, `thiserror::Error`. |
| `type AgentGraphStoreResult<T>` | **pub** | `error` | Alias `Result<T, AgentGraphStoreError>`. |
| `trait AgentGraphStore` | **pub** | `store` | Contrat async `Send + Sync` des opérations sur le graphe. |
| `enum ThreadSpawnEdgeStatus` | **pub** | `types` | `Open` — enfant vivant ou resumable ; `Closed` — enfant fermé. Dérive `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Serialize`, `Deserialize` (snake_case). |
| `struct LocalAgentGraphStore` | **pub** | `local` | Wraps `Arc<StateRuntime>`. Dérive `Clone`. Implémente `Debug` manuellement (affiche `coder_home`). |
| `impl LocalAgentGraphStore` | pub | `local` | `new(state_db: Arc<StateRuntime>) -> Self`. |
| `impl AgentGraphStore for LocalAgentGraphStore` | pub | `local` | Délègue à `StateRuntime`, mappe les statuts via `to_state_status`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `AgentGraphStore::upsert_thread_spawn_edge(parent, child, status) -> Result<()>` | **pub** (trait) | `store` | Insère ou remplace l'arête parent → enfant avec le statut donné. |
| `AgentGraphStore::set_thread_spawn_edge_status(child, status) -> Result<()>` | **pub** (trait) | `store` | Met à jour uniquement le statut de l'arête entrante de l'enfant. No-op si l'enfant est absent. |
| `AgentGraphStore::list_thread_spawn_children(parent, status_filter) -> Result<Vec<ThreadId>>` | **pub** (trait) | `store` | Liste les enfants directs. Filtrage optionnel par statut. Ordre stable. |
| `AgentGraphStore::list_thread_spawn_descendants(root, status_filter) -> Result<Vec<ThreadId>>` | **pub** (trait) | `store` | Parcours BFS des descendants. Le filtre s'applique aux arêtes traversées (pas seulement aux feuilles). |
| `LocalAgentGraphStore::new(state_db: Arc<StateRuntime>) -> Self` | **pub** | `local` | Constructeur. |
| `to_state_status(status: ThreadSpawnEdgeStatus) -> coder_state::DirectionalThreadSpawnEdgeStatus` | privé | `local` | Convertit entre les deux enums de statut. |
| `internal_error(err: impl fmt::Display) -> AgentGraphStoreError` | privé | `local` | Construit `AgentGraphStoreError::Internal` depuis n'importe quel affichable. |
| `thread_id(suffix: u128) -> ThreadId` (test) | privé | `local` | Helper de test pour construire des `ThreadId` déterministes. |
| `state_runtime() -> TestRuntime` (test) | privé | `local` | Crée un `StateRuntime` temporaire pour les tests. |

### 4.3 Constantes / statiques

Aucune constante ou statique.

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `AgentGraphStoreError` | `error::AgentGraphStoreError` |
| `AgentGraphStoreResult` | `error::AgentGraphStoreResult` |
| `LocalAgentGraphStore` | `local::LocalAgentGraphStore` |
| `AgentGraphStore` | `store::AgentGraphStore` |
| `ThreadSpawnEdgeStatus` | `types::ThreadSpawnEdgeStatus` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_agent_graph_store"]
        LIB["lib.rs (pub use)"]
        ERR["mod error\nAgentGraphStoreError\nAgentGraphStoreResult"]
        STORE["mod store\ntrait AgentGraphStore"]
        TYPES["mod types\nThreadSpawnEdgeStatus"]
        LOCAL["mod local\nLocalAgentGraphStore\nto_state_status"]
        LIB --> ERR
        LIB --> STORE
        LIB --> TYPES
        LIB --> LOCAL
        LOCAL -->|"impl AgentGraphStore"| STORE
        LOCAL -->|"utilise"| TYPES
        LOCAL -->|"utilise"| ERR
    end

    LOCAL -->|"StateRuntime"| STATE["coder-state"]
    STORE -->|"ThreadId"| PROT["coder-protocol"]
    TYPES -.->|"Serialize/Deserialize"| SERDE["serde"]
    ERR -.->|"thiserror::Error"| THERR["thiserror"]
```

## 6. Diagramme de flux (parcours BFS des descendants avec filtre)

```mermaid
flowchart TD
    A["list_thread_spawn_descendants(root, status_filter)"] --> B{"status_filter\npresent ?"}
    B -->|"Some(status)"| C["StateRuntime::list_thread_spawn_descendants_with_status\nroot, to_state_status(status)"]
    B -->|"None"| D["StateRuntime::list_thread_spawn_descendants\nroot"]
    C --> E{"Ok(ids) ?"}
    D --> E
    E -->|"Err"| F["internal_error(err)\nAgentGraphStoreError::Internal"]
    E -->|"Ok"| G["Vec<ThreadId> BFS ordonné"]
```

## 7. Diagramme de séquence (upsert puis fermeture d'une arête)

```mermaid
sequenceDiagram
    participant O as Orchestrateur
    participant S as LocalAgentGraphStore
    participant DB as StateRuntime (SQLite)

    O->>S: upsert_thread_spawn_edge(parent, child, Open)
    S->>DB: upsert_thread_spawn_edge(parent, child, DirectionalOpen)
    DB-->>S: Ok(())
    S-->>O: Ok(())

    O->>S: set_thread_spawn_edge_status(child, Closed)
    S->>DB: set_thread_spawn_edge_status(child, DirectionalClosed)
    DB-->>S: Ok(())
    S-->>O: Ok(())

    O->>S: list_thread_spawn_children(parent, Some(Open))
    S->>DB: list_thread_spawn_children_with_status(parent, DirectionalOpen)
    DB-->>S: vec[] (enfant maintenant ferme)
    S-->>O: Ok(vec[])

    O->>S: list_thread_spawn_children(parent, Some(Closed))
    S->>DB: list_thread_spawn_children_with_status(parent, DirectionalClosed)
    DB-->>S: vec[child]
    S-->>O: Ok(vec[child])
```

## 8. Points d'attention

- **Aucun dépendant recensé** : cette crate n'est consommée par aucune autre
  crate du workspace au moment de la documentation. Elle est soit en cours
  d'intégration, soit un résidu de refactoring. Les mainteneurs devraient
  vérifier si elle doit être connectée à `coder-core` ou à un orchestrateur
  d'agents.
- **Mapping de statut redondant** : `ThreadSpawnEdgeStatus` et
  `coder_state::DirectionalThreadSpawnEdgeStatus` sont deux enums isomorphes.
  `to_state_status` les maintient synchronisés manuellement — tout ajout d'une
  variante dans l'un devra être répercuté dans l'autre.
- **`AgentGraphStoreError::InvalidRequest` non utilisé dans le code actuel** :
  seul `Internal` est instancié via `internal_error`. La variante `InvalidRequest`
  est prévue pour des validations futures côté appelant.
- **Ordre BFS garanti par `coder-state`** : les tests valident que les
  descendants sont retournés par profondeur puis par `ThreadId` — ce comportement
  dépend de l'implémentation SQL sous-jacente, non de cette crate.
- **Pas d'`unsafe`**. Les `expect` dans les tests sont volontaires et couverts
  par des messages explicites.
- **`async-trait`** : l'utilisation de la macro `#[async_trait]` implique une
  allocation par appel (`Box<dyn Future>`). Acceptable pour des opérations I/O,
  mais à surveiller si des chemins critiques nécessitent une performance maximale.
