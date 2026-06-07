# coder-thread-manager-sample

> Binaire d'exemple autonome qui instancie un `ThreadManager` Coder, soumet un
> tour utilisateur et imprime les notifications mappées en JSON délimité par des
> sauts de ligne — démonstration minimale de l'API `coder-core-api`.

| | |
|---|---|
| **Couche** | 23 |
| **Type** | bin |
| **Édition / version** | workspace |
| **Doctests** | sans objet (binaire) |

---

## 1. Rôle et responsabilité

`coder-thread-manager-sample` est un **programme d'exemple** (sample), pas un
outil de production. Il illustre comment :

1. Bootstrapper une configuration `Config` minimale via `coder-core-api`.
2. Initialiser les composants nécessaires (`StateDbHandle`, `AuthManager`,
   `EnvironmentManager`, `ThreadManager`).
3. Démarrer un thread Coder, y soumettre un `Op::UserInput`, lire la boucle
   d'événements et mapper certains `EventMsg` en `ServerNotification` JSON.
4. Arrêter proprement le thread et le `ThreadManager`.

**Ce que le binaire ne fait PAS** : il n'implémente pas d'interface interactive,
ne gère pas plusieurs tours, ne supporte pas les approbations d'exécution (toute
demande d'approbation provoque un `bail!`), et ne touche aucune crate Coder en
dehors de `coder-core-api`.

**Statut** : exemple / sample. Ne pas utiliser comme base pour du code de
production sans révision approfondie de la configuration (`analytics_enabled:
Some(false)`, `ephemeral: true`, `agent_max_depth: 1`, permissions read-only
par défaut, etc.).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-core-api` — unique dépendance Coder (façade agrégeant toute la
    surface nécessaire). C'est une contrainte intentionnelle documentée dans le
    `Cargo.toml`.
- **Dépendances externes notables** :
  - `anyhow` — gestion des erreurs et contexte (`bail!`, `.context(...)`).
  - `clap` (feature `derive`) — parsing des arguments CLI (`--model`, `PROMPT`).
  - `serde_json` — sérialisation des `ServerNotification` en JSON.
  - `tracing` — avertissement non-bloquant (`tracing::warn`).
- **Crates dépendantes** : aucune — c'est un binaire feuille (couche 23,
  sommet de la hiérarchie de dépendances).

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `main.rs` (racine) | — | Unique fichier source. Contient `main`, `run_main` (async), `new_config`, `run_turn`, et la struct CLI `Args`. Pas de sous-modules. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct Args` | privé | `main.rs` | Arguments CLI parsés par Clap : `--model` (option `String`) et `prompt` (arguments positionnels variadiques). |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `fn main() -> anyhow::Result<()>` | privé | `main.rs` | Point d'entrée. Délègue immédiatement à `arg0_dispatch_or_else(run_main)` pour supporter la dispatch par argv[0]. |
| `async fn run_main(arg0_paths: Arg0DispatchPaths) -> anyhow::Result<()>` | privé | `main.rs` | Logique principale async : parse les args, construit la config, initialise tous les composants, démarre le thread, exécute un tour, arrête proprement. |
| `fn new_config(model: Option<String>, arg0_paths: Arg0DispatchPaths) -> anyhow::Result<Config>` | privé | `main.rs` | Construit un `Config` complet avec des valeurs par défaut sûres pour un exemple one-shot (analytics désactivé, éphémère, profil read-only, agent_max_depth=1, web_search désactivé, etc.). |
| `async fn run_turn(thread: &CoderThread, thread_id: &str, prompt: String) -> anyhow::Result<()>` | privé | `main.rs` | Soumet le prompt via `Op::UserInput`, boucle sur `thread.next_event()`, mappe les événements pertinents en `ServerNotification` JSON (stdout, newline-delimited), et termine sur `TurnComplete` ou bail sur erreur/approbation/input demandé. |

### 4.3 Constantes / statiques

_Aucune constante ou statique définie dans cette crate._

### 4.4 API publique exportée (`pub use`)

_Aucun réexport — c'est un binaire._

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph bin["coder-thread-manager-sample (main.rs)"]
        MAIN["fn main\narg0_dispatch_or_else"]
        RUNMAIN["async fn run_main\ninitialisation des composants"]
        NEWCFG["fn new_config\nconstruction du Config"]
        RUNTURN["async fn run_turn\nboucle événements + JSON stdout"]
        ARGS["struct Args\nClap CLI"]
        MAIN --> RUNMAIN
        RUNMAIN --> NEWCFG
        RUNMAIN --> RUNTURN
        RUNMAIN --> ARGS
    end

    COREAPI["coder-core-api\n(façade)"] --> RUNMAIN
    COREAPI --> NEWCFG
    COREAPI --> RUNTURN

    EXT_ANYHOW["anyhow"] -.-> bin
    EXT_CLAP["clap (derive)"] -.-> ARGS
    EXT_SERDE["serde_json"] -.-> RUNTURN
    EXT_TRACING["tracing"] -.-> RUNMAIN

    STDOUT["stdout\nnewline-delimited JSON"] -.-> RUNTURN
