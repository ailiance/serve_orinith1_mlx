# coder-stdio-to-uds

> Pont bidirectionnel entre stdin/stdout et un socket Unix Domain (UDS) :
> relaie de façon asynchrone les octets entre les entrées/sorties standard du
> processus et un socket UDS désigné par son chemin.

| | |
|---|---|
| **Couche** | 1 |
| **Type** | lib + bin (`coder-stdio-to-uds`) |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false` sur la lib) |

---

## 1. Rôle et responsabilité

`coder-stdio-to-uds` expose une fonction `run(socket_path)` et un binaire CLI
éponyme qui permettent à n'importe quel outil communicant sur stdin/stdout de
dialoguer avec un service exposant un socket Unix Domain, sans modifier l'outil
ni le service.

Cas d'usage typique : brancher un client MCP (Model Context Protocol) ou tout
outil stdio-based sur un serveur UDS local.

**Ce que fait la crate :**
- Se connecte au socket UDS au chemin fourni.
- Lance deux tâches asynchrones concurrentes via `tokio::try_join!` :
  - `stdin → socket` : copie stdin vers le socket, puis envoie un demi-fermeture
    TCP (`shutdown()`) sur le côté écriture.
  - `socket → stdout` : copie le socket vers stdout, puis flush.
- Gère la course possible entre la fermeture du pair et le `shutdown()` :
  l'erreur `NotConnected` est silencieusement ignorée.

**Ce que la crate ne fait PAS :** chiffrement, authentification, multiplexage,
conversion de format. C'est un relais purement byte-level.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-uds` — abstraction multiplateforme des sockets Unix (expose
    `UnixStream`, `UnixListener`).
- **Dépendances externes notables** :
  - `anyhow` (workspace) — gestion d'erreurs ergonomique avec contexte.
  - `tokio` (workspace, features `io-std`, `io-util`, `macros`,
    `rt-multi-thread`) — runtime asynchrone, copies I/O, `try_join!`.
- **Dépendances de développement** :
  - `coder-utils-cargo-bin` — résolution du chemin du binaire dans les tests.
  - `pretty_assertions` — assertions lisibles.
  - `tempfile` — répertoire temporaire pour le socket de test.
