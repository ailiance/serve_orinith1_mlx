# coder-guardian

> Extension du cycle de vie des threads pour l'agent guardian : capture
> l'identifiant du thread parent au démarrage et expose une interface de
> spawn de sous-agents délégué au host.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false`) |

---

## 1. Rôle et responsabilité

`coder-guardian` implémente l'extension du framework `coder-extension-api`
pour le composant guardian. À chaque démarrage de thread d'agent, elle :

1. Capture l'identifiant du thread courant (`level_id`) et le stocke comme
   `forked_from_thread_id` dans le `ThreadStore`.
2. Fournit une interface `spawn_subagent` générique qui délègue au
   `AgentSpawner` fourni par le host lors de la construction.

La crate ne contient aucune logique guardian métier : elle est un **pont
générique** entre le framework d'extension et le host (typiquement
`coder-app-server`) qui fournit la logique de spawn réelle.

Ce que la crate ne fait **pas** : elle ne gère pas d'état de conversation,
ne prend pas de décisions guardian, n'écrit aucun fichier, et n'expose aucune
route HTTP.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-core` — type `Config` (utilisé comme paramètre de type générique
    de `ThreadLifecycleContributor`).
  - `coder-extension-api` — traits `AgentSpawnFuture`, `AgentSpawner`,
    `ExtensionRegistryBuilder`, `ThreadLifecycleContributor`, `ThreadStartInput`.
  - `coder-protocol` — `ThreadId`.
- **Dépendances externes notables** :
  - `async-trait` — macro pour les traits async (`ThreadLifecycleContributor`).
