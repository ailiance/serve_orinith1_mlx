# coder-uds

> Abstraction cross-plateforme de sockets Unix domaine (UDS) asynchrones :
> création de répertoire sécurisé, détection de socket périmée, listener et
> stream compatibles Tokio sur Unix et Windows.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-uds` fournit une surface d'API uniforme pour les sockets Unix domaine
asynchrones, quelle que soit la plateforme hôte. Elle masque les différences
entre :

- **Unix** (Linux, macOS, etc.) : utilise directement `tokio::net::UnixListener`
  / `tokio::net::UnixStream` et les permissions POSIX (`chmod 0700`).
- **Windows** : n'ayant pas de support natif Tokio pour les UDS, passe par
  `uds_windows` (liaison bloquante) enveloppé dans `async_io::Async` +
  `tokio_util::compat` pour obtenir des traits `AsyncRead`/`AsyncWrite`
  compatibles Tokio.

**Frontières** : la crate se limite aux primitives de bas niveau (bind, connect,
accept, préparation de répertoire). Elle ne gère pas les protocoles applicatifs,
l'authentification, ni le routage de messages.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `tokio` (features `fs`, `net`, `rt`) — runtime asynchrone et types UDS Unix.
  - `async-io` (Windows uniquement) — wrapping non-bloquant de sockets Windows.
  - `tokio-util` feature `compat` (Windows uniquement) — pont
    `futures::AsyncRead/Write` → `tokio::AsyncRead/Write`.
  - `uds_windows` (Windows uniquement) — implémentation UDS pour Windows.
  - `pretty_assertions`, `tempfile`, `tokio` (dev) — tests.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-app-server-client`, `coder-app-server-daemon`,
  `coder-app-server-transport`, `coder-stdio-to-uds`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique : types `UnixListener`, `UnixStream`, fonctions `prepare_private_socket_directory`, `is_stale_socket_path`. Délègue toute logique à `platform`. |
