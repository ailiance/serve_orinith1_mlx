# coder-client

> Couche de transport HTTP générique : abstraction `reqwest`, politique de retry
> avec backoff exponentiel, streaming SSE, propagation de traces OpenTelemetry,
> gestion des autorités de certification personnalisées et cookie store Cloudflare
> pour ChatGPT.

| | |
|---|---|
| **Couche** | 1 |
| **Type** | lib + bin (`custom_ca_probe`) |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-client` est la **brique d'infrastructure réseau** du workspace. Elle
fournit :

- Un trait `HttpTransport` (+ implémentation `ReqwestTransport`) pour abstraire
  `reqwest` derrière une interface testable.
- Des types `Request` / `Response` / `PreparedRequestBody` indépendants de
  `reqwest`, permettant la signature de corps (AWS SigV4, etc.) avant envoi.
- Une politique de retry (`RetryPolicy`, `RetryOn`, `run_with_retry`, `backoff`)
  configurable par appel : codes 429, 5xx, erreurs réseau/timeout.
- Un helper SSE (`sse_stream`) transformant un `ByteStream` en canal de frames
  `data:` avec timeout d'inactivité.
- La gestion des CA personnalisées (`AILIANCE_CODER_CA_CERTIFICATE` /
  `SSL_CERT_FILE`) pour les environnements avec proxies TLS interceptants,
  y compris la normalisation des labels OpenSSL `TRUSTED CERTIFICATE` et
  l'extraction de la longueur DER brute pour tronquer les métadonnées `X509_AUX`.
- Un cookie store Cloudflare scoped à ChatGPT (`chatgpt.com`, `chat.openai.com`,
  `chatgpt-staging.com`) — global au processus, restreint aux cookies
  d'infrastructure Cloudflare (liste d'autorisation fixe).
- La propagation de contexte de trace OpenTelemetry sur chaque requête via
  `CoderHttpClient` / `CoderRequestBuilder`.

**Frontières** : la crate ne connaît aucun endpoint, header ou format d'erreur
propres à l'API Coder ou aux LLMs. Elle ne gère pas l'authentification
applicative (JWT, tokens). Elle ne fait aucune I/O fichier sauf lors du chargement
du bundle CA depuis le FS.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-utils-rustls-provider` — initialisation du provider cryptographique
    rustls (appelé une seule fois via `ensure_rustls_crypto_provider()`).
