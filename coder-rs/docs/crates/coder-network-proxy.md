<!--
Documentation détaillée de la crate coder-network-proxy.
Inventaire COMPLET (items publics ET privés, visibilité indiquée).
Symboles extraits du code réel. Rédaction en français ; identifiants Rust conservés.
-->

# coder-network-proxy

> Proxy local d'application de politique réseau pour Coder. Il expose un proxy
> HTTP et un proxy SOCKS5 en loopback, applique une politique allow/deny par
> domaine, un mode « limited » (lecture seule), et peut intercepter le TLS (MITM)
> pour faire respecter la politique sur les requêtes HTTPS internes.

| | |
|---|---|
| **Couche** | 2 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-network-proxy` est la **couche d'application de politique réseau** que
Coder place entre les processus enfants (commandes du modèle) et Internet. Elle
fait tourner deux écouteurs locaux :

- un **proxy HTTP** (par défaut `127.0.0.1:3128`) qui gère les requêtes en
  forme absolue et les tunnels `CONNECT` (HTTPS / WebSocket) ;
- un **proxy SOCKS5** (par défaut `127.0.0.1:8081`, activé par défaut), avec
  relais UDP optionnel.

Sur chaque requête, elle évalue une **politique de domaine** (`allow`/`deny`,
caractères génériques `*.host` et `**.host`, le joker global `*` étant rejeté
hors allowlist) puis applique selon le **mode** :

- **`full`** : toutes les méthodes HTTP autorisées, `CONNECT` tunnelé
  directement.
- **`limited`** : seules `GET`/`HEAD`/`OPTIONS` sont autorisées ; un `CONNECT`
  HTTPS exige le MITM pour pouvoir contraindre la méthode des requêtes internes,
  sinon il est bloqué ; SOCKS5 est entièrement bloqué.

Responsabilités complémentaires :

- **Protection réseau local/privé** (anti-SSRF) : quand `allow_local_binding`
  est faux, les littéraux IP loopback/privés/link-local et les noms qui
  **résolvent** vers de telles plages sont bloqués (best-effort DNS).
- **MITM HTTPS** : génère/charge une CA locale sous `$AILIANCE_CODER_HOME/proxy/`,
  émet des certificats feuille par hôte, termine le TLS et applique les
  **hooks** (strip/inject d'en-têtes par hôte/méthode/chemin).
- **Réécriture d'environnement** pour les enfants (`HTTP_PROXY`, `ALL_PROXY`,
  `NO_PROXY`, bundles CA…), via `apply_to_env`.
- **Audit OTEL** : émission d'événements `coder.network_proxy.policy_decision`
  (cible `coder_otel.network_proxy`) pour chaque décision.
- **API de bibliothèque** (`NetworkProxy::builder()`) avec hook de décision
  (`NetworkPolicyDecider`) permettant de mapper des approbations exec vers le
  réseau (override des seuls blocages `not_allowed`).

**Frontières** : la crate ne décide **pas** de la configuration globale (elle
lit une config fournie), ne gère **pas** les approbations exec elles-mêmes (elle
reçoit un decider), et le proxy unix-socket via l'en-tête `x-unix-socket` est
**macOS-only**. Elle ne tente pas de prévenir totalement le DNS rebinding (best
effort uniquement).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-utils-absolute-path` — normalisation/validation des chemins absolus
    (sockets unix, fichiers de secrets, bundle CA).
  - `coder-utils-home-dir` — résolution de `$AILIANCE_CODER_HOME` pour la CA MITM.
  - `coder-utils-rustls-provider` — installation du provider crypto rustls
    (`ensure_rustls_crypto_provider`).
- **Dépendances externes notables** :
  - **Pile Rama** (`rama-core`, `rama-http`, `rama-http-backend`, `rama-net`,
    `rama-socks5`, `rama-tcp`, `rama-tls-rustls`, et `rama-unix` sur Unix) —
    serveurs/clients HTTP, SOCKS5, TLS rustls, et FFI rcgen pour la CA.
  - `tokio` (full) — runtime asynchrone, listeners, `RwLock`, `lookup_host`.
  - `globset` — compilation des patterns de domaines et matchers de hooks.
  - `serde` / `serde_json` — (dé)sérialisation de la config et des réponses.
  - `url` — parsing d'adresses host:port et de hosts de contraintes.
  - `rustls-native-certs`, `sha2`, `base64` — bundle CA (racines système + CA
    managée, nommé par hash SHA-256, encodage PEM).
  - `chrono` / `time` — horodatage RFC3339 des audits / timestamps Unix.
  - `clap` (derive) — `Args` (CLI).
  - `anyhow`, `thiserror`, `tracing`, `async-trait`.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-config`, `coder-core`, `coder-protocol`, `coder-sandboxing`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade : déclare les modules privés et réexporte l'API publique (`pub use`). Pose `#![deny(clippy::print_stdout, clippy::print_stderr)]`. |