- **Crates dépendantes** (qui l'utilisent) : `coder-cli`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` | pub | Expose la fonction asynchrone `run(socket_path)`. Porte le lint `#![deny(clippy::print_stdout)]`. |
| `main.rs` | binaire | Point d'entrée CLI : parse un argument `<socket-path>`, appelle `coder_stdio_to_uds::run`. |
| `tests/stdio_to_uds.rs` | test intégration | Test end-to-end : lance le binaire via `std::process::Command`, connecte un socket UDS simulé, vérifie le relais request/response. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ChildOutput` | privé (local au test) | `tests/stdio_to_uds.rs` | Agrège le résultat d'un processus enfant : `status`, `stdout`, `stderr`, `server_events`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `run(socket_path: &Path) -> anyhow::Result<()>` | **pub** `async` | `lib.rs` | Se connecte au socket UDS, lance les deux copies concurrentes `stdin→socket` et `socket→stdout` via `try_join!`. |
| `main() -> anyhow::Result<()>` | privé `async` (`#[tokio::main]`) | `main.rs` | Parse l'argument CLI `<socket-path>`, valide qu'il n'y en a qu'un, appelle `run`. |
| `pipes_stdin_and_stdout_through_socket() -> anyhow::Result<()>` | privé (`#[tokio::test]`) | `tests/stdio_to_uds.rs` | Test d'intégration : lie un socket UDS, spawn le binaire avec stdin fixe, vérifie que la réponse du serveur arrive sur stdout. |

### 4.3 Constantes / statiques

Aucune constante ou statique définie dans cette crate.

### 4.4 API publique exportée (`pub use`)

Aucun réexport — l'API publique de la lib se limite à la fonction `run`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder-stdio-to-uds"]
        LIB["lib.rs\nrun(socket_path)"]
        BIN["main.rs\nmain()"]
        BIN -->|"appelle"| LIB
    end

    subgraph tests["tests/stdio_to_uds.rs"]
        TEST["pipes_stdin_and_stdout_through_socket()"]
    end

    CODERUDS["coder-uds\nUnixStream"] -.->|"connexion"| LIB
    TOKIO["tokio\nio-std / io-util / try_join!"] -.->|"async I/O"| LIB
    ANYHOW["anyhow\n(contexte erreur)"] -.->|"erreurs"| LIB

    CARGOUTIL["coder-utils-cargo-bin\ncargo_bin(binaire)"] -.->|"dev"| TEST
    TEST -->|"spawn binaire"| BIN
    CODERCLI["coder-cli\n(dépendant)"] -->|"utilise"| LIB
```

## 6. Diagramme de flux (fonction `run`)

```mermaid
flowchart TD
    A["run(socket_path)"] --> B["UnixStream::connect(socket_path)"]
    B --> C{"Erreur connexion ?"}
    C -->|oui| ERR["Err(anyhow context)"]
    C -->|non| D["tokio::io::split(stream)\n→ socket_reader, socket_writer"]

    D --> E["Branche 1 : copy_stdin_to_socket\ntokio::io::copy(stdin, socket_writer)"]
    D --> F["Branche 2 : copy_socket_to_stdout\ntokio::io::copy(socket_reader, stdout)"]

    E --> G["socket_writer.shutdown()"]
    G --> H{"Err != NotConnected ?"}
    H -->|oui| ERR2["Err(shutdown failed)"]
    H -->|non ou Ok| I["anyhow::Ok(())"]

    F --> J["stdout.flush()"]
    J --> K["Ok(())"]

    I & K --> L["tokio::try_join!(E, F)"]
    L --> M{"Err ?"}
    M -->|oui| ERR3["Err(relay context)"]
    M -->|non| OK["Ok(())"]
```

## 7. Diagramme de séquence (binaire + test d'intégration)

```mermaid
sequenceDiagram
    participant Test as Test d'intégration
    participant Srv as Serveur UDS (tokio::spawn)
    participant Bin as Binaire coder-stdio-to-uds
    participant Lib as run(socket_path)

    Test->>Srv: UnixListener::bind(socket_path)
    Test->>Bin: Command::new(cargo_bin(...)).arg(socket_path).stdin(fichier).spawn()
    Bin->>Lib: run(socket_path)
    Lib->>Srv: UnixStream::connect(socket_path)
    Srv-->>Lib: accept() -> connection

    Lib->>Srv: copy stdin -> socket (7 octets "request")
    Srv->>Srv: read_exact(7 octets)
    Srv->>Lib: write_all("response")
    Lib->>Bin: copy socket -> stdout ("response")

    Lib->>Lib: socket_writer.shutdown()
    Lib-->>Bin: Ok(())
    Bin-->>Test: exit 0

    Test->>Test: assert stdout == "response"
    Test->>Test: assert received == "request"
```

## 8. Points d'attention

- **`#![deny(clippy::print_stdout)]`** sur `lib.rs` : aucun `println!` ne doit
  apparaître dans la bibliothèque — toute sortie sur stdout est réservée au relais
  des données du socket. Même une trace de debug fuite sur stdout corromprait le
  protocole. Les erreurs de `main.rs` utilisent `eprintln!` (stderr).
- **Race condition `shutdown()` / `NotConnected`** : lorsque le pair ferme la
  connexion juste après avoir envoyé sa réponse, le `socket_writer.shutdown()`
  peut retourner `io::ErrorKind::NotConnected` sur certaines plateformes. Ce cas
  est explicitement ignoré avec un commentaire dans le code.
- **`tokio::try_join!`** : les deux branches s'exécutent concurremment ; si l'une
  échoue, l'autre est immédiatement annulée. C'est correct ici car les deux
  directions sont indépendantes et une erreur d'un côté doit interrompre l'autre.
- **Test d'intégration sans `assert_cmd`** : le test utilise
  `std::process::Command` (synchrone + `spawn_blocking`) plutôt qu'`assert_cmd`
  pour pouvoir killer/timeout le processus enfant et collecter les événements
  serveur intermédiaires. Le commentaire dans le test explique ce choix.
- **`PermissionDenied` skip** : si le système ne permet pas de créer des sockets
  Unix (environnements sandboxés, CI restreints), le test est silencieusement
  ignoré (`return Ok(())`). Ce n'est pas un `#[ignore]` — l'info est perdue dans
  le runner CI si elle n'est pas collectée.
- **Timeout de 5 secondes** dans le test : `Instant::now() + Duration::from_secs(5)`.
  Passé ce délai, le processus enfant est tué et le test échoue avec le contexte
  complet (events serveur + stderr).