- **Dépendances externes notables** :
  - `reqwest` (features `json`, `rustls-tls-native-roots`, `stream`) — client HTTP.
  - `rustls` + `rustls-native-certs` + `rustls-pki-types` — TLS pour les WebSockets
    et la configuration des CA custom. `rustls-pki-types` fournit aussi l'API
    `pem::*` (importée via `use rustls_pki_types::pem`) employée pour le parsing
    PEM des CA — il n'y a **pas** de crate `pem` directe au `Cargo.toml`.
  - `tokio` (features `macros`, `rt`, `time`, `sync`) — runtime async et canal mpsc.
  - `eventsource-stream` — parsing SSE à partir d'un `ByteStream`.
  - `opentelemetry` + `tracing-opentelemetry` — injection du contexte de trace W3C
    dans les en-têtes HTTP.
  - `serde` + `serde_json` — sérialisation des corps JSON.
  - `zstd` — compression zstd optionnelle des corps de requêtes.
  - `thiserror` — dérivation des types d'erreur.
  - `rand` — gigue (jitter) dans le calcul du backoff.
  - `bytes` — type `Bytes` pour les corps bruts.
  - `futures` — `StreamExt`, `BoxStream`.
  - `http` — `StatusCode`, `HeaderMap`, `Method`.
  - `async-trait` — trait `HttpTransport` async.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-api`, `coder-backend-client`, `coder-cloud-tasks`, `coder-exec-server`,
  `coder-login`, `coder-model-provider`, `coder-rmcp-client`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les 10 modules privés, réexporte l'API publique à plat. |
| `error` | privé | Types d'erreur `TransportError` et `StreamError`. |
| `request` | privé | Types de données `Request`, `RequestBody`, `PreparedRequestBody`, `Response`, `RequestCompression`, et la logique de préparation (compression zstd, headers). |
| `retry` | privé | `RetryPolicy`, `RetryOn`, `backoff`, `run_with_retry`. |
| `transport` | privé | Trait `HttpTransport`, alias `ByteStream`, type `StreamResponse`, implémentation `ReqwestTransport`. |
| `sse` | privé | Fonction `sse_stream` — consomme un `ByteStream` et publie les frames SSE sur un `mpsc::Sender`. |
| `telemetry` | privé | Trait `RequestTelemetry` — hook d'observabilité par requête (statut, durée, tentative). |
| `default_client` | privé | `CoderHttpClient` (wrapper `reqwest::Client` avec injection OTel) et `CoderRequestBuilder` (builder enrichi avec logs debug). |
| `custom_ca` | privé | Gestion des CA personnalisées : sélection de l'env var, parsing PEM, normalisation OpenSSL, DER parsing, construction des clients `reqwest` et `rustls`. |
| `chatgpt_cloudflare_cookies` | privé | Cookie store global filtré Cloudflare pour les hôtes ChatGPT. |
| `chatgpt_hosts` | privé | Prédicat `is_allowed_chatgpt_host` pour la liste d'hôtes ChatGPT autorisés. |
| `bin/custom_ca_probe` | privé | Binaire de test hermétique pour la couverture des scénarios CA en sous-processus. |
| `tests/ca_env` | privé (tests d'intégration) | Tests subprocess complets : sélection d'env var, bundles multi-certs, labels OpenSSL, proxy TLS interceptant. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum TransportError` | **pub** | `error` | Erreurs de transport : `Http { status, url, headers, body }`, `RetryLimit`, `Timeout`, `Network(String)`, `Build(String)`. |
| `enum StreamError` | **pub** | `error` | Erreurs de streaming : `Stream(String)`, `Timeout`. |
| `enum RequestCompression` | **pub** | `request` | Mode de compression du corps : `None` (défaut), `Zstd`. |
| `enum RequestBody` | **pub** | `request` | Variantes de corps : `Json(Value)`, `Raw(Bytes)`. |
| `impl RequestBody` | **pub** | `request` | Méthode `json() -> Option<&Value>`. |
| `struct PreparedRequestBody` | **pub** | `request` | Corps prêt à l'envoi après compression : `headers: HeaderMap`, `body: Option<Bytes>`. |
| `impl PreparedRequestBody` | **pub** | `request` | Méthode `body_bytes() -> Bytes`. |
| `struct Request` | **pub** | `request` | Requête HTTP indépendante de `reqwest` : `method`, `url`, `headers`, `body`, `compression`, `timeout`. |
| `impl Request` | **pub** | `request` | Constructeurs/builder methods + `prepare_body_for_send`. |
| `struct Response` | **pub** | `request` | Réponse HTTP : `status`, `headers`, `body: Bytes`. |
| `struct RetryPolicy` | **pub** | `retry` | Paramètres de retry : `max_attempts: u64`, `base_delay: Duration`, `retry_on: RetryOn`. |
| `struct RetryOn` | **pub** | `retry` | Conditions de retry : `retry_429: bool`, `retry_5xx: bool`, `retry_transport: bool`. |
| `impl RetryOn` | **pub** | `retry` | Méthode `should_retry(err, attempt, max_attempts) -> bool`. |
| `type ByteStream` | **pub** | `transport` | Alias `BoxStream<'static, Result<Bytes, TransportError>>`. |
| `struct StreamResponse` | **pub** | `transport` | Réponse streamée : `status: StatusCode`, `headers: HeaderMap`, `bytes: ByteStream`. |
| `trait HttpTransport` | **pub** | `transport` | Interface async `execute` + `stream` ; `Send + Sync`. |
| `struct ReqwestTransport` | **pub** | `transport` | Implémentation de `HttpTransport` sur `reqwest::Client` (via `CoderHttpClient`). |
| `impl HttpTransport for ReqwestTransport` | **pub** | `transport` | `execute` et `stream` avec logs trace et mapping d'erreurs. |
| `trait RequestTelemetry` | **pub** | `telemetry` | Hook `on_request(attempt, status, error, duration)` ; `Send + Sync`. |
| `struct CoderHttpClient` | **pub** | `default_client` | Wrapper `reqwest::Client` exposant `get`, `post`, `request` → `CoderRequestBuilder`. |
| `impl CoderHttpClient` | **pub** | `default_client` | `new`, `get`, `post`, `request`. |
| `struct CoderRequestBuilder` | **pub** | `default_client` | Builder de requêtes enrichi : injecte le contexte OTel et loggue debug/erreur. Annoté `#[must_use]`. |
| `impl CoderRequestBuilder` | **pub** (sauf `new`, `map`) | `default_client` | `headers`, `header`, `bearer_auth`, `timeout`, `json`, `body`, `send`. |
| `struct HeaderMapInjector<'a>` | privé | `default_client` | Adaptateur `opentelemetry::propagation::Injector` sur `&mut HeaderMap`. |
| `impl Injector for HeaderMapInjector` | privé | `default_client` | `set(key, value)` — insère le header OTel si les conversions sont valides. |
| `enum BuildCustomCaTransportError` | **pub** | `custom_ca` | Erreurs de construction du transport avec CA custom : `ReadCaFile`, `InvalidCaFile`, `RegisterCertificate`, `BuildClientWithCustomCa`, `BuildClientWithSystemRoots`, `RegisterRustlsCertificate`. |
| `impl From<BuildCustomCaTransportError> for io::Error` | **pub** | `custom_ca` | Conversion préservant le `ErrorKind` pour `ReadCaFile`, `InvalidData` pour les erreurs PEM, `other` pour les erreurs de build. |
| `struct ProcessEnv` | privé | `custom_ca` | Implémentation de `EnvSource` lisant le vrai environnement (`env::var`). |
| `impl EnvSource for ProcessEnv` | privé | `custom_ca` | `var(key) -> Option<String>`. |
| `struct ConfiguredCaBundle` | privé | `custom_ca` | Résultat de la sélection d'env var : `source_env: &'static str`, `path: PathBuf`. |
| `impl ConfiguredCaBundle` | privé | `custom_ca` | `load_certificates`, `parse_certificates`, `read_pem_data`, `pem_parse_error`, `invalid_ca_file`. |
| `enum NormalizedPem` | privé | `custom_ca` | `Standard(String)` / `TrustedCertificate(String)` après normalisation des labels OpenSSL. |
| `impl NormalizedPem` | privé | `custom_ca` | `from_pem_data`, `contents`, `sections`, `certificate_der`. |
| `trait EnvSource` | privé | `custom_ca` | Abstraction d'accès aux variables d'environnement (testabilité) : `var`, `non_empty_path`, `configured_ca_bundle`. |
| `struct ChatGptCloudflareCookieStore` | privé | `chatgpt_cloudflare_cookies` | Cookie store `reqwest` filtrant uniquement les cookies Cloudflare pour les hôtes ChatGPT. Champ `jar: Jar`. |
| `impl CookieStore for ChatGptCloudflareCookieStore` | privé | `chatgpt_cloudflare_cookies` | `set_cookies` (filtre hôte + nom Cloudflare) + `cookies` (filtre à la lecture). |
| `struct MapEnv` (test) | privé | `custom_ca::tests` | Fausse implémentation de `EnvSource` sur `HashMap` pour les tests de précédence. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `Request::new(method: Method, url: String) -> Self` | **pub** | `request` | Construit une requête sans corps ni compression. |
| `Request::with_json<T: Serialize>(mut self, body: &T) -> Self` | **pub** | `request` | Sérialise `body` en `RequestBody::Json` via `serde_json::to_value`. |
| `Request::with_raw_body(mut self, body: impl Into<Bytes>) -> Self` | **pub** | `request` | Pose un corps brut `RequestBody::Raw`. |
| `Request::with_compression(mut self, compression: RequestCompression) -> Self` | **pub** | `request` | Active la compression (actuellement zstd niveau 3). |
| `Request::prepare_body_for_send(&self) -> Result<PreparedRequestBody, String>` | **pub** | `request` | Sérialise + compresse le corps, pose les headers `Content-Type` / `Content-Encoding`. |
| `PreparedRequestBody::body_bytes(&self) -> Bytes` | **pub** | `request` | Renvoie les octets du corps ou `Bytes::default()`. |
| `RequestBody::json(&self) -> Option<&Value>` | **pub** | `request` | Accès à la valeur JSON si variante `Json`. |
| `RetryOn::should_retry(&self, err: &TransportError, attempt: u64, max_attempts: u64) -> bool` | **pub** | `retry` | Évalue si une nouvelle tentative est justifiée. |
| `backoff(base: Duration, attempt: u64) -> Duration` | **pub** | `retry` | Backoff exponentiel avec gigue ±10 % : `base * 2^(attempt-1) * jitter`. |
| `run_with_retry<T, F, Fut>(policy: RetryPolicy, make_req: impl FnMut() -> Request, op: F) -> Result<T, TransportError>` | **pub** (async) | `retry` | Boucle de retry selon `RetryPolicy` ; reconstruit la requête à chaque tentative. |
| `ReqwestTransport::new(client: reqwest::Client) -> Self` | **pub** | `transport` | Encapsule le client dans un `CoderHttpClient`. |
| `ReqwestTransport::build(&self, req: Request) -> Result<CoderRequestBuilder, TransportError>` | privé | `transport` | Transforme un `Request` en `CoderRequestBuilder` prêt à envoyer. |
| `ReqwestTransport::map_error(err: reqwest::Error) -> TransportError` | privé | `transport` | Mappe `reqwest::Error` en `Timeout` ou `Network`. |
| `request_body_for_trace(req: &Request) -> String` | privé | `transport` | Formate le corps pour les logs trace (JSON stringifié ou taille en octets). |
| `sse_stream(stream: ByteStream, idle_timeout: Duration, tx: mpsc::Sender<Result<String, StreamError>>)` | **pub** | `sse` | Spawn une tâche Tokio qui forward les frames `data:` SSE ; envoie `Err` en cas de timeout ou d'erreur de parse. |
| `CoderHttpClient::new(inner: reqwest::Client) -> Self` | **pub** | `default_client` | Construit le wrapper. |
| `CoderHttpClient::get<U: IntoUrl>(&self, url: U) -> CoderRequestBuilder` | **pub** | `default_client` | Raccourci GET. |
| `CoderHttpClient::post<U: IntoUrl>(&self, url: U) -> CoderRequestBuilder` | **pub** | `default_client` | Raccourci POST. |
| `CoderHttpClient::request<U: IntoUrl>(&self, method: Method, url: U) -> CoderRequestBuilder` | **pub** | `default_client` | Méthode générique — capture l'URL sous forme `String`. |
| `CoderRequestBuilder::new(builder, method, url) -> Self` | privé | `default_client` | Constructeur interne. |
| `CoderRequestBuilder::map(self, f: impl FnOnce(reqwest::RequestBuilder) -> reqwest::RequestBuilder) -> Self` | privé | `default_client` | Combinateur interne passant `f` au builder interne. |
| `CoderRequestBuilder::headers(self, headers: HeaderMap) -> Self` | **pub** | `default_client` | Ajoute un bloc de headers. |
| `CoderRequestBuilder::header<K, V>(self, key: K, value: V) -> Self` | **pub** | `default_client` | Ajoute un header individuel. |
| `CoderRequestBuilder::bearer_auth<T: Display>(self, token: T) -> Self` | **pub** | `default_client` | Pose le header `Authorization: Bearer <token>`. |
| `CoderRequestBuilder::timeout(self, timeout: Duration) -> Self` | **pub** | `default_client` | Fixe le timeout de requête. |
| `CoderRequestBuilder::json<T: Serialize + ?Sized>(self, value: &T) -> Self` | **pub** | `default_client` | Corps JSON via `reqwest`. |
| `CoderRequestBuilder::body<B: Into<reqwest::Body>>(self, body: B) -> Self` | **pub** | `default_client` | Corps brut. |
| `CoderRequestBuilder::send(self) -> Result<Response, reqwest::Error>` | **pub** (async) | `default_client` | Injecte les headers OTel, envoie la requête, loggue succès/échec en debug. |
| `HeaderMapInjector::set(&mut self, key: &str, value: String)` | privé (trait impl) | `default_client` | Insère un header OTel si les conversions `HeaderName`/`HeaderValue` réussissent. |
| `trace_headers() -> HeaderMap` | privé | `default_client` | Lit le span courant via `tracing-opentelemetry` et injecte le contexte W3C. |
| `build_reqwest_client_with_custom_ca(builder: reqwest::ClientBuilder) -> Result<reqwest::Client, BuildCustomCaTransportError>` | **pub** | `custom_ca` | Point d'entrée production : lit les env vars, charge les certs PEM, force rustls si CA configurée. |
| `maybe_build_rustls_client_config_with_custom_ca() -> Result<Option<Arc<ClientConfig>>, BuildCustomCaTransportError>` | **pub** | `custom_ca` | Variante WebSocket : retourne `Ok(None)` si aucune CA env var n'est positionnée. |
| `build_reqwest_client_for_subprocess_tests(builder: reqwest::ClientBuilder) -> Result<reqwest::Client, BuildCustomCaTransportError>` | **pub** (`#[doc(hidden)]`) | `custom_ca` | Variante test : identique à `build_reqwest_client_with_custom_ca` mais désactive la détection de proxy (évite les panics macOS seatbelt). |
| `build_reqwest_client_with_env(env_source: &dyn EnvSource, builder: reqwest::ClientBuilder) -> Result<reqwest::Client, BuildCustomCaTransportError>` | privé | `custom_ca` | Cœur partagé : sélectionne la CA, charge les certs, appelle `builder.build()`. |
| `maybe_build_rustls_client_config_with_env(env_source: &dyn EnvSource) -> Result<Option<Arc<ClientConfig>>, BuildCustomCaTransportError>` | privé | `custom_ca` | Variante rustls-only : charge les certs natifs + bundle custom dans un `RootCertStore`. |
| `EnvSource::var(&self, key: &str) -> Option<String>` | privé (trait) | `custom_ca` | Lit une variable d'environnement. |
| `EnvSource::non_empty_path(&self, key: &str) -> Option<PathBuf>` | privé (trait, default) | `custom_ca` | Retourne `None` si la valeur est vide (évite `VAR=""` → chemin invalide). |
| `EnvSource::configured_ca_bundle(&self) -> Option<ConfiguredCaBundle>` | privé (trait, default) | `custom_ca` | Retourne la CA sélectionnée : `AILIANCE_CODER_CA_CERTIFICATE` > `SSL_CERT_FILE`. |
| `ProcessEnv::var(&self, key: &str) -> Option<String>` | privé | `custom_ca` | Appelle `env::var(key).ok()`. |
| `ConfiguredCaBundle::load_certificates(&self) -> Result<Vec<CertificateDer<'static>>, BuildCustomCaTransportError>` | privé | `custom_ca` | Orchestre logs + appel `parse_certificates`. |
| `ConfiguredCaBundle::parse_certificates(&self) -> Result<Vec<CertificateDer<'static>>, BuildCustomCaTransportError>` | privé | `custom_ca` | Lit PEM, normalise, itère les sections, filtre CRL, extrait DER. |
| `ConfiguredCaBundle::read_pem_data(&self) -> Result<Vec<u8>, BuildCustomCaTransportError>` | privé | `custom_ca` | `fs::read` avec wrapping d'erreur. |
| `ConfiguredCaBundle::pem_parse_error(&self, error: &pem::Error) -> BuildCustomCaTransportError` | privé | `custom_ca` | Mappe `pem::Error` → `InvalidCaFile` avec message lisible. |
| `ConfiguredCaBundle::invalid_ca_file(&self, detail: impl Display) -> BuildCustomCaTransportError` | privé | `custom_ca` | Construit `BuildCustomCaTransportError::InvalidCaFile` avec path et hint. |
| `NormalizedPem::from_pem_data(source_env, path, pem_data: &[u8]) -> Self` | privé | `custom_ca` | Détecte `TRUSTED CERTIFICATE` et remplace les labels pour compatibilité rustls. |
| `NormalizedPem::contents(&self) -> &str` | privé | `custom_ca` | Accès uniforme au contenu normalisé. |
| `NormalizedPem::sections(&self) -> impl Iterator<Item = Result<PemSection, pem::Error>>` | privé | `custom_ca` | Itère les sections PEM via `PemSection::pem_slice_iter`. |
| `NormalizedPem::certificate_der<'a>(&self, der: &'a [u8]) -> Option<&'a [u8]>` | privé | `custom_ca` | Pour `TrustedCertificate`, tronque les métadonnées `X509_AUX` via `first_der_item`. |
| `first_der_item(der: &[u8]) -> Option<&[u8]>` | privé | `custom_ca` | Retourne la tranche du premier objet DER ASN.1. |
| `der_item_length(der: &[u8]) -> Option<usize>` | privé | `custom_ca` | Parse la longueur DER (forme courte et longue, rejette les longueurs indéfinies). |
| `with_chatgpt_cloudflare_cookie_store(builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder` | **pub** | `chatgpt_cloudflare_cookies` | Attache le store Cloudflare global au builder. |
| `ChatGptCloudflareCookieStore::set_cookies(...)` | privé (impl CookieStore) | `chatgpt_cloudflare_cookies` | Filtre par hôte ChatGPT HTTPS puis par nom de cookie Cloudflare avant de déléguer à `Jar`. |
| `ChatGptCloudflareCookieStore::cookies(url) -> Option<HeaderValue>` | privé (impl CookieStore) | `chatgpt_cloudflare_cookies` | Lit les cookies Cloudflare depuis `Jar`, filtre à la lecture via `only_cloudflare_cookies`. |
| `is_chatgpt_cookie_url(url: &reqwest::Url) -> bool` | privé | `chatgpt_cloudflare_cookies` | Vérifie HTTPS + host dans la liste autorisée. |
| `is_allowed_cloudflare_set_cookie_header(header: &HeaderValue) -> bool` | privé | `chatgpt_cloudflare_cookies` | Parse le nom du cookie depuis le header `Set-Cookie` et vérifie la liste. |
| `set_cookie_name(header: &str) -> Option<&str>` | privé | `chatgpt_cloudflare_cookies` | Extrait le nom (`name=value; ...`) d'un header `Set-Cookie`. |
| `only_cloudflare_cookies(header: HeaderValue) -> Option<HeaderValue>` | privé | `chatgpt_cloudflare_cookies` | Filtre la valeur du header `Cookie` en ne gardant que les noms Cloudflare. |
| `is_allowed_cloudflare_cookie_name(name: &str) -> bool` | privé | `chatgpt_cloudflare_cookies` | Vérifie contre la liste d'autorisation documentée (Cloudflare cookies + préfixe `cf_chl_`). |
| `is_allowed_chatgpt_host(host: &str) -> bool` | **pub** | `chatgpt_hosts` | Accepte les hôtes exacts et les sous-domaines de `chatgpt.com` et `chatgpt-staging.com`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `AILIANCE_CODER_CA_CERT_ENV` | **pub** `const &str` | `custom_ca` | `"AILIANCE_CODER_CA_CERTIFICATE"` — variable d'environnement prioritaire pour la CA custom. |
| `SSL_CERT_FILE_ENV` | **pub** `const &str` | `custom_ca` | `"SSL_CERT_FILE"` — variable de repli standard. |
| `CA_CERT_HINT` | privé `const &str` | `custom_ca` | Message d'aide inclus dans tous les messages d'erreur de chargement de CA. |
| `SHARED_CHATGPT_CLOUDFLARE_COOKIE_STORE` | privé `static LazyLock<Arc<ChatGptCloudflareCookieStore>>` | `chatgpt_cloudflare_cookies` | Cookie store global unique au processus, initialisé une seule fois. |
| `EXACT_HOSTS` | privé `const &[&str]` (local) | `chatgpt_hosts` | `["chatgpt.com", "chat.openai.com", "chatgpt-staging.com"]` |
| `SUBDOMAIN_SUFFIXES` | privé `const &[&str]` (local) | `chatgpt_hosts` | `[".chatgpt.com", ".chatgpt-staging.com"]` |
| `PROBE_TLS13_ENV` | privé `const &str` | `bin/custom_ca_probe` | `"AILIANCE_CODER_CUSTOM_CA_PROBE_TLS13"` — active TLS 1.3 minimum dans le binaire probe. |
| `PROBE_PROXY_ENV` | privé `const &str` | `bin/custom_ca_probe` | `"AILIANCE_CODER_CUSTOM_CA_PROBE_PROXY"` — URL proxy HTTPS pour le binaire probe. |
| `PROBE_URL_ENV` | privé `const &str` | `bin/custom_ca_probe` | `"AILIANCE_CODER_CUSTOM_CA_PROBE_URL"` — URL cible du POST de test. |
| `type PemSection` | privé `type` | `custom_ca` | Alias `(SectionKind, Vec<u8>)` — tuple de sortie du parser PEM. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `with_chatgpt_cloudflare_cookie_store` | `chatgpt_cloudflare_cookies::with_chatgpt_cloudflare_cookie_store` |
| `is_allowed_chatgpt_host` | `chatgpt_hosts::is_allowed_chatgpt_host` |
| `BuildCustomCaTransportError` | `custom_ca::BuildCustomCaTransportError` |
| `build_reqwest_client_for_subprocess_tests` | `custom_ca::build_reqwest_client_for_subprocess_tests` (`#[doc(hidden)]`) |
| `build_reqwest_client_with_custom_ca` | `custom_ca::build_reqwest_client_with_custom_ca` |
| `maybe_build_rustls_client_config_with_custom_ca` | `custom_ca::maybe_build_rustls_client_config_with_custom_ca` |
| `CoderHttpClient` | `default_client::CoderHttpClient` |
| `CoderRequestBuilder` | `default_client::CoderRequestBuilder` |
| `StreamError` | `error::StreamError` |
| `TransportError` | `error::TransportError` |
| `PreparedRequestBody` | `request::PreparedRequestBody` |
| `Request` | `request::Request` |
| `RequestBody` | `request::RequestBody` |
| `RequestCompression` | `request::RequestCompression` |
| `Response` | `request::Response` |
| `RetryOn` | `retry::RetryOn` |
| `RetryPolicy` | `retry::RetryPolicy` |
| `backoff` | `retry::backoff` |
| `run_with_retry` | `retry::run_with_retry` |
| `sse_stream` | `sse::sse_stream` |
| `RequestTelemetry` | `telemetry::RequestTelemetry` |
| `ByteStream` | `transport::ByteStream` |
| `HttpTransport` | `transport::HttpTransport` |
| `ReqwestTransport` | `transport::ReqwestTransport` |
| `StreamResponse` | `transport::StreamResponse` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_client (lib.rs)"]
        REEXPORT["pub use — façade plate"]
    end

    subgraph moderror["mod error (privé)"]
        TE["TransportError"]
        SE["StreamError"]
    end

    subgraph modrequest["mod request (privé)"]
        REQ["Request / RequestBody<br/>PreparedRequestBody / Response<br/>RequestCompression"]
    end

    subgraph modretry["mod retry (privé)"]
        RP["RetryPolicy / RetryOn"]
        BACKOFF["backoff()"]
        RWR["run_with_retry()"]
        RWR --> RP
        RWR --> BACKOFF
    end

    subgraph modtransport["mod transport (privé)"]
        HT["trait HttpTransport"]
        RT["ReqwestTransport"]
        BS["type ByteStream"]
        SR["StreamResponse"]
        RT --> HT
    end

    subgraph modsse["mod sse (privé)"]
        SSE["sse_stream()"]
    end

    subgraph modtelemetry["mod telemetry (privé)"]
        REQT["trait RequestTelemetry"]
    end

    subgraph moddefault["mod default_client (privé)"]
        CHC["CoderHttpClient"]
        CRB["CoderRequestBuilder"]
        HMI["HeaderMapInjector<br/>(privé)"]
        TH["trace_headers()<br/>(privé)"]
        CHC --> CRB
        CRB --> TH
        TH --> HMI
    end

    subgraph modcustomca["mod custom_ca (privé)"]
        BCCA["build_reqwest_client_with_custom_ca"]
        MBRCC["maybe_build_rustls_client_config_with_custom_ca"]
        BCCAENV["build_reqwest_client_with_env (privé)"]
        BCCAT["build_reqwest_client_for_subprocess_tests"]
        BCCE["BuildCustomCaTransportError"]
        ENV["trait EnvSource (privé)"]
        PE["ProcessEnv (privé)"]
        CCB["ConfiguredCaBundle (privé)"]
        NP["NormalizedPem (privé)"]
        DER["der_item_length / first_der_item (privé)"]
        BCCA --> BCCAENV
        BCCAT --> BCCAENV
        MBRCC --> ENV
        BCCAENV --> ENV
        BCCAENV --> CCB
        CCB --> NP
        NP --> DER
        PE --> ENV
    end

    subgraph modcookies["mod chatgpt_cloudflare_cookies (privé)"]
        WCFC["with_chatgpt_cloudflare_cookie_store"]
        CGCS["ChatGptCloudflareCookieStore (privé)"]
        STORE["SHARED...COOKIE_STORE (LazyLock, privé)"]
        WCFC --> STORE
        STORE --> CGCS
    end

    subgraph modchathosts["mod chatgpt_hosts (privé)"]
        ACH["is_allowed_chatgpt_host"]
    end

    RT --> CHC
    RT --> REQ
    RT --> TE
    RWR --> TE
    RWR --> REQ
    SSE --> SE
    SSE --> BS
    CHC --> HT
    CGCS --> ACH
    REEXPORT --> TE
    REEXPORT --> SE
    REEXPORT --> REQ
    REEXPORT --> RP
    REEXPORT --> BACKOFF
    REEXPORT --> RWR
    REEXPORT --> HT
    REEXPORT --> RT
    REEXPORT --> BS
    REEXPORT --> SR
    REEXPORT --> SSE
    REEXPORT --> REQT
    REEXPORT --> CHC
    REEXPORT --> CRB
    REEXPORT --> BCCA
    REEXPORT --> MBRCC
    REEXPORT --> BCCAT
    REEXPORT --> BCCE
    REEXPORT --> WCFC
    REEXPORT --> ACH
