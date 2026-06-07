# coder-responses-api-proxy

> Proxy HTTP minimaliste qui intercepte les requêtes locales de la CLI coder,
> injecte un en-tête `Authorization: Bearer <clé>` lu depuis stdin, puis les
> transmet vers l'API OpenAI Responses (ou tout endpoint configurable). Fournit
> optionnellement un dump JSON des échanges pour le débogage.

| | |
|---|---|
| **Couche** | 1 |
| **Type** | lib + bin |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-responses-api-proxy` résout un problème de sécurité précis : permettre
à un utilisateur **privilégié** (ex. `root`) de démarrer un proxy qui détient
la clé API OpenAI, et à un utilisateur **non-privilégié** d'utiliser la CLI
coder sans jamais avoir accès à cette clé.

Concrètement, la crate :

- **Lit la clé API depuis stdin** dans un tampon de pile de 1 024 octets,
  formate `Bearer <clé>`, puis efface le tampon (`Zeroize`) après avoir
  alloué la valeur finale sur le tas.
- **Verrouille la mémoire** contenant la clé avec `mlock(2)` (Unix uniquement)
  pour éviter tout swappage sur disque.
- **Expose un serveur HTTP** (via `tiny_http`) qui n'accepte qu'exactement
  `POST /v1/responses` — toute autre requête reçoit `403 Forbidden`.
- **Transmet en streaming** la réponse upstream vers le client local sans
  tamponner le corps en mémoire.
- **Écrit optionnellement** des fichiers JSON de dump (requête + réponse) dans
  un répertoire configurable, avec les en-têtes sensibles (`Authorization`,
  `cookie`) toujours **[REDACTED]**.
- **Expose une route `/shutdown`** optionnelle (`GET /shutdown`) pour permettre
  à l'utilisateur non-privilégié d'arrêter proprement le proxy.

**Ce que la crate ne fait pas** : elle ne gère ni TLS, ni authentification
multiple, ni routage vers plusieurs upstreams simultanément. Elle n'implémente
pas de reconnexion ni de retry.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-process-hardening` — durcissement de processus appliqué via `#[ctor]`
    avant le `main`.
- **Dépendances externes notables** :
  - `tiny_http` — serveur HTTP synchrone léger (une thread par connexion).
  - `reqwest` (blocking + json + rustls-tls) — client HTTP pour les appels upstream.
  - `clap` (derive) — analyse des arguments CLI.
  - `serde` + `serde_json` — sérialisation des dumps et de `ServerInfo`.
  - `zeroize` — effacement sécurisé du tampon contenant la clé API.
  - `libc` — appels système Unix (`read(2)`, `mlock(2)`, `sysconf`).
  - `anyhow` — propagation d'erreurs avec contexte.
  - `ctor` — hook d'initialisation avant `main`.