| `platform` (`#[cfg(unix)]`) | privé (`mod platform`) | Implémentation Unix : alias de types, `prepare_private_socket_directory` avec `chmod 0700`, `bind_listener`, `connect_stream`, `is_stale_socket_path` via `file_type().is_socket()`. |
| `platform` (`#[cfg(windows)]`) | privé (`mod platform`) | Implémentation Windows : wrappers `WindowsUnixListener` / `WindowsUnixStream` autour de `uds_windows`, bridge `async_io::Async` + `tokio_util::compat`, `spawn_blocking_io` helper. |
| `lib_tests` (`#[cfg(test)]`) | privé | Tests d'intégration : création de répertoire, permissions 0700, détection de socket périmée, round-trip données client/serveur. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct UnixListener` | **pub** | racine | Listener UDS asynchrone cross-plateforme. Champ `inner: platform::Listener`. |
| `struct UnixStream` | **pub** | racine | Stream UDS asynchrone cross-plateforme. Champ `inner: platform::Stream`. Implémente `AsyncRead` + `AsyncWrite`. |
| `impl AsyncRead for UnixStream` | **pub** (trait) | racine | Délègue `poll_read` à `inner`. |
| `impl AsyncWrite for UnixStream` | **pub** (trait) | racine | Délègue `poll_write`, `poll_flush`, `poll_shutdown` à `inner`. |
| `type Stream = tokio::net::UnixStream` | privé (alias) | `platform` (Unix) | Alias de type pour le stream Unix natif Tokio. |
| `struct Listener(tokio::net::UnixListener)` | privé | `platform` (Unix) | Wrapper tuple autour du listener Tokio natif. |
| `struct Stream(Compat<Async<WindowsUnixStream>>)` | privé | `platform` (Windows) | Stream Windows asynchrone : `uds_windows` → `async_io::Async` → `tokio_util::compat`. |
| `struct Listener(Async<WindowsUnixListener>)` | privé | `platform` (Windows) | Listener Windows asynchrone basé sur `async_io::Async`. |
| `struct WindowsUnixListener(uds_windows::UnixListener)` | privé | `platform` (Windows) | Newtype autour de `uds_windows::UnixListener` pour implémenter `AsSocket` et `async_io::IoSafe`. |
| `struct WindowsUnixStream(uds_windows::UnixStream)` | privé | `platform` (Windows) | Newtype autour de `uds_windows::UnixStream` ; implémente `io::Read`, `io::Write`, `AsSocket`, `async_io::IoSafe`. |
| `impl Deref for WindowsUnixListener` | privé | `platform` (Windows) | Cible : `uds_windows::UnixListener`. |
| `impl Deref for WindowsUnixStream` | privé | `platform` (Windows) | Cible : `uds_windows::UnixStream`. |
| `impl AsSocket for WindowsUnixListener` | privé | `platform` (Windows) | Wrapping `unsafe BorrowedSocket::borrow_raw`. |
| `impl AsSocket for WindowsUnixStream` | privé | `platform` (Windows) | Wrapping `unsafe BorrowedSocket::borrow_raw`. |
| `impl io::Read for WindowsUnixStream` | privé | `platform` (Windows) | Délègue à `uds_windows::UnixStream`. |
| `impl io::Write for WindowsUnixStream` | privé | `platform` (Windows) | Délègue à `uds_windows::UnixStream`. |
| `impl AsyncRead for Stream` | privé | `platform` (Windows) | Délègue à `Compat<Async<...>>`. |
| `impl AsyncWrite for Stream` | privé | `platform` (Windows) | Implémente `poll_shutdown` en appelant directement `stream.get_ref().get_ref().shutdown(Shutdown::Write)` pour contourner le comportement de `Compat`. |
| `unsafe impl async_io::IoSafe for WindowsUnixListener` | privé | `platform` (Windows) | Déclare la socket Windows thread-safe pour `async_io`. |
| `unsafe impl async_io::IoSafe for WindowsUnixStream` | privé | `platform` (Windows) | Déclare la socket Windows thread-safe pour `async_io`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `prepare_private_socket_directory(socket_dir: impl AsRef<Path>) -> IoResult<()>` (async) | **pub** | racine | Crée `socket_dir` si nécessaire, applique `0700` sur Unix. Délègue à `platform`. |
| `is_stale_socket_path(socket_path: impl AsRef<Path>) -> IoResult<bool>` (async) | **pub** | racine | Renvoie `true` si `socket_path` est un socket existant (Unix : vérifie le type de fichier ; Windows : vérifie l'existence). |
| `UnixListener::bind(socket_path: impl AsRef<Path>) -> IoResult<Self>` (async) | **pub** | racine | Lie un nouveau listener sur `socket_path`. |
| `UnixListener::accept(&mut self) -> IoResult<UnixStream>` (async) | **pub** | racine | Accepte la prochaine connexion entrante. |
| `UnixStream::connect(socket_path: impl AsRef<Path>) -> IoResult<Self>` (async) | **pub** | racine | Se connecte à `socket_path`. |
| `platform::prepare_private_socket_directory(socket_dir: &Path) -> IoResult<()>` (async) | privé | `platform` (Unix) | Crée le répertoire avec mode `0700` ; corrige les permissions si le répertoire existe déjà. |
| `platform::bind_listener(socket_path: &Path) -> IoResult<Listener>` (async) | privé | `platform` (Unix) | Appelle `tokio::net::UnixListener::bind`. |
| `Listener::accept(&mut self) -> IoResult<Stream>` (async) | privé | `platform` (Unix) | Désencapsule `(stream, _addr)` du listener Tokio. |
| `platform::connect_stream(socket_path: &Path) -> IoResult<Stream>` (async) | privé | `platform` (Unix) | Appelle `UnixStream::connect`. |
| `platform::is_stale_socket_path(socket_path: &Path) -> IoResult<bool>` (async) | privé | `platform` (Unix) | Lit les métadonnées et vérifie `file_type().is_socket()`. |
| `platform::prepare_private_socket_directory(socket_dir: &Path) -> IoResult<()>` (async) | privé | `platform` (Windows) | `tokio::fs::create_dir_all` uniquement (pas de permissions POSIX). |
| `platform::bind_listener(socket_path: &Path) -> IoResult<Listener>` (async) | privé | `platform` (Windows) | Exécute `uds_windows::UnixListener::bind` dans un thread bloquant via `spawn_blocking_io`. |
| `Listener::accept(&mut self) -> IoResult<Stream>` (async) | privé | `platform` (Windows) | `async_io::Async::read_with` + wrapping `async_io::Async` + `compat`. |
| `platform::connect_stream(socket_path: &Path) -> IoResult<Stream>` (async) | privé | `platform` (Windows) | `spawn_blocking_io` + `uds_windows::UnixStream::connect` + wrapping. |
| `platform::is_stale_socket_path(socket_path: &Path) -> IoResult<bool>` (async) | privé | `platform` (Windows) | `tokio::fs::try_exists`. |
| `spawn_blocking_io<T>(operation: impl FnOnce() -> IoResult<T> + Send + 'static) -> IoResult<T>` (async) | privé | `platform` (Windows) | Exécute une opération bloquante dans un thread Tokio ; mappe `JoinError` en `io::Error`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `SOCKET_DIR_MODE` | privé `const u32` | `platform` (Unix) | `0o700` — mode cible du répertoire de socket (propriétaire seul). |
| `SOCKET_DIR_PERMISSION_BITS` | privé `const u32` | `platform` (Unix) | `0o777` — masque pour extraire les 9 bits de permission rwxrwxrwx. |

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` : les types et fonctions publics sont définis directement dans
`lib.rs` et exposés à plat.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_uds (lib.rs)"]
        UL["UnixListener\nbind / accept"]
        US["UnixStream\nconnect\nimpl AsyncRead + AsyncWrite"]
        PPD["prepare_private_socket_directory"]
        ISS["is_stale_socket_path"]
    end

    subgraph unix["mod platform (cfg unix)"]
        UL_U["Listener wraps tokio UnixListener"]
        US_U["Stream = tokio UnixStream"]
        PPDU["chmod 0700 via DirBuilder"]
        ISSU["file_type().is_socket()"]
    end

    subgraph win["mod platform (cfg windows)"]
        UL_W["Listener wraps Async WindowsUnixListener"]
        US_W["Stream wraps Compat Async WindowsUnixStream"]
        PPDW["create_dir_all"]
        ISSW["try_exists"]
        WUL["WindowsUnixListener\nimpl AsSocket + IoSafe"]
        WUS["WindowsUnixStream\nimpl Read + Write + AsSocket + IoSafe"]
        SBI["spawn_blocking_io"]
        UL_W --> WUL
        US_W --> WUS
        UL_W --> SBI
        US_W --> SBI
    end

    UL --> UL_U
    UL --> UL_W
    US --> US_U
    US --> US_W
    PPD --> PPDU
    PPD --> PPDW
    ISS --> ISSU
    ISS --> ISSW

    UL_U -.->|tokio net| TN["tokio::net::UnixListener"]
    US_U -.->|tokio net| TS["tokio::net::UnixStream"]
    WUL -.->|uds_windows| UDW["uds_windows::UnixListener"]
    WUS -.->|uds_windows| UDWS["uds_windows::UnixStream"]
    US_W -.->|compat| TC["tokio_util::compat"]
    US_W -.->|async_io| AI["async_io::Async"]
```

## 6. Diagramme de flux (connexion d'un client UDS)

```mermaid
flowchart TD
    A["UnixStream::connect(path)"] --> B{"cfg(unix) ?"}
    B -->|oui| C["platform::connect_stream(path)"]
    B -->|non| D["spawn_blocking_io(|| uds_windows::UnixStream::connect)"]
    C --> E["tokio::net::UnixStream::connect(path).await"]
    D --> F["Async::new(WindowsUnixStream) + .compat()"]
    E --> G["Ok(UnixStream { inner: Stream })"]
    F --> G
    G --> H["Appelant utilise AsyncRead + AsyncWrite"]

    A2["UnixListener::bind(path)"] --> B2{"cfg(unix) ?"}
    B2 -->|oui| C2["tokio::net::UnixListener::bind(path)"]
    B2 -->|non| D2["spawn_blocking_io(|| uds_windows::UnixListener::bind)"]
    C2 --> E2["Ok(UnixListener)"]
    D2 --> F2["Async::new(WindowsUnixListener)"]
    F2 --> E2

    E2 --> G2["listener.accept().await"]
    G2 --> H2["Ok(UnixStream)"]
```

## 7. Diagramme de séquence (préparation du répertoire de socket, Unix)

```mermaid
sequenceDiagram
    participant App as Crate appelante
    participant API as prepare_private_socket_directory
    participant FS as tokio::fs

    App->>API: prepare_private_socket_directory(socket_dir)
    API->>FS: DirBuilder.mode(0o700).create(socket_dir).await
    alt répertoire créé
        FS-->>API: Ok(())
        API-->>App: Ok(())
    else AlreadyExists
        FS-->>API: Err(AlreadyExists)
        API->>FS: symlink_metadata(socket_dir).await
        FS-->>API: Metadata
        alt n'est pas un répertoire
            API-->>App: Err(AlreadyExists, message)
        else mode != 0o700
            API->>FS: set_permissions(socket_dir, 0o700).await
            FS-->>API: Ok(())
            API-->>App: Ok(())
        else mode == 0o700
            API-->>App: Ok(())
        end
    else autre erreur I/O
        FS-->>API: Err(err)
        API-->>App: Err(err)
    end
```

## 8. Points d'attention

- **`unsafe` Windows — `BorrowedSocket::borrow_raw`** : utilisé dans
  `AsSocket` pour `WindowsUnixListener` et `WindowsUnixStream`. L'invariant
  garanti est que le handle de socket brut (`as_raw_socket()`) est valide pour
  toute la durée de vie de la référence empruntée. Aucun transfert de propriété
  n'a lieu.
- **`unsafe impl async_io::IoSafe`** : déclare que `WindowsUnixListener` et
  `WindowsUnixStream` peuvent être utilisés depuis plusieurs threads via
  `async_io`. L'invariant : les opérations I/O bloquantes sous-jacentes
  (`uds_windows`) sont thread-safe par construction (le handle socket Windows
  est accessible depuis tout thread).
- **`poll_shutdown` Windows — contournement de `Compat`** : `Compat<Async<_>>`
  mappe `poll_close()` sur un simple flush pour `async_io::Async`, ce qui ne
  ferme pas réellement le côté écriture. La méthode appelle donc directement
  `stream.get_ref().get_ref().shutdown(Shutdown::Write)` après le flush.
  Ce contournement est documenté en commentaire dans le code.
- **Détection de socket périmée sur Windows** : `is_stale_socket_path` retourne
  `try_exists`, c'est-à-dire `true` dès que le fichier existe. Il n'existe pas
  d'équivalent à `file_type().is_socket()` sur Windows via `uds_windows`, donc
  tout fichier existant au chemin attendu est considéré « périmé ».
- **Permissions de répertoire** : sur Unix, le répertoire de socket est
  contraint à `0700` (propriétaire seul, pas d'accès groupe/autres). La fonction
  corrige activement un mode existant trop ouvert (ex. `0755`) ou trop fermé
  (`0600`). Sur Windows, seul `create_dir_all` est appelé — pas de gestion ACL.
- **`spawn_blocking_io` Windows** : les opérations `uds_windows` bloquantes sont
  exécutées dans le thread pool Tokio (`task::spawn_blocking`). Un `JoinError`
  est converti en `io::Error::other`. Cette conversion peut masquer des paniques
  dans le thread de travail.
- **Pas de doctests** (`doctest = false`) : la couverture vient de `lib_tests.rs`
  (4 tests d'intégration asynchrones avec `tempfile`).