```

## 6. Diagramme de flux (requête HTTP avec retry et CA custom)

```mermaid
flowchart TD
    A["Appelant : run_with_retry(policy, make_req, op)"] --> B["Boucle attempt = 0..=max_attempts"]
    B --> C["make_req() → Request"]
    C --> D["ReqwestTransport::build(req)"]
    D --> E["req.prepare_body_for_send()"]
    E --> F{"compression ?"}
    F -->|"Zstd"| G["zstd::encode(json, level=3)<br/>+ header Content-Encoding: zstd"]
    F -->|"None"| H["serde_json::to_vec(body)<br/>+ header Content-Type: application/json"]
    G --> I["CoderRequestBuilder"]
    H --> I
    I --> J["CoderRequestBuilder::send()"]
    J --> K["trace_headers() — injection OTel W3C"]
    K --> L["reqwest::RequestBuilder::send().await"]
    L --> M{"succès ?"}
    M -->|"2xx"| N["→ Ok(Response)"]
    M -->|"erreur HTTP"| O["TransportError::Http"]
    M -->|"timeout"| P["TransportError::Timeout"]
    M -->|"réseau"| Q["TransportError::Network"]
    O --> R{"RetryOn::should_retry ?"}
    P --> R
    Q --> R
    R -->|"oui"| S["sleep(backoff(base, attempt+1))"]
    S --> B
    R -->|"non"| T["→ Err(TransportError)"]
    N --> U["→ Ok(T)"]