- **Crates dépendantes** (qui l'utilisent) : `coder-cli`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade principale : définit `Args`, `ServerInfo`, `ForwardConfig` ; implémente `run_main`, `bind_listener`, `write_server_info`, `forward_request` ; déclare les modules privés. |
| `dump` | privé (`mod dump`) | Gestion des dumps JSON des échanges HTTP : compteur de séquence, écriture des fichiers requête/réponse, rédaction des en-têtes sensibles, flux TEE du corps de réponse. |
| `read_api_key` | privé (`mod read_api_key`) | Lecture sécurisée de la clé API depuis stdin (appel `read(2)` bas niveau), construction de l'en-tête `Authorization: Bearer`, `mlock`, validation du jeu de caractères. |
| `dump::tests` | privé (`cfg(test)`) | Tests unitaires du dump : vérification de la rédaction, du streaming, des fichiers produits. |
| `read_api_key::tests` | privé (`cfg(test)`) | Tests unitaires de la lecture de clé : clés sans newline, lectures partielles, trim CRLF, clé vide, dépassement de tampon, erreur I/O, UTF-8 invalide, caractères interdits. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct Args` | **pub** | racine | Arguments CLI parsés via `clap::Parser` : `port`, `server_info`, `http_shutdown`, `upstream_url`, `dump_dir`. |
| `struct ServerInfo` | privé | racine | Données écrites dans `--server-info` : `port: u16`, `pid: u32`. Dérive `Serialize`. |
| `struct ForwardConfig` | privé | racine | Configuration partagée entre threads : `upstream_url: Url`, `host_header: HeaderValue`.Wrappe dans `Arc`. |
| `struct ExchangeDumper` | `pub(crate)` | `dump` | Gestionnaire de dumps : répertoire cible `dump_dir: PathBuf`, compteur atomique `next_sequence: AtomicU64`. |
| `struct ExchangeDump` | `pub(crate)` | `dump` | Résultat d'un dump de requête : chemin prévu pour la réponse `response_path: PathBuf`. |
| `struct ResponseBodyDump<R>` | `pub(crate)` | `dump` | Adaptateur `Read` TEE : duplique les octets du corps vers un tampon `body: Vec<u8>`, écrit le dump JSON de réponse à l'EOF ou au `Drop`. Champs : `response_body: R`, `response_path`, `status`, `headers`, `body`, `dump_written`. |
| `impl<R: Read> Read for ResponseBodyDump<R>` | `pub(crate)` | `dump` | Délègue la lecture à `response_body`, accumule dans `body`, appelle `write_dump_if_needed()` à EOF. |
| `impl<R> Drop for ResponseBodyDump<R>` | `pub(crate)` | `dump` | Garantit l'écriture du dump même si le corps n'est pas entièrement consommé. |
| `struct RequestDump` | privé | `dump` | Représentation JSON d'une requête capturée : `method`, `url`, `headers`, `body: Value`. Dérive `Serialize`. |
| `struct ResponseDump` | privé | `dump` | Représentation JSON d'une réponse capturée : `status`, `headers`, `body: Value`. Dérive `Serialize`. |
| `struct HeaderDump` | privé | `dump` | Paire `name`/`value` d'un en-tête. Dérive `Debug`, `Serialize`. Implémente `From<&tiny_http::Header>` et `From<(&HeaderName, &HeaderValue)>`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `run_main(args: Args) -> Result<()>` | **pub** | racine | Point d'entrée de la bibliothèque : lit la clé, construit la config, démarre le serveur, dispatche les requêtes dans des threads. |
| `bind_listener(port: Option<u16>) -> Result<(TcpListener, SocketAddr)>` | privé | racine | Lie un `TcpListener` sur `127.0.0.1:<port>` (ou port éphémère). |
| `write_server_info(path: &Path, port: u16) -> Result<()>` | privé | racine | Sérialise `ServerInfo { port, pid }` en JSON sur une ligne dans `path`. Crée les répertoires parents si nécessaire. |
| `forward_request(client: &Client, auth_header: &'static str, config: &ForwardConfig, dump_dir: Option<&ExchangeDumper>, req: Request) -> Result<()>` | privé | racine | Valide la route (`POST /v1/responses`), lit le corps, construit les en-têtes upstream, envoie via `reqwest`, adapte la réponse pour `tiny_http`. |
| `ExchangeDumper::new(dump_dir: PathBuf) -> io::Result<Self>` | `pub(crate)` | `dump` | Crée le répertoire de dump et initialise le compteur de séquence à 1. |
| `ExchangeDumper::dump_request(&self, method: &Method, url: &str, headers: &[Header], body: &[u8]) -> io::Result<ExchangeDump>` | `pub(crate)` | `dump` | Génère le préfixe `{seq:06}-{timestamp_ms}`, écrit `*-request.json`, retourne un `ExchangeDump` pointant vers `*-response.json`. |
| `ExchangeDump::tee_response_body<R: Read>(self, status: u16, headers: &HeaderMap, response_body: R) -> ResponseBodyDump<R>` | `pub(crate)` | `dump` | Construit un `ResponseBodyDump` TEE à partir de la réponse upstream. |
| `ResponseBodyDump::write_dump_if_needed(&mut self)` | privé | `dump` | Écrit le fichier `*-response.json` exactement une fois (garde `dump_written`). |
| `should_redact_header(name: &str) -> bool` | privé | `dump` | Renvoie `true` si l'en-tête est `authorization` ou contient `cookie` (insensible à la casse). |
| `dump_body(body: &[u8]) -> Value` | privé | `dump` | Essaie de parser `body` en JSON ; sinon renvoie `Value::String` (UTF-8 lossy). |
| `write_json_dump(path: &PathBuf, dump: &impl Serialize) -> io::Result<()>` | privé | `dump` | Sérialise `dump` en JSON pretty-printed avec newline finale, écrit atomiquement dans `path`. |
| `read_auth_header_from_stdin() -> Result<&'static str>` | `pub(crate)` | `read_api_key` | Point d'entrée OS-dépendant : délègue vers `read_from_unix_stdin` (Unix) ou `std::io::stdin().read` (Windows). |
| `read_from_unix_stdin(buffer: &mut [u8]) -> io::Result<usize>` | privé (`#[cfg(unix)]`) | `read_api_key` | Appel `read(2)` bas niveau via `libc` ; boucle sur `EINTR`. |
| `read_auth_header_with<F>(read_fn: F) -> Result<&'static str>` | privé | `read_api_key` | Cœur de la lecture : pré-remplit `"Bearer "`, lit en boucle jusqu'à newline/EOF/tampon plein, trim CRLF, valide, alloue, `leak()`, `mlock_str`. |
| `mlock_str(value: &str)` | privé | `read_api_key` | Aligne sur les frontières de pages et appelle `mlock(2)` (Unix) ; no-op sur non-Unix. |
| `validate_auth_header_bytes(key_bytes: &[u8]) -> Result<()>` | privé | `read_api_key` | Vérifie que chaque octet est alphanumérique ASCII ou `'-'`/`'_'`. |
| `pre_main()` | privé (ctor) | `main.rs` | Appelle `coder_process_hardening::pre_main_hardening()` avant le démarrage du processus. |
| `main() -> anyhow::Result<()>` | privé | `main.rs` | Parse les arguments via `clap`, délègue à `run_main`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `BUFFER_SIZE` | privé `const usize` | `read_api_key` | `1024` — taille du tampon de pile pour la lecture stdin. |
| `AUTH_HEADER_PREFIX` | privé `const &[u8]` | `read_api_key` | `b"Bearer "` — préfixe pré-rempli dans le tampon. |
| `AUTHORIZATION_HEADER_NAME` | privé `const &str` | `dump` | `"authorization"` — nom de l'en-tête à rédacter. |
| `REDACTED_HEADER_VALUE` | privé `const &str` | `dump` | `"[REDACTED]"` — valeur de substitution pour les en-têtes sensibles. |
| `NEXT_TEST_DIR` | privé `static AtomicU64` | `dump::tests` | Compteur pour isoler les répertoires de test. |

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` dans cette crate. Les symboles publics sont directement définis
dans `lib.rs` : `Args` et `run_main`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph bin["bin: coder-responses-api-proxy (main.rs)"]
        MAIN["main()"]
        CTOR["pre_main() #[ctor]"]
    end

    subgraph lib["lib: coder_responses_api_proxy (lib.rs)"]
        ARGS["pub struct Args"]
        RUNMAIN["pub fn run_main"]
        FORWARD["fn forward_request"]
        BIND["fn bind_listener"]
        WINFO["fn write_server_info"]
        FWDCFG["struct ForwardConfig"]
        SINFO["struct ServerInfo"]
    end

    subgraph moddump["mod dump (privé)"]
        DUMPER["ExchangeDumper"]
        EXDUMP["ExchangeDump"]
        RBDUMP["ResponseBodyDump (impl Read + Drop)"]
        HDUMP["HeaderDump / RequestDump / ResponseDump"]
    end

    subgraph modkey["mod read_api_key (privé)"]
        READHDR["read_auth_header_from_stdin"]
        READCORE["read_auth_header_with"]
        MLOCK["mlock_str"]
        VALIDATE["validate_auth_header_bytes"]
        UNIXREAD["read_from_unix_stdin (unix)"]
    end

    MAIN --> ARGS
    MAIN --> RUNMAIN
    CTOR -.->|"coder_process_hardening"| HARDENING["coder-process-hardening"]
    RUNMAIN --> READHDR
    RUNMAIN --> BIND
    RUNMAIN --> WINFO
    RUNMAIN --> FORWARD
    RUNMAIN --> DUMPER
    FORWARD --> RBDUMP
    READHDR --> READCORE
    READCORE --> UNIXREAD
    READCORE --> MLOCK
    READCORE --> VALIDATE
    DUMPER --> EXDUMP
    EXDUMP --> RBDUMP
    RBDUMP --> HDUMP
    DUMPER --> HDUMP
```

## 6. Diagramme de flux (traitement d'une requête entrante)

```mermaid
flowchart TD
    A["tiny_http: requête entrante"] --> B{"route == POST /v1/responses ?"}
    B -->|non| C["403 Forbidden — réponse vide"]
    B -->|oui| D["Lire le corps (read_to_end)"]
    D --> E{"dump_dir configuré ?"}
    E -->|oui| F["ExchangeDumper::dump_request → écrit *-request.json\nretourne ExchangeDump"]
    E -->|non| G["pas de dump"]
    F --> H["Construire HeaderMap upstream\n(forwards + remplace Authorization et Host)"]
    G --> H
    H --> I["reqwest::Client::post(upstream_url)\n.headers(...).body(...).send()"]
    I -->|erreur| J["log stderr + retour Ok(())"]
    I -->|ok| K["Filtrer les en-têtes de réponse\n(skip content-length, transfer-encoding...)"]
    K --> L{"dump_dir configuré ?"}
    L -->|oui| M["ExchangeDump::tee_response_body\n→ ResponseBodyDump (impl Read)"]
    L -->|non| N["Box upstream_resp directement"]
    M --> O["tiny_http::Response::new\n(status, headers, body_reader, content_length)"]
    N --> O
    O --> P["req.respond(response)\n(streaming vers client)"]
    P --> Q{"ResponseBodyDump: lecture terminée ?"}
    Q -->|EOF ou Drop| R["write_dump_if_needed\n→ écrit *-response.json"]
```

## 7. Diagramme de séquence (démarrage et première requête)

```mermaid
sequenceDiagram
    participant Priv as Utilisateur privilégié
    participant Bin as coder-responses-api-proxy (bin)
    participant Lib as lib (run_main)
    participant Key as read_api_key
    participant OS as OS (mlock)
    participant Cli as CLI coder (non-privilégié)
    participant OAI as OpenAI API (upstream)

    Priv->>Bin: printenv OPENAI_API_KEY | ./coder-responses-api-proxy --port 60001
    Bin->>Key: read_auth_header_from_stdin()
    Key->>OS: read(STDIN_FILENO, buf, 1024)
    OS-->>Key: n octets
    Key->>Key: validate_auth_header_bytes
    Key->>Key: String::leak() → &'static str
    Key->>OS: mlock(page_start, size)
    Key-->>Lib: &'static str "Bearer sk-..."
    Lib->>Lib: bind_listener(Some(60001))
    Lib->>Lib: write_server_info("/tmp/server-info.json")
    Lib-->>Priv: "responses-api-proxy listening on 127.0.0.1:60001"

    Cli->>Lib: POST /v1/responses (body JSON)
    Lib->>Lib: forward_request (thread spawné)
    Lib->>Lib: ExchangeDumper::dump_request → 000001-...-request.json
    Lib->>OAI: POST https://api.openai.com/v1/responses\nAuthorization: Bearer sk-... [sensitive]
    OAI-->>Lib: 200 OK (SSE stream)
    Lib->>Lib: ResponseBodyDump::read (TEE stream)
    Lib-->>Cli: 200 OK (corps streamé)
    Lib->>Lib: Drop ResponseBodyDump → 000001-...-response.json
```

## 8. Points d'attention

- **Isolation de la clé en mémoire** : la conception va très loin pour limiter
  les copies de la clé. Le tampon de pile est zéroïsé (`Zeroize`) après
  allocation du `String`. Le `String` est immédiatement `.leak()`-é en
  `&'static str` pour éviter tout déplacement. `mlock(2)` empêche le swappage.
  `HeaderValue::from_static` + `set_sensitive(true)` évitent une copie
  supplémentaire. Toute modification de `read_auth_header_with` doit préserver
  ces invariants (commentaire `TAKE CARE WHEN MODIFYING THIS CODE!!!` en tête
  de fonction).

- **`unsafe` dans `read_api_key`** : les appels `libc::read` et `libc::mlock`
  sont les seuls blocs `unsafe` de la crate. Ils sont justifiés : `read(2)`
  avec `STDIN_FILENO` évite le `BufReader` interne de `std::io::stdin()` qui
  peut conserver des octets de la clé dans son tampon. `mlock(2)` nécessite un
  alignement page calculé manuellement (arithmétique sur `usize`).

- **`dump_body` utilise `unwrap_or_else`** : la tentative de parse JSON du corps
  se rabat silencieusement sur `Value::String` sans signaler d'erreur — le
  comportement voulu pour les SSE ou corps non-JSON.

- **Streaming sans tampon** : `reqwest::blocking::Response` implémente `Read`,
  ce qui permet de le passer directement comme corps de `tiny_http::Response`
  sans jamais charger toute la réponse en mémoire — essentiel pour les longues
  réponses SSE. Le timeout reqwest est désactivé (`None`) pour cette même
  raison.

- **`ResponseBodyDump::Drop`** : l'écriture du dump de réponse peut se déclencher
  depuis le destructeur si le corps n'est pas entièrement lu. Les erreurs I/O
  lors de l'écriture dans `Drop` ne paniquent pas — elles sont loguées sur
  `stderr` (le `?` n'est pas utilisable dans `Drop`). `dump_written` garantit
  l'idempotence.

- **Filtrage des en-têtes de réponse** : `content-length`, `transfer-encoding`,
  `connection`, `trailer`, `upgrade` sont retirés avant de passer la réponse à
  `tiny_http`, qui gère ces en-têtes lui-même. Les omettre évite des conflits
  avec l'encodage chunked lors du streaming.

- **Route stricte** : seul exactement `POST /v1/responses` sans query string
  est accepté. C'est un choix de sécurité délibéré pour minimiser la surface
  d'attaque : un utilisateur non-privilégié ne peut pas explorer d'autres
  endpoints de l'API OpenAI via ce proxy.

- **Windows** : `read_from_unix_stdin` n'existe pas sur Windows. La variante
  Windows utilise `std::io::stdin().read()` avec le risque identifié de
  conservation de la clé dans le `BufReader` interne. La note dans le code
  (`should ultimately be replaced`) indique une dette technique connue.

- **`--http-shutdown`** : le handler `GET /shutdown` appelle `std::process::exit(0)`
  sans flush ni teardown propre. C'est intentionnel : l'utilisateur non-privilégié
  peut arrêter le proxy, mais sans pouvoir exécuter de code arbitraire via ce
  vecteur.