```

## 6. Diagramme de flux (cycle de vie d'un tour)

```mermaid
flowchart TD
    A["main()"] --> B["arg0_dispatch_or_else(run_main)"]
    B --> C["parse Args (clap)"]
    C --> D{"prompt fourni\nen argument ?"}
    D -->|oui| E["args.prompt.join(' ')"]
    D -->|non| F{"stdin est\nun terminal ?"}
    F -->|oui| ERR1["bail! pas de prompt"]
    F -->|non| G["lire stdin jusqu'à EOF"]
    G --> H{"contenu\nnon-vide ?"}
    H -->|non| ERR2["bail! stdin vide"]
    H -->|oui| E

    E --> I["new_config(model, arg0_paths)"]
    I --> J["init_state_db(&config)"]
    J --> K["AuthManager::shared_from_config"]
    K --> L["EnvironmentManager::from_coder_home"]
    L --> M["ThreadManager::new(...)"]
    M --> N["thread_manager.start_thread(config)"]
    N --> O["run_turn(&thread, &thread_id, prompt)"]

    O --> P["thread.submit(Op::UserInput)"]
    P --> Q["boucle thread.next_event()"]
    Q --> R{"EventMsg ?"}
    R -->|"TurnStarted"| S["mémoriser turn_id"]
    S --> Q
    R -->|"ItemStarted, ExecCommandEnd,\nPatchApplyBegin, etc."| T["item_event_to_server_notification(...)"]
    T --> U["serde_json::to_writer(stdout) + flush"]
    U --> Q
    R -->|"TurnComplete"| V["Ok(())"]
    R -->|"Error / TurnAborted /\nApprobation demandée"| ERR3["bail!"]
    R -->|"autres"| Q

    V --> W["thread.shutdown_and_wait()"]
    W --> X["thread_manager.remove_thread(&thread_id)"]
    X --> Y["Ok(())"]
```

## 7. Diagramme de séquence (interaction ThreadManager ↔ boucle d'événements)

```mermaid
sequenceDiagram
    participant Main as "run_main"
    participant TM as "ThreadManager"
    participant Thread as "CoderThread"
    participant Stdout as "stdout (JSON)"

    Main->>TM: start_thread(config)
    TM-->>Main: NewThread { thread_id, thread }

    Main->>Thread: submit(Op::UserInput { text: prompt })
    Thread-->>Main: Ok(())

    loop boucle événements
        Main->>Thread: next_event()
        Thread-->>Main: Event { msg: EventMsg::TurnStarted }
        Main->>Main: current_turn_id = Some(turn_id)

        Thread-->>Main: Event { msg: EventMsg::ItemStarted(...) }
        Main->>Main: item_event_to_server_notification(msg, thread_id, turn_id)
        Main->>Stdout: serde_json::to_writer + "\n"

        Thread-->>Main: Event { msg: EventMsg::TurnComplete }
        Main->>Main: return Ok(())
    end

    Main->>Thread: shutdown_and_wait()
    Thread-->>Main: Ok(ThreadShutdownReport)

    Main->>TM: remove_thread(&thread_id)
    TM-->>Main: Ok(())
```

## 8. Points d'attention

- **Exemple, pas production** : la configuration construite dans `new_config`
  est intentionnellement minimale et sécurisée (`analytics_enabled: Some(false)`,
  `ephemeral: true`, profil de permissions read-only via
  `PermissionProfile::read_only()`, `AskForApproval::Never`). Ces choix ne sont
  pas adaptés à un usage réel sans révision.

- **Contrainte de dépendance unique** : le commentaire dans `Cargo.toml`
  interdit d'ajouter des dépendances `coder-*` directes. Toute surface
  supplémentaire doit transiter par `coder-core-api`. C'est une règle
  architecturale à préserver pour que l'exemple reste un test de la façade.

- **Gestion des approbations** : toute demande d'approbation (exec, patch,
  permissions, user input, dynamic tool call) provoque un `bail!` immédiat.
  Le binaire n'est donc utilisable qu'avec des prompts ne déclenchant pas
  d'actions nécessitant une validation interactive.

- **`agent_max_depth: 1`** : les sous-agents sont désactivés. Un prompt qui
  provoquerait une chaîne d'agents plus profonde échouerait.

- **Sortie JSON newline-delimited** : seuls les événements mappés via
  `item_event_to_server_notification` sont émis. Les événements de contrôle
  (`TurnStarted`, `TurnComplete`, etc.) ne produisent pas de ligne JSON.

- **`arg0_dispatch_or_else`** : le binaire supporte la dispatch par nom
  `argv[0]` (pattern multi-binary / argv[0] symlink). `run_main` reçoit les
  chemins résolus via `Arg0DispatchPaths`.

- **Pas de tests** : binaire d'exemple, aucun test unitaire ni d'intégration.
  La couverture fonctionnelle repose sur l'exécution manuelle.

- **README existant** : le `README.md` à la racine du crate documente les
  commandes d'exécution (`cargo run`, `--model`, stdin). Il référence encore
  `codex-thread-manager-sample` (ancien nom) dans les exemples — à mettre à
  jour lors d'un prochain passage.