```

## 7. Diagramme de séquence (chargement CA custom + requête TLS)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (ex. coder-api)"
    participant BCA as "build_reqwest_client_with_custom_ca"
    participant ENV as "ProcessEnv (EnvSource)"
    participant CCB as "ConfiguredCaBundle"
    participant FS as "Système de fichiers"
    participant NP as "NormalizedPem"
    participant RQ as "reqwest::ClientBuilder"
    participant RT as "ReqwestTransport"
    participant NET as "Serveur distant (TLS)"

    Caller->>BCA: build_reqwest_client_with_custom_ca(builder)
    BCA->>ENV: configured_ca_bundle()
    ENV-->>BCA: Some(ConfiguredCaBundle { source_env, path })
    BCA->>BCA: ensure_rustls_crypto_provider()
    BCA->>CCB: load_certificates()
    CCB->>FS: fs::read(path)
    FS-->>CCB: Ok(pem_data)
    CCB->>NP: from_pem_data(source_env, path, pem_data)
    alt "TRUSTED CERTIFICATE" détecté
        NP-->>CCB: TrustedCertificate(normalized)
    else labels standard
        NP-->>CCB: Standard(pem)
    end
    loop pour chaque section PEM
        CCB->>NP: sections() → (SectionKind, der)
        alt SectionKind::Certificate
            CCB->>NP: certificate_der(der)
            NP-->>CCB: Some(trimmed_der)
            CCB->>CCB: Vec::push(CertificateDer)
        else SectionKind::Crl
            CCB->>CCB: log info CRL ignorée
        end
    end
    CCB-->>BCA: Ok(Vec<CertificateDer>)
    loop pour chaque cert
        BCA->>RQ: add_root_certificate(cert)
    end
    BCA->>RQ: use_rustls_tls() + build()
    RQ-->>BCA: Ok(reqwest::Client)
    BCA-->>Caller: Ok(reqwest::Client)
    Caller->>RT: ReqwestTransport::new(client)
    Caller->>RT: execute(Request)
    RT->>NET: HTTPS avec CA bundle chargée
    NET-->>RT: 200 OK
    RT-->>Caller: Ok(Response)
```