- **Crates dépendantes** (qui l'utilisent) :
  `coder-app-server`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier source. Contient tous les types, impls et la fonction d'installation. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct GuardianExtension<S>` | **pub** | racine | Wrapper générique sur un `AgentSpawner S`. Champ privé `agent_spawner: S`. |
| `struct GuardianThreadContext` | **pub** | racine | Contexte thread-local stocké dans le `ThreadStore`. Champ privé `forked_from_thread_id: ThreadId`. Derive `Clone, Copy, Debug`. |
| `impl<S> GuardianExtension<S>` | **pub** | racine | Méthodes `new` et `spawn_subagent`. |
| `impl<S> GuardianExtension<S> where S: Send + Sync` | **pub** (via trait) | racine | Implémentation de `ThreadLifecycleContributor<Config>` : `on_thread_start` capture le `level_id` et insère un `GuardianThreadContext` dans le `ThreadStore`. |
| `impl GuardianThreadContext` | **pub** | racine | Accesseur `forked_from_thread_id()`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `GuardianExtension::new(agent_spawner: S) -> Self` | **pub** | racine | Constructeur : enveloppe le spawner fourni par le host. |
| `GuardianExtension::spawn_subagent<'a, R>(&'a self, forked_from_thread_id: ThreadId, request: R) -> AgentSpawnFuture<'a, S::Spawned, S::Error>` où `S: AgentSpawner<R>` | **pub** | racine | Délègue le spawn d'un sous-agent au `AgentSpawner` interne. |
| `GuardianThreadContext::forked_from_thread_id(&self) -> ThreadId` | **pub** | racine | Retourne le `ThreadId` capturé au démarrage du thread. |
| `GuardianExtension::on_thread_start(&self, input: ThreadStartInput<'_, Config>)` | **pub** (via trait `async_trait`) | racine | Tente de parser `input.thread_store.level_id()` en `ThreadId` ; si succès, insère `GuardianThreadContext` dans le store. Silencieux en cas d'échec de parsing. |
| `install<S>(registry: &mut ExtensionRegistryBuilder<Config>, agent_spawner: S)` où `S: Send + Sync + 'static` | **pub** | racine | Crée un `GuardianExtension` et l'enregistre comme `thread_lifecycle_contributor` dans le registry. |

### 4.3 Constantes / statiques

Aucune constante propre dans cette crate.

### 4.4 API publique exportée (`pub use`)

Aucun réexport : les symboles publics sont définis directement dans `lib.rs`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_guardian (lib.rs)"]
        GE["GuardianExtension S\nnew() / spawn_subagent()"]
        GTC["GuardianThreadContext\nforked_from_thread_id: ThreadId"]
        INSTALL["install(registry, spawner)"]
        TLC["impl ThreadLifecycleContributor\non_thread_start()"]

        GE --> TLC
        TLC --> GTC
        INSTALL --> GE
    end

    GE -->|"S: AgentSpawner"| SPAWN["coder_extension_api::AgentSpawner"]
    TLC -->|"ThreadStartInput / ThreadStore"| EXTAPI["coder_extension_api::ThreadLifecycleContributor"]
    GTC -->|"ThreadId"| PROT["coder_protocol::ThreadId"]
    INSTALL -->|"ExtensionRegistryBuilder Config"| REGBUILD["coder_extension_api::ExtensionRegistryBuilder"]
    TLC -->|"Config"| CORE["coder_core::config::Config"]
```

## 6. Diagramme de flux (démarrage d'un thread d'agent)

```mermaid
flowchart TD
    A["Framework démarre un nouveau thread d'agent"] --> B["on_thread_start(input)"]
    B --> C["ThreadId::from_string(input.thread_store.level_id())"]
    C --> D{"parsing réussi ?"}
    D -->|"non"| E["retourne silencieusement (pas d'insertion)"]
    D -->|"oui"| F["GuardianThreadContext { forked_from_thread_id }"]
    F --> G["input.thread_store.insert(ctx)"]
    G --> H["contexte disponible pour le guardian via ThreadStore"]
```

## 7. Diagramme de séquence (spawn d'un sous-agent guardian)

```mermaid
sequenceDiagram
    participant Guardian as "Logique guardian (dans le host)"
    participant GE as "GuardianExtension"
    participant GTC as "GuardianThreadContext (ThreadStore)"
    participant Spawner as "AgentSpawner (host)"

    Guardian->>GTC: lit forked_from_thread_id depuis ThreadStore
    GTC-->>Guardian: ThreadId
    Guardian->>GE: spawn_subagent(forked_from_thread_id, request)
    GE->>Spawner: agent_spawner.spawn_subagent(thread_id, request)
    Spawner-->>GE: AgentSpawnFuture
    GE-->>Guardian: AgentSpawnFuture
    Guardian->>Guardian: .await sur le future
```

## 8. Points d'attention

- **Généricité sur `S`** : `GuardianExtension<S>` est générique sur le type
  de spawner. Cela signifie que le type concret du spawner est résolu à la
  compilation dans `coder-app-server`, évitant tout overhead de dispatch
  dynamique sur le hot path de spawn.
- **Trait `ThreadLifecycleContributor` via `async_trait`** : l'implémentation
  utilise la macro `#[async_trait]` pour les contraintes `S: Send + Sync` mais
  pas `S: 'static` — le cycle de vie est lié à celui du registry.
- **Échec silencieux de parsing `ThreadId`** : si `level_id()` ne peut pas
  être parsé en `ThreadId`, `on_thread_start` retourne sans insérer le
  contexte. Les appelants accédant à `GuardianThreadContext` via `ThreadStore`
  doivent donc gérer l'absence de contexte.
- **`test = false`** : comme `coder-test-binary-support`, cette crate ne
  contient aucun test. La logique est suffisamment simple (délégation et
  capture d'ID) pour que les tests soient laissés aux crates d'intégration.
- **`Arc` dans `install`** : `GuardianExtension::new(agent_spawner)` est
  enveloppé dans un `Arc` avant d'être enregistré comme
  `thread_lifecycle_contributor`. Le registry prend ownership via `Arc<dyn
  ThreadLifecycleContributor<Config>>`, ce qui explique la contrainte
  `S: Send + Sync + 'static` dans `install`.