| `config` | privé (`mod config`) | Modèle de configuration (`NetworkProxyConfig`/`NetworkProxySettings`), permissions de domaines/sockets, modes, résolution d'adresses, clamping loopback. |
| `policy` | privé (`mod policy`) | Normalisation des hosts, classification IP non-publiques (SSRF), compilation des globsets allow/deny, `DomainPattern` pour les contraintes. |
| `network_policy` | privé (`mod network_policy`) | Cœur de décision (`evaluate_host_policy`), trait `NetworkPolicyDecider`, types de décision/source, émission des événements d'audit OTEL. |
| `state` | privé (`mod state`) | `build_config_state`, validation contre `NetworkProxyConstraints` (config managée), config partielle, réexports depuis `runtime`. |
| `runtime` | privé (`mod runtime`) | `NetworkProxyState` (vue live, reload-on-demand), `ConfigState`, traits `ConfigReloader`/`BlockedRequestObserver`, `host_blocked`, métadonnées d'audit, télémétrie des blocages. |
| `proxy` | privé (`mod proxy`) | `NetworkProxy`/builder/handle, réservation des listeners loopback, réécriture d'environnement (`apply_to_env`), constantes d'env. |
| `http_proxy` | privé (`mod http_proxy`) | Serveur proxy HTTP : `CONNECT`, requêtes en forme absolue, escape hatch `x-unix-socket`, garde de méthode/MITM, réponses bloquées. |
| `socks5` | privé (`mod socks5`) | Serveur proxy SOCKS5 TCP + inspecteur UDP, gardes de mode/MITM, décision de politique. |
| `mitm` | privé (`mod mitm`) | Terminaison du tunnel `CONNECT` avec cert feuille, application de politique sur les requêtes HTTPS internes, inspection optionnelle de corps. |
| `mitm_hook` | privé (`mod mitm_hook`) | Modèle de hooks MITM (match host/méthode/chemin/query/headers), compilation, évaluation, résolution des secrets injectés. |
| `certs` | privé (`mod certs`) | CA MITM managée : génération/chargement, émission de certs par hôte, bundle CA atomique, clés d'env CA, validations FS. |
| `connect_policy` | privé (`mod connect_policy`) | `TargetCheckedTcpConnector` : connecteur TCP qui rejette les cibles non-publiques selon `allow_local_binding`. |
| `upstream` | privé (`mod upstream`) | `UpstreamClient` : client HTTP/HTTPS amont (direct, via proxy d'env, ou unix-socket macOS) avec TLS rustls. |
| `reasons` | privé (`mod reasons`) | Constantes de raisons de blocage (`not_allowed`, `denied`, …). |
| `responses` | privé (`mod responses`) | Constructeurs de réponses HTTP (texte/JSON), en-têtes `x-proxy-error`, messages. |
| `mitm_tests` | privé (`cfg(test)`, `#[path]` depuis `mitm`) | Tests d'intégration MITM (fichier `src/mitm_tests.rs`). |

> Tous les modules sont **privés** ; l'API publique est exposée à plat à la
> racine via `pub use` (voir §4.4).

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

#### Module `config`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct NetworkProxyConfig` | **pub** | Racine de config, contient `network: NetworkProxySettings`. |
| `struct NetworkProxySettings` | privé (réexporté ? non, voir note) | Réglages réseau effectifs (enabled, urls, mode, domaines, unix-sockets, mitm…). Sérialise via `#[serde(default)]`. |
| `enum NetworkDomainPermission` | **pub** | `None < Allow < Deny` (`Ord` encode la précédence ; deny gagne). |
| `struct NetworkDomainPermissionEntry` | **pub** | Couple `pattern` + `permission`. |
| `struct NetworkDomainPermissions` | **pub** | Liste d'entrées, (dé)sérialisée comme map ; `Serialize`/`Deserialize` custom. |
| `impl Serialize for NetworkDomainPermissions` | privé (trait impl) | Sérialise les `effective_entries()` en `BTreeMap`. |
| `impl Deserialize for NetworkDomainPermissions` | privé (trait impl) | Désérialise depuis un `BTreeMap<String, NetworkDomainPermission>`. |
| `enum NetworkUnixSocketPermission` | **pub** | `Allow`/`Deny` pour un chemin de socket. |
| `struct NetworkUnixSocketPermissions` | **pub** | Map `path -> permission` (`#[serde(flatten)]`). |
| `enum NetworkMode` | **pub** | `Limited` / `Full` (défaut). |
| `struct RuntimeConfig` | **pub** | `http_addr`/`socks_addr` résolues. |
| `struct UnixStyleAbsolutePath` | `pub(crate)` | Chemin de socket « unix-style » absolu (`/…`). |
| `enum ValidatedUnixSocketPath` | `pub(crate)` | `Native(AbsolutePathBuf)` ou `UnixStyleAbsolute`. |
| `struct SocketAddressParts` | privé | `host` + `port` issus du parsing d'adresse. |

#### Module `policy`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Host` | **pub** | Host normalisé pour l'évaluation de politique. |
| `enum GlobalWildcard` | privé | `Allow`/`Reject` — politique de joker global lors de la compilation des globsets. |
| `enum DomainPattern` | `pub(crate)` | `ApexAndSubdomains` / `SubdomainsOnly` / `Exact` ; comparaisons de contraintes. |

#### Module `network_policy`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum NetworkProtocol` | **pub** | `Http`, `HttpsConnect`, `Socks5Tcp`, `Socks5Udp`. |
| `enum NetworkPolicyDecision` | **pub** | `Deny`/`Ask` (sérialisé lowercase). |
| `enum NetworkDecisionSource` | **pub** | `BaselinePolicy`, `ModeGuard`, `ProxyState`, `Decider`. |
| `struct NetworkPolicyRequest` | **pub** | Requête évaluée (protocole, host, port, client, méthode, command, exec_policy_hint). |
| `struct NetworkPolicyRequestArgs` | **pub** | Args de construction de `NetworkPolicyRequest`. |
| `enum NetworkDecision` | **pub** | `Allow` ou `Deny { reason, source, decision }`. |
| `trait NetworkPolicyDecider` | **pub** (`async_trait`) | Hook de décision asynchrone (`decide`). |
| `impl NetworkPolicyDecider for Arc<D>` | privé (trait impl) | Délégation à travers `Arc`. |
| `impl NetworkPolicyDecider for F` (closure) | privé (trait impl) | Permet d'utiliser une closure `Fn -> Future` comme decider. |
| `struct BlockDecisionAuditEventArgs<'a>` | `pub(crate)` | Args des événements d'audit non-domaine. |
| `struct PolicyAuditEventArgs<'a>` | privé | Args complets d'un événement d'audit. |
| `struct CapturedEvent` (test_support) | `pub(crate)` (`cfg(test)`) | Événement tracing capturé pour les tests. |
| `struct EventCollector` (test_support) | privé (`cfg(test)`) | `Subscriber` collectant les événements. |
| `struct FieldVisitor` (test_support) | privé (`cfg(test)`) | Visiteur de champs tracing. |

#### Module `runtime`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct NetworkProxyAuditMetadata` | **pub** | Métadonnées d'audit (conversation, version, compte, modèle…). |
| `enum HostBlockReason` | **pub** | `Denied`, `NotAllowed`, `NotAllowedLocal`. |
| `enum HostBlockDecision` | **pub** | `Allowed` / `Blocked(HostBlockReason)`. |
| `struct BlockedRequest` | **pub** (`Serialize`) | Entrée de télémétrie de blocage. |
| `struct BlockedRequestArgs` | **pub** | Args de construction de `BlockedRequest`. |
| `struct ConfigState` | **pub** (`Clone`) | État compilé : config, globsets allow/deny, état MITM, hooks, contraintes, buffer de blocages. |
| `trait ConfigReloader` | **pub** (`async_trait`) | Source de rechargement de config (`maybe_reload`, `reload_now`, `source_label`). |
| `trait BlockedRequestObserver` | **pub** (`async_trait`) | Observateur de requêtes bloquées. |
| `impl BlockedRequestObserver for Arc<O>` | privé (trait impl) | Délégation via `Arc`. |
| `impl BlockedRequestObserver for F` (closure) | privé (trait impl) | Closure comme observateur. |
| `struct NetworkProxyState` | **pub** | Vue live de la politique (reload-on-demand), cœur exécutif. |
| `impl Debug/Clone for NetworkProxyState` | privé (trait impl) | Debug non-exhaustif (pas de secrets) ; clone partagé. |
| `enum DomainListKind` | privé | `Allow`/`Deny` — paramétrage de `update_domain_list`. |
| `struct NoopReloader` (test) | privé (`cfg(test)`) | Reloader inerte pour les tests. |

#### Module `state`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct NetworkProxyConstraints` | **pub** | Bornes imposées par la config managée (mode max, domaines, etc.). |
| `struct PartialNetworkProxyConfig` | **pub** (`Deserialize`) | Config partielle (overlay). |
| `struct PartialNetworkConfig` | **pub** (`Deserialize`) | Champs réseau optionnels (overlay). |
| `enum NetworkProxyConstraintError` | **pub** (`thiserror::Error`) | `InvalidValue { field_name, candidate, allowed }`. |

#### Module `proxy`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Args` | **pub** (`clap::Parser`) | Args CLI du binaire (vide). |
| `struct ReservedListeners` | privé | Listeners std réservés (HTTP/SOCKS) sous `Mutex`. |
| `struct ReservedListenerSet` | privé | Paire de listeners réservés avant `into_reserved_listeners`. |
| `struct NetworkProxyBuilder` | **pub** | Builder de `NetworkProxy`. |
| `impl Default for NetworkProxyBuilder` | privé (trait impl) | `managed_by_coder = true` par défaut. |
| `struct NetworkProxyRuntimeSettings` | privé | Réglages runtime mutables (local binding, unix sockets, bundle CA). |
| `struct NetworkProxy` | **pub** | Proxy construit, prêt à `run()`. |
| `impl Debug/PartialEq/Eq for NetworkProxy` | privé (trait impl) | Debug non-exhaustif ; égalité sur adresses + runtime settings. |
| `struct NetworkProxyHandle` | **pub** | Handle des tâches HTTP/SOCKS (`wait`/`shutdown`). |
| `impl Drop for NetworkProxyHandle` | privé (trait impl) | Abort des tâches si non complété. |

#### Module `http_proxy`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ConnectMitmEnabled` | privé | Marqueur d'extension : MITM requis pour ce `CONNECT`. |
| `struct BlockedResponse<'a>` | privé (`Serialize`) | Corps JSON d'une réponse 403 bloquée. |

#### Module `mitm`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct MitmState` | **pub** | CA + client amont + flags d'inspection pour terminer un CONNECT. |
| `struct MitmUpstreamConfig` | `pub(crate)` | Config amont MITM (upstream proxy, local binding). |
| `struct MitmPolicyContext` | privé | Contexte de politique (host/port/mode/state). |
| `struct MitmRequestContext` | privé | `policy` + `Arc<MitmState>`. |
| `enum MitmPolicyDecision` | privé | `Allow { hook_actions }` / `Block(Response)`. |
| `impl Debug for MitmState` | privé (trait impl) | Debug sans matériel CA. |
| `struct InspectStream<T>` | privé | Wrapper de stream comptant les octets de corps. |
| `impl Stream for InspectStream<T>` | privé (trait impl) | Comptage + log à la fin. |
| `struct RequestLogContext` / `ResponseLogContext` | privé | Contextes de log d'inspection. |
| `trait BodyLoggable` | privé | `log(len, truncated)` ; implémenté par les deux contextes ci-dessus. |

#### Module `mitm_hook`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct MitmHookConfig` | **pub** | Config d'un hook (host, match, actions). |
| `struct MitmHookMatchConfig` | **pub** | Critères de match (méthodes, prefixes, query, headers, body). |
| `struct MitmHookActionsConfig` | **pub** | Actions (strip/inject headers). |
| `struct InjectedHeaderConfig` | **pub** | Header injecté (nom, source de secret, préfixe). |
| `struct MitmHookBodyConfig` | **pub** (`transparent`) | Matcher de corps (réservé, non encore supporté). |
| `struct MitmHook` | **pub** | Hook compilé (host + matcher + actions). |
| `struct MitmHookMatcher` | **pub** | Matcher compilé. |
| `struct QueryConstraint` / `HeaderConstraint` | **pub** | Contraintes de query/header compilées. |
| `struct MitmHookActions` | **pub** | Actions compilées (`HeaderName`/`ResolvedInjectedHeader`). |
| `struct ResolvedInjectedHeader` | **pub** | Header injecté résolu (valeur + source). |
| `enum SecretSource` | **pub** | `EnvVar(String)` / `File(AbsolutePathBuf)`. |
| `struct MitmHookBodyMatcher` | **pub** | Matcher de corps (raw JSON). |
| `enum PathMatcher` | **pub** | `Prefix` / `Glob`. |
| `enum ValueMatcher` | **pub** | `Exact` / `Glob`. |
| `enum MatcherPattern<'a>` | privé | `Literal` / `Glob` (résultat de parsing de pattern). |
| `struct CompiledGlobMatcher` | **pub** | Glob compilé (`PartialEq` sur pattern). |
| `impl Debug/PartialEq/Eq for CompiledGlobMatcher` | privé (trait impl) | Debug pattern-only ; égalité sur pattern. |
| `type MitmHooksByHost` | **pub** | `BTreeMap<String, Vec<MitmHook>>`. |
| `enum HookEvaluation` | **pub** | `NoHooksForHost` / `Matched { actions }` / `HookedHostNoMatch`. |

#### Module `certs`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ManagedMitmCa` | `pub(super)` | CA MITM managée (issuer rcgen). |
| `struct ManagedMitmCaTrustBundle` | `pub(crate)` | Chemin du bundle + valeurs d'env CA au démarrage. |

#### Module `connect_policy`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct TargetCheckedTcpConnector` | `pub(crate)` | Connecteur TCP qui rejette les cibles non-publiques selon la politique. |
| `impl Service<Input> for TargetCheckedTcpConnector` | privé (trait impl) | Bypass si `ProxyAddress` présent, sinon connecteur vérifié. |
| `struct TargetCheckedStreamConnector` | privé | Connecteur de bas niveau appliquant la vérification d'IP. |
| `impl TcpStreamConnector for TargetCheckedStreamConnector` | privé (trait impl) | Rejette `is_non_public_ip` si local binding désactivé. |
| `enum TargetPolicy` | privé | `Config { allow_local_binding }` / `State(Arc<NetworkProxyState>)`. |

#### Module `upstream`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ProxyConfig` | privé | URLs de proxy amont (http/https/all) lues depuis l'env. |
| `struct UpstreamClient` | `pub(crate)` | Client HTTP amont (direct / via proxy / unix-socket). |
| `impl Service<Request<Body>> for UpstreamClient` | privé (trait impl) | Sélection de route + dial + requête amont. |

### 4.2 Fonctions et méthodes (sélection significative)

> Tableau regroupé : les méthodes triviales d'accès/builder de `NetworkProxy`,
> `NetworkProxyBuilder` et les getters de `NetworkProxySettings` (`allowed_domains`,
> `denied_domains`, `set_*`, `upsert_domain_permission`, etc.) sont présentes mais
> résumées. Les fonctions cœur sont listées ci-dessous.

#### `config`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `NetworkDomainPermissions::effective_entries(&self) -> Vec<…>` | privé | Dédoublonne les patterns, deny l'emporte (max de permission). |
| `NetworkProxySettings::allowed_domains/denied_domains(&self) -> Option<Vec<String>>` | **pub** | Domaines effectifs par permission. |
| `NetworkProxySettings::allow_unix_sockets(&self) -> Vec<String>` | **pub** | Chemins de sockets autorisés. |
| `NetworkProxySettings::set_allowed_domains/set_denied_domains/set_allow_unix_sockets` | **pub** | Remplace les entrées d'une permission. |
| `NetworkProxySettings::upsert_domain_permission(&mut self, host, permission, normalize)` | **pub** | Insère/remplace une entrée normalisée. |
| `NetworkMode::allows_method(self, &str) -> bool` | **pub** | `Full` → tout ; `Limited` → GET/HEAD/OPTIONS. |
| `clamp_non_loopback(addr, allow, name, override_name) -> SocketAddr` | privé | Clampe une adresse non-loopback. |
| `clamp_bind_addrs(http, socks, cfg) -> (SocketAddr, SocketAddr)` | `pub(crate)` | Clampe HTTP+SOCKS ; force loopback si unix-sockets activés. |
| `resolve_runtime(cfg) -> Result<RuntimeConfig>` | **pub** | Valide les sockets + résout/clampe les adresses. |
| `resolve_addr(url, default_port) -> Result<SocketAddr>` | privé | localhost→loopback, IP littérale, sinon loopback. |
| `host_and_port_from_network_addr(value, default_port) -> String` | **pub** | Formate `host:port` (IPv6 entre crochets). |
| `parse_host_port(url, default_port) -> Result<SocketAddressParts>` | privé | Parse adresse via `url` puis fallback manuel. |
| `parse_host_port_fallback(input, default_port) -> Result<…>` | privé | Parse manuel (userinfo, brackets, IPv6). |
| `ValidatedUnixSocketPath::parse(&str) -> Result<Self>` | `pub(crate)` | Native (absolu OS) ou unix-style (`/…`). |
| `validate_unix_socket_allowlist_paths(cfg) -> Result<()>` | `pub(crate)` | Valide chaque entrée d'allowlist socket. |

#### `policy`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `Host::parse(&str) -> Result<Self>` / `as_str(&self)` | **pub** | Normalise + non-vide. |
| `is_loopback_host(&Host) -> bool` | **pub** | localhost ou IP loopback. |
| `is_non_public_ip(IpAddr) -> bool` | **pub** | Classification SSRF (privé/loopback/link-local/CGNAT/TEST-NET…). |
| `is_non_public_ipv4 / is_non_public_ipv6 / ipv4_in_cidr` | privé | Détails de la classification. |
| `normalize_host(&str) -> String` | **pub** | Trim, strip port/brackets, lowercase, strip trailing dot. |
| `normalize_dns_host_or_ip_literal / normalize_ip_literal` | privé | Normalisation fine (IP, scope ID). |
| `unscoped_ip_literal(&str) -> Option<&str>` | `pub(crate)` | Retire le scope `%…` d'un littéral IP. |
| `normalize_pattern(&str) -> String` | privé | Normalise un pattern (préserve `*.`/`**.`/`*`). |
| `is_global_wildcard_domain_pattern(&str) -> bool` | `pub(crate)` | Détecte le joker global `*`. |
| `compile_allowlist_globset / compile_denylist_globset(&[String]) -> Result<GlobSet>` | `pub(crate)` | Compile la liste (deny rejette `*`). |
| `compile_globset_with_policy(...)` | privé | Compilation commune avec politique de joker. |
| `DomainPattern::parse / parse_for_constraints / allows(...)` | `pub(crate)` | Parsing + relation « managed allows candidate ». |
| `expand_domain_pattern(&str) -> Vec<String>` | privé | Étend `*.`/`**.` en globs. |
| `domain_eq / is_subdomain_or_equal / is_strict_subdomain` | privé | Comparaisons de domaines. |

#### `network_policy`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `NetworkProtocol::as_policy_protocol(self) -> &'static str` | **pub** `const` | Label de protocole pour l'audit. |
| `NetworkPolicyDecision::as_str / NetworkDecisionSource::as_str` | **pub** `const` | Labels d'audit. |
| `NetworkPolicyRequest::new(args) -> Self` | **pub** | Construit la requête. |
| `NetworkDecision::deny/ask/deny_with_source/ask_with_source(...)` | **pub** | Constructeurs de décision (raison vide → `policy_denied`). |
| `emit_block_decision_audit_event / emit_allow_decision_audit_event(...)` | `pub(crate)` | Émettent un événement non-domaine deny/allow. |
| `emit_non_domain_policy_decision_audit_event(...)` | privé | Backend des deux ci-dessus. |
| `emit_policy_audit_event(state, args)` | privé | Émet l'événement tracing complet. |
| `audit_timestamp() -> String` | privé | RFC3339 UTC millis. |
| `NetworkPolicyDecider::decide(&self, req) -> NetworkDecision` | **pub** `async` | Méthode du trait. |
| `evaluate_host_policy(state, decider, request) -> Result<NetworkDecision>` | `pub(crate)` | Cœur : host_blocked → decider (si `not_allowed`) → audit. |
| `map_decider_decision(decision) -> NetworkDecision` | privé | Force `source = Decider` sur un deny du decider. |

#### `runtime` (méthodes de `NetworkProxyState`)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `HostBlockReason::as_str(self) -> &'static str` | **pub** `const` | Raison sous forme de constante. |
| `BlockedRequest::new(args) -> Self` | **pub** | Construit l'entrée (timestamp inclus). |
| `blocked_request_violation_log_line(&BlockedRequest) -> String` | privé | Ligne `AILIANCE_CODER_NETWORK_POLICY_VIOLATION {json}`. |
| `ConfigReloader::{source_label, maybe_reload, reload_now}` | **pub** `async` | API de rechargement. |
| `BlockedRequestObserver::on_blocked_request(&self, req)` | **pub** `async` | Notification de blocage. |
| `NetworkProxyState::with_reloader[_*]` (4 variantes) | **pub** | Constructeurs (reloader, observer, métadonnées). |
| `NetworkProxyState::set_blocked_request_observer(...)` | **pub** `async` | Remplace l'observateur. |
| `NetworkProxyState::audit_metadata(&self) -> &…` | **pub** | Accès aux métadonnées. |
| `NetworkProxyState::current_cfg/current_patterns/enabled(...)` | **pub** `async` | Vues live (reload-on-demand). |
| `NetworkProxyState::force_reload/replace_config_state(...)` | **pub** `async` | Reload forcé / remplacement d'état. |
| `NetworkProxyState::host_blocked(&self, host, port) -> Result<HostBlockDecision>` | **pub** `async` | Décision deny>local>allowlist (best-effort DNS). |
| `NetworkProxyState::record_blocked/blocked_snapshot/drain_blocked(...)` | **pub** `async` | Télémétrie de blocages (buffer borné 200). |
| `NetworkProxyState::is_unix_socket_allowed(&self, path) -> Result<bool>` | **pub** `async` | Vérifie l'allowlist socket (macOS, canonicalisation). |
| `NetworkProxyState::method_allowed/allow_upstream_proxy/allow_local_binding/network_mode/set_network_mode(...)` | **pub** `async` | Accès/écriture de réglages (contraints). |
| `NetworkProxyState::mitm_state/evaluate_mitm_hook_request/host_has_mitm_hooks(...)` | **pub**/`pub(crate)` `async` | Accès MITM/hooks. |
| `NetworkProxyState::add_allowed_domain/add_denied_domain(...)` | **pub** `async` | Mutation de listes (CAS sur contraintes). |
| `NetworkProxyState::update_domain_list / reload_if_needed(...)` | privé `async` | Boucle CAS de mutation / reload conditionnel. |
| `unix_socket_permissions_supported() -> bool` | `pub(crate)` | `cfg!(macos)`. |
| `host_resolves_to_non_public_ip(...) -> bool` | privé `async` | Résout l'hôte et classe les IP (bloque si échec/timeout). |
| `log_policy_changes / log_domain_list_changes / globset_matches_host_or_unscoped / is_explicit_local_allowlisted / unix_timestamp` | privé | Helpers internes. |

#### `state`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `build_config_state(config, constraints) -> Result<ConfigState>` | **pub** | Compile globsets + hooks + état MITM. |
| `validate_policy_against_constraints(config, constraints) -> Result<(), …>` | **pub** | Vérifie config vs config managée (mode/domaines/sockets…). |
| `validate_non_global_wildcard_domain_patterns(...)` | privé | Rejette le joker global. |
| `invalid_mitm_hook_configuration(err) -> …Error` | privé | Mappe une erreur de hook. |
| `network_mode_rank(mode) -> u8` | privé | Rang pour comparer les modes (Limited<Full). |
| `NetworkProxyConstraintError::into_anyhow(self) -> anyhow::Error` | **pub** | Conversion vers anyhow. |

#### `proxy`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `NetworkProxy::builder() -> NetworkProxyBuilder` | **pub** | Point d'entrée. |
| `NetworkProxyBuilder::{state,http_addr,socks_addr,managed_by_coder,policy_decider[_arc],blocked_request_observer[_arc]}` | **pub** | Réglages du builder. |
| `NetworkProxyBuilder::build(self) -> Result<NetworkProxy>` | **pub** `async` | Réserve listeners + clamp + runtime settings. |
| `NetworkProxy::{http_addr,socks_addr,current_cfg,add_allowed_domain,add_denied_domain,allow_local_binding,allow_unix_sockets,dangerously_allow_all_unix_sockets,managed_mitm_ca_trust_bundle_path,apply_to_env,replace_config_state,run}` | **pub** | API du proxy. |
| `NetworkProxyHandle::{wait,shutdown}` | **pub** `async` | Attente / arrêt. |
| `reserve_loopback_ephemeral_listener[s] / reserve_windows_managed_listeners / windows_managed_loopback_addr` | privé | Réservation de ports loopback (Windows géré à part). |
| `proxy_url_env_value(env, key) -> Option<&str>` | **pub** | Valeur d'env (alias minuscule). |
| `has_proxy_url_env_vars(env) -> bool` | **pub** | Détecte une URL de proxy dans l'env. |
| `apply_proxy_env_overrides(...)` | privé | Réécrit toutes les vars d'env de proxy + bundle CA. |
| `coder_proxy_git_ssh_command / is_coder_proxy_git_ssh_command` | privé (macOS) | Wrapper SSH via SOCKS. |
| `set_env_keys / abort_task / abort_tasks` | privé | Helpers. |

#### `http_proxy`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `run_http_proxy(state, addr, decider) -> Result<()>` | **pub** `async` | Bind + serve. |
| `run_http_proxy_with_std_listener(...)` | **pub** `async` | Variante listener std réservé. |
| `run_http_proxy_with_listener(...)` | privé `async` | Montage du service Rama (CONNECT + plain). |
| `http_connect_accept(decider, req) -> Result<(Response, Request), Response>` | privé `async` | Évalue politique + garde MITM avant tunnel. |
| `http_connect_proxy(upgraded) -> Result<(), Infallible>` | privé `async` | Tunnel MITM ou forward direct. |
| `forward_connect_tunnel(...)` | privé `async` | Dial amont + `StreamForwardService`. |
| `http_plain_proxy(decider, req) -> Result<Response, Infallible>` | privé `async` | Requêtes en forme absolue + `x-unix-socket`. |
| `proxy_via_unix_socket(req, path) -> Result<Response>` | privé `async` | Proxy vers socket unix (macOS). |
| `validate_absolute_form_host_header / remove_hop_by_hop_request_headers / json_blocked / blocked_text_with_details / proxy_disabled_response / internal_error / text_response / emit_http_*_decision_audit_event / client_addr` | privé | Helpers de réponse/audit. |

#### `socks5`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `run_socks5 / run_socks5_with_std_listener` | **pub** `async` | Bind/serve SOCKS5 (TCP + UDP optionnel). |
| `run_socks5_with_listener(...)` | privé `async` | Montage acceptor + connecteur de politique. |
| `handle_socks5_tcp(req, connector, decider) -> Result<…, BoxError>` | privé `async` | Gardes enabled/mode/MITM + politique + dial. |
| `inspect_socks5_udp(request, state, decider) -> io::Result<RelayResponse>` | privé `async` | Inspecteur UDP (mêmes gardes). |
| `emit_socks_block_decision_audit_event / policy_denied_error` | privé | Audit + erreur de refus. |

#### `mitm`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `MitmState::new(config) -> Result<Self>` | `pub(crate)` | Charge/crée la CA + client amont. |
| `MitmState::{tls_acceptor_data_for_host,inspect_enabled,max_body_bytes}` | privé/`pub(crate)` | Données TLS par hôte + flags. |
| `mitm_tunnel(upgraded) -> Result<()>` | `pub(crate)` `async` | Termine le TLS + sert les requêtes internes. |
| `handle_mitm_request / forward_request / evaluate_mitm_policy / mitm_blocking_response` | privé `async` | Pipeline de politique/forward MITM. |
| `apply_mitm_hook_actions / respond_with_inspection / inspect_body / extract_request_host / authority_header_value / build_https_uri / path_and_query / path_for_log` | privé | Helpers. |

#### `mitm_hook`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `validate_mitm_hook_config(config) -> Result<()>` | `pub(crate)` | Valide la config (mitm requis, méthodes/prefixes non vides, body réservé…). |
| `compile_mitm_hooks(config) -> Result<MitmHooksByHost>` | `pub(crate)` | Compile via résolveurs env/fichier réels. |
| `compile_mitm_hooks_with_resolvers(...)` | privé | Compilation paramétrée (testable). |
| `evaluate_mitm_hooks(hooks, host, req) -> HookEvaluation` | `pub(crate)` | Évalue les hooks d'un hôte. |
| `compile_injected_header / hook_matches / query_matches / headers_match / path_matches / compile_path_matchers / compile_value_matchers / parse_matcher_pattern / compile_glob_matcher` | privé | Compilation/matching. |
| `normalize_hook_host / normalize_methods / normalize_query_name / parse_header_name / parse_secret_file` | privé | Normalisation/validation. |
| `validate_query_constraints / validate_header_constraints / validate_strip_request_headers / validate_injected_headers` | privé | Validations détaillées. |

#### `certs`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `ManagedMitmCa::load_or_create() -> Result<Self>` | `pub(super)` | Charge/crée la CA. |
| `ManagedMitmCa::tls_acceptor_data_for_host(&self, host) -> Result<TlsAcceptorData>` | `pub(super)` | Émet un cert feuille + config rustls (ALPN h2/h1). |
| `issue_host_certificate_pem / generate_ca` | privé | Génération de certs (ECDSA P-256). |
| `managed_ca_paths / managed_ca_trust_bundle / managed_ca_trust_bundle_for_cert_path` | privé/`pub(crate)` | Chemins + bundle CA. |
| `build_managed_ca_trust_bundle / is_current_generated_trust_bundle_path / persist_managed_ca_trust_bundle / append_pem_file / push_certificate_pem` | privé | Construction/persistance du bundle. |
| `is_managed_mitm_ca_trust_bundle_path(&str) -> bool` | **pub** | Vrai si le chemin est un bundle Coder courant. |
| `load_or_create_ca / write_atomic_create_new[_or_reuse] / sync_parent_dir / validate_existing_ca_key_file / open_create_new_with_mode` | privé | I/O atomique + validations FS (permissions, symlinks). |

#### `connect_policy` / `upstream` / `responses`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `TargetCheckedTcpConnector::new / from_allow_local_binding` | `pub(crate)` | Constructeurs (state ou flag). |
| `TargetPolicy::allow_local_binding(&self) -> Result<bool, BoxError>` | privé `async` | Lit le réglage. |
| `ProxyConfig::from_env / proxy_for_protocol / read_proxy_env / proxy_for_connect` | privé/`pub(crate)` | Découverte de proxy amont. |
| `UpstreamClient::{direct,from_env_proxy,direct_with_allow_local_binding,from_env_proxy_with_allow_local_binding,unix_socket,new}` | `pub(crate)` | Constructeurs de client amont. |
| `build_http_connector / build_unix_connector` | privé | Montage du connecteur (TLS auto). |
| `text_response / json_response / blocked_header_value / blocked_message[_with_policy] / blocked_text_response[_with_policy]` | **pub** (module privé) | Constructeurs de réponses + en-têtes `x-proxy-error`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `REASON_DENIED` …`REASON_UNIX_SOCKET_UNSUPPORTED` (9 const) | `pub(crate)` | `reasons` | Raisons de blocage (`"denied"`, `"not_allowed"`, `"method_not_allowed"`, `"mitm_required"`, `"mitm_hook_denied"`, `"not_allowed_local"`, `"policy_denied"`, `"proxy_disabled"`, `"unix_socket_unsupported"`). |
| `AUDIT_TARGET` | privé `&str` | `network_policy` | `"coder_otel.network_proxy"`. |
| `POLICY_DECISION_EVENT_NAME` | privé `&str` | `network_policy` | `"coder.network_proxy.policy_decision"`. |
| `POLICY_SCOPE_DOMAIN`/`_NON_DOMAIN`, `POLICY_DECISION_ALLOW`/`_DENY`, `POLICY_REASON_ALLOW`, `DEFAULT_METHOD`, `DEFAULT_CLIENT_ADDRESS` | privé `&str` | `network_policy` | Constantes d'audit (`"domain"`, `"none"`, `"unknown"`…). |
| `MAX_BLOCKED_EVENTS` | privé `usize` | `runtime` | `200` — taille max du buffer de blocages. |
| `DNS_LOOKUP_TIMEOUT` | privé `Duration` | `runtime` | `2 s` — timeout du check DNS anti-SSRF. |
| `NETWORK_POLICY_VIOLATION_PREFIX` | privé `&str` | `runtime` | `"AILIANCE_CODER_NETWORK_POLICY_VIOLATION"`. |
| `PROXY_URL_ENV_KEYS` | **pub** `&[&str]` | `proxy` | Clés d'env d'URL de proxy détectées (HTTP_PROXY, NPM_*, DOCKER_*…). |
| `ALL_PROXY_ENV_KEYS` | **pub** `&[&str]` | `proxy` | `["ALL_PROXY","all_proxy"]`. |
| `PROXY_ACTIVE_ENV_KEY` | **pub** `&str` | `proxy` | `"AILIANCE_CODER_NETWORK_PROXY_ACTIVE"`. |
| `ALLOW_LOCAL_BINDING_ENV_KEY` | **pub** `&str` | `proxy` | `"AILIANCE_CODER_NETWORK_ALLOW_LOCAL_BINDING"`. |
| `PROXY_ENV_KEYS` | **pub** `&[&str]` | `proxy` | Liste exhaustive des clés que le proxy écrit. |
| `NO_PROXY_ENV_KEYS` | **pub** `&[&str]` | `proxy` | Clés `NO_PROXY` (toutes variantes). |
| `DEFAULT_NO_PROXY_VALUE` | **pub** `&str` | `proxy` | `localhost,127.0.0.1,::1,10/8,172.16/12,192.168/16`. |
| `PROXY_GIT_SSH_COMMAND_ENV_KEY` | **pub** `&str` (macOS) | `proxy` | `"GIT_SSH_COMMAND"`. |
| `AILIANCE_CODER_PROXY_GIT_SSH_COMMAND_MARKER` | **pub** `&str` (macOS) | `proxy` | Marqueur du wrapper SSH géré. |
| `ELECTRON_GET_USE_PROXY_ENV_KEY`, `NODE_USE_ENV_PROXY_ENV_KEY`, `GIT_SSH_COMMAND_ENV_KEY`, `FTP_PROXY_ENV_KEYS`, `WEBSOCKET_PROXY_ENV_KEYS`, `AILIANCE_CODER_PROXY_GIT_SSH_COMMAND_PREFIX/SUFFIX` | privé | `proxy` | Détails de la réécriture d'env. |
| `MITM_INSPECT_BODIES` / `MITM_MAX_BODY_BYTES` | privé | `mitm` | `false` / `4096`. |
| `MANAGED_MITM_CA_DIR/CERT/KEY/TRUST_BUNDLE_PREFIX` | privé `&str` | `certs` | `"proxy"`, `"ca.pem"`, `"ca.key"`, `"ca-bundle"`. |
| `CUSTOM_CA_ENV_KEYS` | **pub** `[&str; 10]` | `certs` | Clés d'env CA pour les enfants (SSL_CERT_FILE, REQUESTS_CA_BUNDLE…). |
| `PATTERN_PREFIX` / `LITERAL_PREFIX` | privé `&str` | `mitm_hook` | `"pattern:"` / `"literal:"`. |

### 4.4 API publique exportée (`pub use` dans `lib.rs`)

| Réexport | Source |
|----------|--------|
| `CUSTOM_CA_ENV_KEYS`, `is_managed_mitm_ca_trust_bundle_path` | `certs` |
| `NetworkDomainPermission(Entry/s)`, `NetworkMode`, `NetworkProxyConfig`, `NetworkUnixSocketPermission(s)`, `host_and_port_from_network_addr` | `config` |
| `InjectedHeaderConfig`, `MitmHookActionsConfig`, `MitmHookBodyConfig`, `MitmHookConfig`, `MitmHookMatchConfig` | `mitm_hook` |
| `NetworkDecision`, `NetworkDecisionSource`, `NetworkPolicyDecider`, `NetworkPolicyDecision`, `NetworkPolicyRequest`, `NetworkPolicyRequestArgs`, `NetworkProtocol` | `network_policy` |
| `normalize_host` | `policy` |
| `ALL_PROXY_ENV_KEYS`, `ALLOW_LOCAL_BINDING_ENV_KEY`, `Args`, `DEFAULT_NO_PROXY_VALUE`, `NO_PROXY_ENV_KEYS`, `NetworkProxy`, `NetworkProxyBuilder`, `NetworkProxyHandle`, `PROXY_ACTIVE_ENV_KEY`, `PROXY_ENV_KEYS`, `PROXY_URL_ENV_KEYS`, `has_proxy_url_env_vars`, `proxy_url_env_value`, `AILIANCE_CODER_PROXY_GIT_SSH_COMMAND_MARKER` (macOS), `PROXY_GIT_SSH_COMMAND_ENV_KEY` (macOS) | `proxy` |
| `BlockedRequest`, `BlockedRequestArgs`, `BlockedRequestObserver`, `ConfigReloader`, `ConfigState`, `NetworkProxyState` | `runtime` |
| `NetworkProxyAuditMetadata`, `NetworkProxyConstraintError`, `NetworkProxyConstraints`, `PartialNetworkConfig`, `PartialNetworkProxyConfig`, `build_config_state`, `validate_policy_against_constraints` | `state` |

> Note : `NetworkProxySettings` (dans `config`) est **pub** dans son module mais
> n'est **pas** réexporté à la racine ; il est manipulé indirectement via
> `NetworkProxyConfig.network`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    LIB["lib.rs (façade pub use)"]

    subgraph entry["Points d'entrée"]
        PROXY["proxy (NetworkProxy / builder / env)"]
        HTTP["http_proxy (CONNECT + plain)"]
        SOCKS["socks5 (TCP + UDP)"]
    end

    subgraph core["Cœur de politique"]
        NETPOL["network_policy (evaluate_host_policy, decider, audit)"]
        RUNTIME["runtime (NetworkProxyState, host_blocked)"]
        STATE["state (build_config_state, constraints)"]
        POLICY["policy (normalize_host, globsets, SSRF)"]
        CONFIG["config (settings, modes, adresses)"]
    end

    subgraph mitmgrp["MITM"]
        MITM["mitm (tunnel, inspection)"]
        HOOK["mitm_hook (match / actions)"]
        CERTS["certs (CA managée, bundle)"]
    end

    subgraph io["I/O amont"]
        CONNP["connect_policy (TargetCheckedTcpConnector)"]
        UP["upstream (UpstreamClient)"]
        RESP["responses (réponses HTTP)"]
        REASONS["reasons (constantes)"]
    end

    LIB --> PROXY
    LIB --> HTTP
    LIB --> SOCKS
    LIB --> NETPOL
    LIB --> RUNTIME
    LIB --> STATE

    PROXY --> HTTP
    PROXY --> SOCKS
    PROXY --> CONFIG
    PROXY --> CERTS

    HTTP --> NETPOL
    HTTP --> MITM
    HTTP --> CONNP
    HTTP --> UP
    HTTP --> RESP
    SOCKS --> NETPOL
    SOCKS --> CONNP
    SOCKS --> RESP

    NETPOL --> RUNTIME
    NETPOL --> REASONS
    RUNTIME --> POLICY
    RUNTIME --> CONFIG
    RUNTIME --> HOOK
    RUNTIME --> MITM
    STATE --> RUNTIME
    STATE --> POLICY
    STATE --> HOOK

    MITM --> CERTS
    MITM --> HOOK
    MITM --> UP
    CONNP --> POLICY
    UP --> CONNP
```

## 6. Diagramme de flux (requête entrante → décision de politique → relais ou rejet)

```mermaid
flowchart TD
    A["Requête entrante (HTTP plain / CONNECT / SOCKS5)"] --> B{"network.enabled ?"}
    B -->|non| Z1["Rejet (proxy_disabled)<br/>503 / refus SOCKS"]
    B -->|oui| C["host_blocked(host, port)"]
    C --> D{"deny match ?"}
    D -->|oui| Z2["Rejet (denied)<br/>403 blocked-by-denylist"]
    D -->|non| E{"local/privé et<br/>allow_local_binding=false ?"}
    E -->|oui, non allowlisté| Z3["Rejet (not_allowed_local)<br/>403 blocked-by-allowlist"]
    E -->|non / allowlisté| F{"allowlist vide ou<br/>pas de match ?"}
    F -->|oui| G{"decider présent ?"}
    G -->|oui, Allow| H["Override (source=decider)"]
    G -->|non / Deny / Ask| Z4["Rejet (not_allowed)"]
    F -->|non, match| H
    H --> I{"mode = limited<br/>et méthode interdite ?"}
    I -->|oui (HTTP/SOCKS)| Z5["Rejet (method_not_allowed)"]
    I -->|non| J{"CONNECT/host avec hooks<br/>et MITM indisponible ?"}
    J -->|oui| Z6["Rejet (mitm_required)"]
    J -->|non| K{"MITM requis ?"}
    K -->|oui| L["mitm_tunnel : termine TLS,<br/>réapplique politique + hooks"]
    K -->|non| M["Relais direct / tunnel CONNECT"]
    L --> N["Relais amont (UpstreamClient)"]
    M --> N
    N --> O["Réponse au client"]
    Z2 --> P["record_blocked + audit OTEL"]
    Z3 --> P
    Z4 --> P
    Z5 --> P
    Z6 --> P
```

## 7. Diagramme de séquence (client → proxy HTTP CONNECT → upstream, avec décision)

```mermaid
sequenceDiagram
    participant C as Client (processus enfant)
    participant H as http_proxy (CONNECT)
    participant S as NetworkProxyState
    participant D as NetworkPolicyDecider (optionnel)
    participant M as mitm (si requis)
    participant U as UpstreamClient
    participant O as Audit OTEL

    C->>H: CONNECT host:443
    H->>S: enabled().await
    alt désactivé
        S-->>H: false
        H->>O: emit (proxy_disabled, deny)
        H-->>C: 403 / refus
    else activé
        H->>S: evaluate_host_policy(state, decider, req)
        S->>S: host_blocked(host, port)
        opt host not_allowed + decider présent
            S->>D: decide(req)
            D-->>S: Allow / Deny / Ask
        end
        S->>O: emit (scope=domain, décision, source)
        S-->>H: NetworkDecision
        alt Deny
            H->>S: record_blocked(...)
            H-->>C: 403 (x-proxy-error)
        else Allow
            H->>S: network_mode() + mitm_state() + host_has_mitm_hooks()
            alt mode=limited ou hooks, MITM dispo
                H->>M: mitm_tunnel(upgraded)
                M->>S: host_blocked + evaluate_mitm_hook_request
                M->>U: requête HTTPS interne
                U-->>M: réponse
                M-->>C: réponse (TLS terminé)
            else MITM requis mais indisponible
                H->>O: emit (mitm_required, deny)
                H-->>C: 403 blocked-by-mitm-required
            else tunnel direct
                H->>U: forward_connect_tunnel (dial + StreamForward)
                U-->>C: tunnel TCP bidirectionnel
            end
        end
    end
```

## 8. Points d'attention

- **Ordre de décision strict** dans `host_blocked` : (1) deny gagne toujours,
  (2) protection local/privé (opt-in via `allow_local_binding`), (3) allowlist.
  Un host qui **résout** vers une IP non-publique est bloqué même s'il est
  allowlisté. Si le DNS échoue/timeout (2 s), le host est **bloqué** par
  prudence (le check ici ne prouve pas que la cible est publique).
- **MITM et CONNECT** : en mode `limited`, ou si l'hôte a des hooks, un `CONNECT`
  HTTPS exige le MITM ; sans MITM disponible, il est rejeté (`mitm_required`).
  Le MITM **réapplique** la politique local/privé après CONNECT pour contrer le
  DNS rebinding entre CONNECT et la requête interne.
- **SOCKS5 en mode limited** : entièrement bloqué (TCP et UDP), car SOCKS5 ne
  permet pas de contraindre la méthode HTTP. SOCKS5 est également bloqué si
  l'hôte a des hooks (le MITM n'y est pas applicable).
- **Clamping loopback** : les binds non-loopback sont ramenés à `127.0.0.1` sauf
  `dangerously_allow_non_loopback_proxy`. Dès que des unix-sockets sont activés
  (`unix_sockets` ou `dangerously_allow_all_unix_sockets`), le clamping loopback
  est **forcé** même avec le flag dangereux, pour ne pas exposer un pont vers les
  daemons locaux (ex. `docker.sock`).
- **Unix sockets = macOS-only** : `x-unix-socket` n'est honoré que sur macOS et
  exige un chemin **absolu** ; ailleurs la requête est rejetée
  (`unix_socket_unsupported`). `dangerously_allow_all_unix_sockets` court-circuite
  l'allowlist (à réserver à des environnements contrôlés).
- **CA MITM managée** : générée/chargée sous `$AILIANCE_CODER_HOME/proxy/`
  (`ca.pem`/`ca.key`, clé en `0600`). Écriture **atomique create-new** (hard-link
  pour refuser l'écrasement). Le bundle CA (racines système + CA managée) est
  nommé par hash SHA-256 et exposé aux enfants via `CUSTOM_CA_ENV_KEYS`. Les
  overrides CA scoping-commande postérieurs au démarrage sont préservés (TODO
  `winston` : bundles per-child policy-checked non encore implémentés).
- **Réécriture d'environnement** (`apply_to_env`) : `HTTP_PROXY`/`HTTPS_PROXY`
  restent des URLs **HTTP** (beaucoup de clients cassent avec des URLs SOCKS) ;
  seul `ALL_PROXY`/`FTP_PROXY` bascule en `socks5h://` quand SOCKS est activé.
  `NO_PROXY` ne contient **que** des littéraux IP/loopback (pas de suffixes de
  noms, pour laisser le proxy résoudre les noms internes).
- **Décider et override** : le `NetworkPolicyDecider` n'est consulté **que** pour
  les blocages `not_allowed` (allowlist miss). Les `denied` et `not_allowed_local`
  ne sont **jamais** overridables. Un Allow du decider est marqué
  `source = decider` + `network.policy.override = true` dans l'audit.
- **Audit minimal** : les événements OTEL n'enregistrent **pas** l'URL/chemin/
  query complets. Les blocages unix-socket utilisent des sentinelles
  (`server.address = "unix-socket"`, `server.port = 0`).
- **Validation contre config managée** (`validate_policy_against_constraints`) :
  empêche d'élargir le mode (Full > Limited), l'allowlist (sous-ensemble ou
  expansion selon `*_expansion_enabled`), la denylist, et rejette le joker
  global `*` dans les listes managées (y compris formes `[*]`/`**.[*]`).
- **`mitm_hook` body matcher réservé** : `match.body` est validé comme
  **non encore supporté** et fait échouer la compilation s'il est présent.
- **Mutations de listes concurrentes** : `add_allowed_domain`/`add_denied_domain`
  utilisent une boucle compare-and-swap sur `(config, constraints)` pour rester
  cohérentes avec un reload concurrent.
- **Pas de doctests** (`doctest = false`) : les exemples de cette doc ne sont pas
  compilés. La couverture vient des nombreux `mod tests` (config, policy,
  network_policy, runtime, proxy, socks5, http_proxy, certs, connect_policy,
  mitm_hook) et de `src/mitm_tests.rs`.