## 8. Points d'attention

### Herméticité des tests CA (macOS seatbelt)

Sur macOS, `reqwest::Client::builder().build()` peut paniquer dans
`system-configuration` lors de la détection de proxy si le processus est sous
seatbelt. `build_reqwest_client_for_subprocess_tests` désactive la détection de
proxy (`.no_proxy()`) pour éviter ce cas. Les tests subprocess (`tests/ca_env.rs`)
purgent également toutes les variables d'environnement proxy héritées avant chaque
lancement (`HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY`, `NO_PROXY`, etc.).

### Cookie store global (`SHARED_CHATGPT_CLOUDFLARE_COOKIE_STORE`)

Le store est un `static LazyLock<Arc<...>>` — partagé entre tous les clients
`reqwest` du processus ayant appelé `with_chatgpt_cloudflare_cookie_store`. La
contrainte documentée en commentaire est impérative : **jamais de données de
session ou d'authentification ChatGPT dans ce store**. Seuls les cookies
d'infrastructure Cloudflare (liste fixe + préfixe `cf_chl_`) y sont acceptés.
Les cookies sont rejetés silencieusement à la lecture pour les hôtes non-ChatGPT
et à l'écriture pour les noms non-Cloudflare.

### Parsing DER manuel (`der_item_length`)

La fonction `der_item_length` implémente manuellement la lecture de longueur
ASN.1 DER (forme courte, forme longue) pour extraire le premier objet DER d'un
bloc `TRUSTED CERTIFICATE` OpenSSL (qui peut contenir des métadonnées `X509_AUX`
après le certificat). C'est un code de bas niveau sans dépendance vers un
vrai parser ASN.1 — intentionnel pour rester léger et ciblé. La limitation connue
est documentée : un bundle valide + CRL malformée échoue à charger (le parser
`rustls-pki-types` ne peut pas classifier le bloc CRL avant d'échouer).

### `unwrap` dans le binaire probe et les tests

Le module `custom_ca` et les tests subprocess utilisent `unwrap_or_else(|e| panic!(...))` explicitement dans les corps de thread spawné et dans les helpers de test — c'est le seul endroit acceptable dans ce codebase (pas dans le code de production de la lib). La lib elle-même ne contient pas de `unwrap` non gardé.

### Compression et signing de corps

`prepare_body_for_send` est conçu pour la signature de corps (AWS SigV4) : il
retourne les octets finaux **sans muter la requête originale**, permettant au
signataire de travailler sur les octets effectivement envoyés. La combinaison
`Raw + compression != None` est explicitement rejetée (erreur `String`).
Si `Content-Encoding` est déjà positionné manuellement et que la compression est
demandée, une erreur est retournée pour éviter un double-encodage silencieux.

### Trait `HttpTransport` et `async-trait`

`HttpTransport` utilise `async-trait` pour contourner la limitation Rust sur les
méthodes `async` dans les traits (objet-sûreté). Cela génère des `Box<dyn Future>`
à l'exécution — coût minimal en pratique (requêtes réseau). La combinaison
`Send + Sync` sur le trait est nécessaire pour les tokio multi-thread.

### Sélection de la CA : précédence et valeurs vides

`AILIANCE_CODER_CA_CERTIFICATE` l'emporte sur `SSL_CERT_FILE`. Une valeur vide
(`VAR=""`) est traitée comme absente via `non_empty_path` — ce qui évite qu'un
`export AILIANCE_CODER_CA_CERTIFICATE=` accidentel déclenche une tentative d'ouverture
du répertoire courant comme bundle PEM.
