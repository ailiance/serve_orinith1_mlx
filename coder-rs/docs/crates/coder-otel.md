# coder-otel

> Couche d'observabilité OpenTelemetry du workspace : câblage des providers
> logs/traces/métriques, émission d'événements métier de session, et helpers
> de propagation du contexte de trace W3C.

| | |
|---|---|
| **Couche** | 6 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-otel` est le **point unique d'intégration OpenTelemetry** du workspace.
Elle remplit trois rôles distincts :

1. **Câblage des providers** (`OtelProvider`) : à partir d'un `OtelSettings`,
   construit et installe les providers SDK (`SdkLoggerProvider`,
   `SdkTracerProvider`, `SdkMeterProvider`) et expose les layers `tracing`
   compatibles `tracing_subscriber`. Supporte trois exporteurs (gRPC Tonic,
   HTTP binaire/JSON, Statsig) et la mTLS.

2. **Émission d'événements métier de session** (`SessionTelemetry`) : structure
   session-scoped qui enrichit automatiquement chaque événement tracing avec les
   métadonnées de la session (conversation, modèle, origine, auth…) et offre des
   méthodes typées pour chaque type d'événement business (requêtes API, outils,
   SSE, WebSocket, prompts, démarrage…).

3. **Client de métriques bas niveau** (`MetricsClient`) : compteurs, histogrammes
   et timers OTLP avec validation des noms/tags, exporteur in-memory pour les
   tests, snapshot de métriques runtime, et registre global de process.

**Ce que la crate ne fait PAS** :
- Elle n'implémente aucune logique métier de session ni d'outils.
- Elle ne gère pas la configuration applicative (parsing CLI, fichier de config) :
  c'est à l'appelant de construire `OtelSettings`.
- Elle n'expose pas de handlers HTTP.
- Elle ne réexporte pas l'API OpenTelemetry brute (utiliser `opentelemetry`
  directement pour les spans manuels).

---

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-api` — types `ResponseEvent`, `ResponseItem`, `ApiError` utilisés
    dans `SessionTelemetry::record_responses` et `record_websocket_event`.
  - `coder-app-server-protocol` — `AuthMode` converti en `TelemetryAuthMode`.
  - `coder-protocol` — `ThreadId`, `SessionSource`, `W3cTraceContext`,
    `SandboxPolicy`, `AskForApproval`, `ReasoningSummary`, `UserInput`, etc.
  - `coder-utils-absolute-path` — `AbsolutePathBuf` pour les chemins TLS.
  - `coder-utils-string` — `sanitize_metric_tag_value` (réexportée).

- **Dépendances externes notables** :
  - `opentelemetry` (features `logs`, `metrics`, `trace`) — API OTEL.
  - `opentelemetry_sdk` (features `rt-tokio`, `testing`, `experimental_*`) — SDK,
    `SdkTracerProvider`, `SdkMeterProvider`, `ManualReader`, `PeriodicReader`,
    `InMemoryMetricExporter`.
  - `opentelemetry-otlp` (features `grpc-tonic`, `http-proto`, `http-json`,
    `reqwest-blocking-client`, `reqwest-rustls`, `tls`, `tls-roots`) — exporteurs
    OTLP gRPC et HTTP.
  - `opentelemetry-appender-tracing` — bridge logs → `tracing`.
  - `opentelemetry-semantic-conventions` — attributs sémantiques (`service.version`).
  - `tracing` + `tracing-opentelemetry` + `tracing-subscriber` — intégration
    `tracing` / filtrage par cible.
  - `reqwest` (features `blocking`, `rustls-tls`) — client HTTP pour mTLS.
  - `tokio` + `tokio-tungstenite` — runtime async et messages WebSocket.
  - `eventsource-stream` — type `StreamEvent` pour les événements SSE.
  - `serde` + `serde_json` — sérialisation des payloads de timing WebSocket.
  - `gethostname` — détection du nom d'hôte pour l'attribut `host.name`.
  - `os_info` — attributs `os` / `os_version` dans les ressources métriques.
  - `chrono` — timestamp RFC-3339 dans les macros d'événements.
  - `thiserror` — dérivation de `MetricsError`.
  - `strum_macros` — `Display` sur `ToolDecisionSource`.
  - `http` — `Uri` pour la validation d'endpoint gRPC TLS.

- **Crates dépendantes** (qui utilisent `coder-otel`) :
  `coder-app-server`, `coder-app-server-test-client`, `coder-cloud-config`,
  `coder-core`, `coder-core-plugins`, `coder-core-skills`, `coder-exec`,
  `coder-features`, `coder-goal-extension`, `coder-login`, `coder-mcp`,
  `coder-memories-extension`, `coder-memories-write`, `coder-model-provider`,
  `coder-models-manager`, `coder-rollout`, `coder-tui`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade `pub use` ; définit `ToolDecisionSource`, `TelemetryAuthMode`, `start_global_timer`, `global_statsig_metrics_settings`. |
| `config` | `pub(crate)` | Types de configuration : `OtelSettings`, `OtelExporter`, `OtelHttpProtocol`, `OtelTlsConfig`, `StatsigMetricsSettings` ; constantes Statsig ; `resolve_exporter`, `validate_span_attributes`. |
| `provider` | `pub(crate)` | `OtelProvider` : construction des providers SDK, layers tracing, filtre par cible. Contient aussi `SpanAttributesProcessor` et les fonctions privées `build_logger`, `build_tracer_provider`, `make_resource`, `resource_attributes`. |
| `metrics` (module) | `pub(crate)` | Sous-modules métriques ; registre global (`GLOBAL_METRICS`, `GLOBAL_STATSIG_METRICS_SETTINGS`) ; réexporte toute l'API métriques. |
| `metrics::client` | privé | `MetricsClient` (Arc-clonable) ; `MetricsClientInner` (meter, caches de counters/histogrammes, reader runtime) ; construction du provider OTLP/in-memory. |
| `metrics::config` | privé | `MetricsConfig` (builder pattern) ; `MetricsExporter` (Otlp / InMemory). |
| `metrics::error` | privé | `MetricsError` (thiserror) ; `type Result<T>`. |
| `metrics::names` | `pub(crate)` | Catalogue de toutes les constantes de noms de métriques (`pub const`). |
| `metrics::tags` | `pub(crate)` | Constantes de clés de tags ; `SessionMetricTagValues` ; `bounded_originator_tag_value`. |
| `metrics::timer` | `pub(crate)` | `Timer` : enregistre la durée lors du `drop`. |
| `metrics::validation` | `pub(crate)` | `validate_metric_name`, `validate_tag_key`, `validate_tag_value`, `validate_tags` ; jeux de caractères autorisés. |
| `metrics::process` | privé | `record_process_start_once` : compteur start-of-process idempotent via `AtomicBool`. |
| `metrics::runtime_metrics` | `pub(crate)` | `RuntimeMetricTotals`, `RuntimeMetricsSummary` : agrégats extraits d'un `ResourceMetrics` snapshot (somme counters + histogrammes). |
| `events` | privé | Déclare les sous-modules `session_telemetry` et `shared`. |
| `events::session_telemetry` | `pub(crate)` | `SessionTelemetry`, `SessionTelemetryMetadata`, `AuthEnvTelemetryMetadata` : émetteur d'événements métier enrichis. |
| `events::shared` | `pub(crate)` | Macros `log_event!`, `trace_event!`, `log_and_trace_event!` ; fonction `timestamp()`. |
| `trace_context` | `pub(crate)` | Helpers W3C trace context : extraction, injection, propagation, validation tracestate ; état process-global `TRACESTATE_ENTRIES`. |
| `targets` | privé | Constantes de cibles tracing (`coder_otel.log_only`, `coder_otel.trace_safe`) ; fonctions `is_log_export_target`, `is_trace_safe_target`. |
| `otlp` | privé | Construction des clients HTTP/gRPC TLS ; `build_header_map`, `build_grpc_tls_config`, `build_http_client`, `build_async_http_client`, `resolve_otlp_timeout`. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

**Racine (`lib.rs`)**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum ToolDecisionSource` | **pub** | `AutomatedReviewer \| Config \| User` — source d'une décision d'outil. `Serialize`, `Display`. |
| `enum TelemetryAuthMode` | **pub** | `ApiKey \| Chatgpt` — mode d'auth pour la télémétrie. Évite une dépendance circulaire sur `coder-core`. `impl From<AuthMode>`. |

**`config`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct OtelSettings` | **pub** | Configuration globale : `environment`, `service_name`, `service_version`, `coder_home`, `exporter` (logs), `trace_exporter`, `metrics_exporter`, `runtime_metrics`, `span_attributes`, `tracestate`. |
| `struct StatsigMetricsSettings` | **pub** | `environment` — paramètres Statsig sérialisables pour transfert inter-processus. |
| `enum OtelHttpProtocol` | **pub** | `Binary` (protobuf) \| `Json`. |
| `struct OtelTlsConfig` | **pub** | Chemins PEM mTLS : `ca_certificate?`, `client_certificate?`, `client_private_key?`. |
| `enum OtelExporter` | **pub** | `None \| Statsig \| OtlpGrpc { endpoint, headers, tls? } \| OtlpHttp { endpoint, headers, protocol, tls? }`. |

**`provider`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct OtelProvider` | **pub** | Handles des providers actifs : `logger?`, `tracer_provider?`, `tracer?`, `metrics?`. Shutdown explicite + `impl Drop`. |
| `enum ResourceKind` | privé | `Logs \| Traces` — distingue les ressources pour l'attribut `host.name`. |
| `struct SpanAttributesProcessor` | privé | `impl SpanProcessor` : injecte les attributs configurés (`BTreeMap`) à chaque `on_start`. |

**`metrics::client`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct MetricsClient` | **pub** | Client OTLP Arc-clonable. Wraps `Arc<MetricsClientInner>`. |
| `struct MetricsClientInner` | privé | `meter_provider`, `meter`, `counters` (Mutex cache), `histograms`, `duration_histograms`, `runtime_reader?`, `default_tags`. |
| `struct SharedManualReader` | privé | `impl MetricReader` wrapper autour de `Arc<ManualReader>` pour partage entre provider et snapshot. |

**`metrics::config`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct MetricsConfig` | **pub** | Builder pour `MetricsClient` : `environment`, `service_name`, `service_version`, `exporter`, `export_interval?`, `runtime_reader`, `default_tags`. |
| `enum MetricsExporter` | **pub** | `Otlp(OtelExporter) \| InMemory(InMemoryMetricExporter)`. |

**`metrics::error`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum MetricsError` | **pub** | `EmptyMetricName \| InvalidMetricName \| EmptyTagComponent \| InvalidTagComponent \| ExporterDisabled \| NegativeCounterIncrement \| ExporterBuild \| InvalidConfig \| ProviderShutdown \| RuntimeSnapshotUnavailable \| RuntimeSnapshotCollect`. |
| `type Result<T>` | **pub** | `std::result::Result<T, MetricsError>`. |

**`metrics::tags`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SessionMetricTagValues<'a>` | **pub** | Agrège les tags de session : `auth_mode?`, `session_source`, `originator`, `service_name?`, `model`, `app_version`. Méthode `into_tags() -> Result<Vec<(&'static str, &'a str)>>`. |

**`metrics::timer`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Timer` | **pub** | Mesure de durée RAII : `name`, `tags`, `client`, `start_time`. `impl Drop` appelle `record(&[])`. |

**`metrics::runtime_metrics`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RuntimeMetricTotals` | **pub** | `count: u64`, `duration_ms: u64`. Méthodes : `is_empty`, `merge`. |
| `struct RuntimeMetricsSummary` | **pub** | Résumé complet d'un snapshot runtime : `tool_calls`, `api_calls`, `streaming_events`, `websocket_calls`, `websocket_events`, champs `responses_api_*_ms`, `turn_ttft_ms`, `turn_ttfm_ms`. Méthodes : `is_empty`, `merge`, `responses_api_summary`, `from_snapshot`. |

**`events::session_telemetry`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct AuthEnvTelemetryMetadata` | **pub** | Présence des variables d'environnement d'auth : `openai_api_key_env_present`, `coder_api_key_env_present/enabled`, `provider_env_key_name?`, `provider_env_key_present?`, `refresh_token_url_override_present`. |
| `struct SessionTelemetryMetadata` | **pub** (champs `pub(crate)`) | Métadonnées de session immuables attachées à chaque événement : `conversation_id`, `auth_mode?`, `auth_env`, `account_id?`, `account_email?`, `originator`, `service_name?`, `session_source`, `model`, `slug`, `log_user_prompts`, `app_version`, `terminal_type`. |
| `struct SessionTelemetry` | **pub** | Émetteur d'événements : `metadata`, `metrics?`, `metrics_use_metadata_tags`. |

---

### 4.2 Fonctions et méthodes

**Racine**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `start_global_timer(name: &str, tags: &[(&str, &str)]) -> MetricsResult<Timer>` | **pub** | Démarre un `Timer` sur le client global installé. |
| `global_statsig_metrics_settings() -> Option<StatsigMetricsSettings>` | **pub** | Paramètres Statsig du provider global (si Statsig actif). |

**`config`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `validate_span_attributes(attributes: &BTreeMap<String, String>) -> io::Result<()>` | **pub** | Rejette toute clé vide dans les attributs de span. |
| `resolve_exporter(exporter: &OtelExporter) -> OtelExporter` | `pub(crate)` | Résout `Statsig` → `OtlpHttp` (endpoint + clé interne) ; `None` en debug. |

**`OtelProvider`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `OtelProvider::from(settings: &OtelSettings) -> Result<Option<Self>, Box<dyn Error>>` | **pub** | Construit et installe les providers (logs, traces, métriques). Retourne `None` si tout est désactivé. |
| `OtelProvider::shutdown(&self)` | **pub** | Flush + shutdown des providers (force_flush avant shutdown). |
| `OtelProvider::logger_layer<S>(&self) -> Option<impl Layer<S>>` | **pub** | Layer tracing pour l'export de logs (filtre `log_export_filter`). |
| `OtelProvider::tracing_layer<S>(&self) -> Option<impl Layer<S>>` | **pub** | Layer tracing pour l'export de spans (filtre `trace_export_filter`). |
| `OtelProvider::log_export_filter(meta: &Metadata) -> bool` | **pub** | Vrai si la cible commence par `coder_otel` et n'est pas `trace_safe`. |
| `OtelProvider::trace_export_filter(meta: &Metadata) -> bool` | **pub** | Vrai si l'événement est un span ou si la cible est `coder_otel.trace_safe.*`. |
| `OtelProvider::coder_export_filter(meta: &Metadata) -> bool` | **pub** | Alias de `log_export_filter`. |
| `OtelProvider::metrics(&self) -> Option<&MetricsClient>` | **pub** | Référence au `MetricsClient` interne. |

**`MetricsClient`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `MetricsClient::new(config: MetricsConfig) -> Result<Self>` | **pub** | Construit le provider OTLP ou in-memory, valide les tags par défaut. |
| `MetricsClient::counter(name, inc: i64, tags) -> Result<()>` | **pub** | Incrémente un compteur `u64` (inc ≥ 0 imposé). |
| `MetricsClient::histogram(name, value: i64, tags) -> Result<()>` | **pub** | Enregistre un échantillon `f64` dans un histogramme. |
| `MetricsClient::record_duration(name, duration: Duration, tags) -> Result<()>` | **pub** | Histogramme de durée en millisecondes (unité `ms`). |
| `MetricsClient::start_timer(name, tags) -> Result<Timer, MetricsError>` | **pub** | Démarre un `Timer` RAII lié à ce client. |
| `MetricsClient::snapshot() -> Result<ResourceMetrics>` | **pub** | Snapshot instantané via le `ManualReader` runtime (requiert `with_runtime_reader`). |
| `MetricsClient::shutdown() -> Result<()>` | **pub** | Flush + shutdown du `SdkMeterProvider`. |

**`MetricsConfig`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `MetricsConfig::otlp(environment, service_name, service_version, exporter) -> Self` | **pub** | Config OTLP. |
| `MetricsConfig::in_memory(environment, service_name, service_version, exporter) -> Self` | **pub** | Config in-memory (tests). |
| `MetricsConfig::with_export_interval(interval: Duration) -> Self` | **pub** | Override de l'intervalle d'export périodique. |
| `MetricsConfig::with_runtime_reader() -> Self` | **pub** | Active le `ManualReader` pour les snapshots runtime. |
| `MetricsConfig::with_tag(key, value) -> Result<Self>` | **pub** | Ajoute un tag par défaut (validé). |

**`metrics::process`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `record_process_start_once(metrics: &MetricsClient, originator: &str) -> Result<bool>` | **pub** | Émet `coder.process.start` au plus une fois par processus via `AtomicBool`. |

**`metrics::tags`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `bounded_originator_tag_value(originator: &str) -> &'static str` | **pub** | Sanitize + canonicalise vers l'une des 11 valeurs connues ou `"other"`. |
| `SessionMetricTagValues::into_tags(self) -> Result<Vec<(&'static str, &'a str)>>` | **pub** | Construit le vecteur de tags de session (saute les optionnels `None`). |

**`metrics::validation`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `validate_metric_name(name: &str) -> Result<()>` | `pub(crate)` | `[A-Za-z0-9._-]` obligatoires, non vide. |
| `validate_tag_key(key: &str) -> Result<()>` | `pub(crate)` | Même contrainte + `'/'` autorisé. |
| `validate_tag_value(value: &str) -> Result<()>` | `pub(crate)` | Même contrainte que les clés. |
| `validate_tags(tags: &BTreeMap<String, String>) -> Result<()>` | `pub(crate)` | Valide toutes les paires. |

**`metrics::runtime_metrics` (privées)**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `RuntimeMetricsSummary::from_snapshot(snapshot: &ResourceMetrics) -> Self` | `pub(crate)` | Agrège counters et histogrammes du snapshot en `RuntimeMetricsSummary`. |
| `sum_counter(snapshot, name) -> u64` | privé | Somme les points `SumDataPoint<u64>` du metric nommé. |
| `sum_histogram_ms(snapshot, name) -> u64` | privé | Somme les `sum()` des `HistogramDataPoint<f64>` (clampé u64). |

**`Timer`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `Timer::record(&self, additional_tags: &[(&str, &str)]) -> Result<()>` | **pub** | Enregistre manuellement la durée (fusionne tags supplémentaires). Appelé aussi dans `drop`. |

**`SessionTelemetry`** (sélection par groupe)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `SessionTelemetry::new(conversation_id, model, slug, account_id?, account_email?, auth_mode?, originator, log_user_prompts, terminal_type, session_source) -> Self` | **pub** | Constructeur principal. Utilise le client global via `metrics::global()`. |
| `with_auth_env`, `with_model`, `with_metrics_service_name`, `with_metrics`, `with_metrics_without_metadata_tags`, `with_metrics_config`, `with_provider_metrics` | **pub** | Builders pour enrichir la session après création. |
| `counter(name, inc, tags)` / `histogram(name, value, tags)` / `record_duration(name, duration, tags)` | **pub** | Délèguent au `MetricsClient` en injectant les tags de métadonnées. Loggent en `warn` si erreur (ne panique pas). |
| `start_timer(name, tags) -> Result<Timer, MetricsError>` | **pub** | Timer enrichi avec les tags de session. |
| `record_startup_phase(phase, duration, status?)` | **pub** | Métrique + événement log/trace de phase de démarrage. |
| `record_turn_ttft(duration)` | **pub** | Métrique TTFT + événement. |
| `record_plugin_install_elicitation_sent(tool_type, tool_id, tool_name)` | **pub** | Compteur + événement d'envoi d'élicitation d'installation de plugin. |
| `record_plugin_install_suggestion(tool_type, tool_id, tool_name, response_action, user_confirmed, completed)` | **pub** | Compteur + événement de suggestion d'installation de plugin. |
| `record_api_request(attempt, status?, error?, duration, …)` | **pub** | Compteur + durée API + événement log/trace. |
| `log_request<F,Fut>(&self, attempt, f) -> Result<Response, Error>` | **pub** (async) | Wraps une future HTTP, mesure la durée et appelle `record_api_request`. |
| `record_websocket_connect(duration, status?, error?, …)` | **pub** | Événement log/trace de connexion WebSocket. |
| `record_websocket_request(duration, error?, connection_reused)` | **pub** | Compteur + durée + événement de requête WebSocket. |
| `record_websocket_event(result, duration)` | **pub** | Parse le message WebSocket, extrait le `kind`, détecte les métriques de timing Responses API, émet compteur + événement. |
| `log_sse_event<E>(response, duration)` | **pub** | Compteur + durée + événement log/trace SSE. |
| `sse_event_failed<T>(kind?, duration, error)` | **pub** | Compteur + log + trace d'événement SSE en échec. |
| `sse_event_completed(…)` / `see_event_completed_failed<T>(error)` | **pub** | Événements log/trace pour la fin d'un flux SSE. |
| `user_prompt(items: &[UserInput])` | **pub** | Événements log (avec prompt si `log_user_prompts`) et trace (avec comptages d'entrées). |
| `tool_decision(tool_name, call_id, decision, source)` | **pub** | Événement log de décision d'outil. |
| `log_tool_result_with_tags<F,Fut,E>(…) -> Result<(String, bool), E>` | **pub** (async) | Wraps une future d'outil, mesure durée, appelle `tool_result_with_tags`. |
| `log_tool_failed(tool_name, error)` | **pub** | Événements log + trace d'outil en échec immédiat. |
| `tool_result_with_tags(tool_name, call_id, arguments, duration, success, output, extra_tags, extra_trace_fields)` | **pub** | Compteur + durée + événement log/trace de résultat d'outil. |
| `shutdown_metrics() -> MetricsResult<()>` | **pub** | Flush + shutdown du `MetricsClient` interne. |
| `snapshot_metrics() -> MetricsResult<ResourceMetrics>` | **pub** | Snapshot du `ManualReader` runtime. |
| `reset_runtime_metrics()` | **pub** | Discard le snapshot pour réinitialiser les accumulateurs delta. |
| `runtime_metrics_summary() -> Option<RuntimeMetricsSummary>` | **pub** | Snapshot + agrégation ; `None` si vide ou non disponible. |
| `record_responses(handle_responses_span, event)` | **pub** | Enrichit un span tracing avec les tokens et le type d'événement Responses API. |
| `conversation_starts(provider_name, reasoning_effort?, reasoning_summary, context_window?, …)` | **pub** | Événement log/trace de démarrage de conversation. |

**`trace_context`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `current_span_w3c_trace_context() -> Option<W3cTraceContext>` | **pub** | `traceparent` + `tracestate` du span courant (merge avec la config). |
| `span_w3c_trace_context(span: &Span) -> Option<W3cTraceContext>` | **pub** | Idem pour un span donné. |
| `current_span_trace_id() -> Option<String>` | **pub** | Trace ID hex (32 chars) du span courant. |
| `context_from_w3c_trace_context(trace: &W3cTraceContext) -> Option<Context>` | **pub** | Parse `traceparent` + `tracestate` en `Context`. |
| `set_parent_from_w3c_trace_context(span, trace) -> bool` | **pub** | Injecte le contexte parent dans le span ; retourne `false` si invalide. |
| `set_parent_from_context(span, context)` | **pub** | `span.set_parent(context)`. |
| `traceparent_context_from_env() -> Option<Context>` | **pub** | Lit `TRACEPARENT` / `TRACESTATE` une seule fois (cache `OnceLock`). |
| `validate_tracestate_entries(entries: &BTreeMap<…>) -> Result<()>` | **pub** | Valide toutes les entrées de tracestate configurées (grammaire W3C). |
| `validate_tracestate_member(member_key, fields) -> Result<()>` | **pub** | Valide un membre de tracestate isolé. |
| `set_tracestate_entries(entries) -> Result<()>` | `pub(crate)` | Met à jour le `RwLock<BTreeMap>` global après validation. |
| `context_from_trace_headers(traceparent?, tracestate?) -> Option<Context>` | `pub(crate)` | Extrait un `Context` depuis des headers bruts. |

**`otlp` (privé, sélection)**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `build_header_map(headers) -> HeaderMap` | `pub(crate)` | Convertit un `HashMap<String,String>` en `reqwest::HeaderMap`. |
| `build_grpc_tls_config(endpoint, base_tls, tls) -> Result<ClientTlsConfig>` | `pub(crate)` | Configure mTLS Tonic (CA + identité client). |
| `build_http_client(tls, timeout_var) -> Result<reqwest::blocking::Client>` | `pub(crate)` | Client HTTP bloquant avec mTLS et timeout OTLP. Gère les cas `multi_thread` (block_in_place) et `current_thread` (thread spawn). |
| `build_async_http_client(tls?, timeout_var) -> Result<reqwest::Client>` | `pub(crate)` | Client HTTP async pour le `TokioBatchSpanProcessor` multi-thread. |
| `current_tokio_runtime_is_multi_thread() -> bool` | `pub(crate)` | Détecte `RuntimeFlavor::MultiThread` pour choisir entre batch async et bloquant. |
| `resolve_otlp_timeout(signal_var) -> Duration` | `pub(crate)` | Priorité : variable signal > `OTEL_EXPORTER_OTLP_TIMEOUT` > valeur par défaut SDK. |

---

### 4.3 Constantes / statiques

**`config`**

| Symbole | Visibilité | Valeur / Rôle |
|---------|-----------|---------------|
| `STATSIG_OTLP_HTTP_ENDPOINT` | `pub(crate) const &str` | `"https://ab.chatgpt.com/otlp/v1/metrics"` |
| `STATSIG_API_KEY_HEADER` | `pub(crate) const &str` | `"statsig-api-key"` |
| `STATSIG_API_KEY` | `pub(crate) const &str` | Clé publique Statsig Coder-interne (`client-MkRule…`). |

**`metrics::client`**

| Symbole | Visibilité | Valeur / Rôle |
|---------|-----------|---------------|
| `ENV_ATTRIBUTE` | privé `const &str` | `"env"` — clé d'attribut de ressource d'environnement. |
| `METER_NAME` | privé `const &str` | `"coder"` — scope du meter. |
| `DURATION_UNIT` | privé `const &str` | `"ms"` — unité des histogrammes de durée. |
| `DURATION_DESCRIPTION` | privé `const &str` | `"Duration in milliseconds."` |

**`metrics::mod`**

| Symbole | Visibilité | Valeur / Rôle |
|---------|-----------|---------------|
| `GLOBAL_METRICS` | privé `static OnceLock<MetricsClient>` | Client global installé par `OtelProvider::from`. |
| `GLOBAL_STATSIG_METRICS_SETTINGS` | privé `static OnceLock<StatsigMetricsSettings>` | Paramètres Statsig globaux (inter-processus). |

**`metrics::names`** (catalogue complet, toutes `pub const &str`)

| Constante | Valeur |
|-----------|--------|
| `TOOL_CALL_COUNT_METRIC` | `"coder.tool.call"` |
| `TOOL_CALL_DURATION_METRIC` | `"coder.tool.call.duration_ms"` |
| `TOOL_CALL_UNIFIED_EXEC_METRIC` | `"coder.tool.unified_exec"` |
| `PROCESS_START_METRIC` | `"coder.process.start"` |
| `API_CALL_COUNT_METRIC` | `"coder.api_request"` |
| `API_CALL_DURATION_METRIC` | `"coder.api_request.duration_ms"` |
| `SSE_EVENT_COUNT_METRIC` | `"coder.sse_event"` |
| `SSE_EVENT_DURATION_METRIC` | `"coder.sse_event.duration_ms"` |
| `WEBSOCKET_REQUEST_COUNT_METRIC` | `"coder.websocket.request"` |
| `WEBSOCKET_REQUEST_DURATION_METRIC` | `"coder.websocket.request.duration_ms"` |
| `WEBSOCKET_EVENT_COUNT_METRIC` | `"coder.websocket.event"` |
| `WEBSOCKET_EVENT_DURATION_METRIC` | `"coder.websocket.event.duration_ms"` |
| `RESPONSES_API_OVERHEAD_DURATION_METRIC` | `"coder.responses_api_overhead.duration_ms"` |
| `RESPONSES_API_INFERENCE_TIME_DURATION_METRIC` | `"coder.responses_api_inference_time.duration_ms"` |
| `RESPONSES_API_ENGINE_IAPI_TTFT_DURATION_METRIC` | `"coder.responses_api_engine_iapi_ttft.duration_ms"` |
| `RESPONSES_API_ENGINE_SERVICE_TTFT_DURATION_METRIC` | `"coder.responses_api_engine_service_ttft.duration_ms"` |
| `RESPONSES_API_ENGINE_IAPI_TBT_DURATION_METRIC` | `"coder.responses_api_engine_iapi_tbt.duration_ms"` |
| `RESPONSES_API_ENGINE_SERVICE_TBT_DURATION_METRIC` | `"coder.responses_api_engine_service_tbt.duration_ms"` |
| `TURN_E2E_DURATION_METRIC` | `"coder.turn.e2e_duration_ms"` |
| `TURN_TTFT_DURATION_METRIC` | `"coder.turn.ttft.duration_ms"` |
| `TURN_TTFM_DURATION_METRIC` | `"coder.turn.ttfm.duration_ms"` |
| `TURN_NETWORK_PROXY_METRIC` | `"coder.turn.network_proxy"` |
| `TURN_MEMORY_METRIC` | `"coder.turn.memory"` |
| `TURN_TOOL_CALL_METRIC` | `"coder.turn.tool.call"` |
| `TURN_TOKEN_USAGE_METRIC` | `"coder.turn.token_usage"` |
| `GUARDIAN_REVIEW_COUNT_METRIC` | `"coder.guardian.review"` |
| `GUARDIAN_REVIEW_DURATION_METRIC` | `"coder.guardian.review.duration_ms"` |
| `GUARDIAN_REVIEW_TTFT_DURATION_METRIC` | `"coder.guardian.review.ttft.duration_ms"` |
| `GUARDIAN_REVIEW_TOKEN_USAGE_METRIC` | `"coder.guardian.review.token_usage"` |
| `GOAL_CREATED_METRIC` | `"coder.goal.created"` |
| `GOAL_RESUMED_METRIC` | `"coder.goal.resumed"` |
| `GOAL_COMPLETED_METRIC` | `"coder.goal.completed"` |
| `GOAL_BUDGET_LIMITED_METRIC` | `"coder.goal.budget_limited"` |
| `GOAL_USAGE_LIMITED_METRIC` | `"coder.goal.usage_limited"` |
| `GOAL_BLOCKED_METRIC` | `"coder.goal.blocked"` |
| `GOAL_TOKEN_COUNT_METRIC` | `"coder.goal.token_count"` |
| `GOAL_DURATION_SECONDS_METRIC` | `"coder.goal.duration_s"` |
| `PLUGIN_INSTALL_ELICITATION_SENT_METRIC` | `"coder.plugins.install_elicitation.sent"` |
| `PLUGIN_INSTALL_SUGGESTION_METRIC` | `"coder.plugins.install_suggestion"` |
| `CURATED_PLUGINS_STARTUP_SYNC_METRIC` | `"coder.plugins.startup_sync"` |
| `CURATED_PLUGINS_STARTUP_SYNC_FINAL_METRIC` | `"coder.plugins.startup_sync.final"` |
| `HOOK_RUN_METRIC` | `"coder.hooks.run"` |
| `HOOK_RUN_DURATION_METRIC` | `"coder.hooks.run.duration_ms"` |
| `STARTUP_PHASE_DURATION_METRIC` | `"coder.startup.phase.duration_ms"` |
| `STARTUP_PREWARM_DURATION_METRIC` | `"coder.startup_prewarm.duration_ms"` |
| `STARTUP_PREWARM_AGE_AT_FIRST_TURN_METRIC` | `"coder.startup_prewarm.age_at_first_turn_ms"` |
| `THREAD_STARTED_METRIC` | `"coder.thread.started"` |
| `THREAD_SKILLS_ENABLED_TOTAL_METRIC` | `"coder.thread.skills.enabled_total"` |
| `THREAD_SKILLS_KEPT_TOTAL_METRIC` | `"coder.thread.skills.kept_total"` |
| `THREAD_SKILLS_DESCRIPTION_TRUNCATED_CHARS_METRIC` | `"coder.thread.skills.description_truncated_chars"` |
| `THREAD_SKILLS_TRUNCATED_METRIC` | `"coder.thread.skills.truncated"` |

**`metrics::tags`** (toutes `pub const &str`)

| Constante | Valeur |
|-----------|--------|
| `APP_VERSION_TAG` | `"app.version"` |
| `AUTH_MODE_TAG` | `"auth_mode"` |
| `MODEL_TAG` | `"model"` |
| `ORIGINATOR_TAG` | `"originator"` |
| `SERVICE_NAME_TAG` | `"service_name"` |
| `SESSION_SOURCE_TAG` | `"session_source"` |

**`targets`**

| Symbole | Visibilité | Valeur |
|---------|-----------|--------|
| `OTEL_TARGET_PREFIX` | `pub(crate) const &str` | `"coder_otel"` |
| `OTEL_LOG_ONLY_TARGET` | `pub(crate) const &str` | `"coder_otel.log_only"` |
| `OTEL_TRACE_SAFE_TARGET` | `pub(crate) const &str` | `"coder_otel.trace_safe"` |

**`trace_context`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `TRACEPARENT_ENV_VAR` | privé `const &str` | `"TRACEPARENT"` |
| `TRACESTATE_ENV_VAR` | privé `const &str` | `"TRACESTATE"` |
| `TRACEPARENT_CONTEXT` | privé `static OnceLock<Option<Context>>` | Cache process-global du contexte lu depuis les variables d'environnement. |
| `TRACESTATE_ENTRIES` | privé `static OnceLock<RwLock<BTreeMap<…>>>` | Entrées de tracestate configurées, modifiables via `set_tracestate_entries`. |

**`provider`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `ENV_ATTRIBUTE` | privé `const &str` | `"env"` |
| `HOST_NAME_ATTRIBUTE` | privé `const &str` | `"host.name"` |

**`metrics::process`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `PROCESS_START_RECORDED` | privé `static AtomicBool` | Garantit l'émission unique de `coder.process.start`. |

---

### 4.4 API publique exportée (`pub use`)

Depuis `lib.rs` :

| Réexport | Source |
|----------|--------|
| `OtelExporter` | `config::OtelExporter` |
| `OtelHttpProtocol` | `config::OtelHttpProtocol` |
| `OtelSettings` | `config::OtelSettings` |
| `OtelTlsConfig` | `config::OtelTlsConfig` |
| `StatsigMetricsSettings` | `config::StatsigMetricsSettings` |
| `validate_span_attributes` | `config::validate_span_attributes` |
| `AuthEnvTelemetryMetadata` | `events::session_telemetry::AuthEnvTelemetryMetadata` |
| `SessionTelemetry` | `events::session_telemetry::SessionTelemetry` |
| `SessionTelemetryMetadata` | `events::session_telemetry::SessionTelemetryMetadata` |
| `RuntimeMetricTotals` | `metrics::runtime_metrics::RuntimeMetricTotals` |
| `RuntimeMetricsSummary` | `metrics::runtime_metrics::RuntimeMetricsSummary` |
| `Timer` | `metrics::timer::Timer` |
| `OtelProvider` | `provider::OtelProvider` |
| `context_from_w3c_trace_context` | `trace_context::context_from_w3c_trace_context` |
| `current_span_trace_id` | `trace_context::current_span_trace_id` |
| `current_span_w3c_trace_context` | `trace_context::current_span_w3c_trace_context` |
| `set_parent_from_context` | `trace_context::set_parent_from_context` |
| `set_parent_from_w3c_trace_context` | `trace_context::set_parent_from_w3c_trace_context` |
| `span_w3c_trace_context` | `trace_context::span_w3c_trace_context` |
| `traceparent_context_from_env` | `trace_context::traceparent_context_from_env` |
| `validate_tracestate_entries` | `trace_context::validate_tracestate_entries` |
| `validate_tracestate_member` | `trace_context::validate_tracestate_member` |
| `sanitize_metric_tag_value` | `coder_utils_string::sanitize_metric_tag_value` |
| `MetricsClient` | `metrics::client::MetricsClient` (via `metrics::*`) |
| `MetricsConfig` | `metrics::config::MetricsConfig` (via `metrics::*`) |
| `MetricsExporter` | `metrics::config::MetricsExporter` (via `metrics::*`) |
| `MetricsError` | `metrics::error::MetricsError` (via `metrics::*`) |
| `Result` | `metrics::error::Result` (via `metrics::*`) |
| `record_process_start_once` | `metrics::process::record_process_start_once` (via `metrics::*`) |
| `global` | `metrics::global` (via `metrics::*`) |
| `ORIGINATOR_TAG` | `metrics::tags::ORIGINATOR_TAG` (via `metrics::*`) |
| `SessionMetricTagValues` | `metrics::tags::SessionMetricTagValues` (via `metrics::*`) |
| `bounded_originator_tag_value` | `metrics::tags::bounded_originator_tag_value` (via `metrics::*`) |
| Toutes les constantes de `metrics::names` | via `pub use names::*` |

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph root["crate coder_otel (lib.rs)"]
        REEXPORT["pub use (façade plate)\nToolDecisionSource · TelemetryAuthMode\nstart_global_timer · global_statsig_metrics_settings"]
    end

    subgraph cfg["mod config"]
        OSET["OtelSettings"]
        OEXP["OtelExporter\nNone | Statsig | OtlpGrpc | OtlpHttp"]
        OTLS["OtelTlsConfig"]
        STATSIG_CFG["StatsigMetricsSettings\nresolve_exporter · validate_span_attributes"]
    end

    subgraph prov["mod provider"]
        OPROV["OtelProvider\nlogger · tracer_provider · tracer · metrics"]
        SAPPROC["SpanAttributesProcessor\nimpl SpanProcessor"]
        BLDLOG["build_logger()"]
        BLDTRACE["build_tracer_provider()"]
    end

    subgraph met["mod metrics"]
        MC["MetricsClient\n(Arc-clonable)"]
        MCFG["MetricsConfig\n(builder)"]
        MERR["MetricsError / Result"]
        MNAMES["names\n(45+ constantes pub)"]
        MTAGS["tags\nSessionMetricTagValues\nbounded_originator_tag_value"]
        MTIMER["Timer\n(RAII drop)"]
        MVAL["validation\nvalidate_metric_name/tag_key/tag_value"]
        MPROC["process\nrecord_process_start_once"]
        MRT["runtime_metrics\nRuntimeMetricsSummary\nRuntimeMetricTotals"]
        MGLOBAL["GLOBAL_METRICS (OnceLock)\nGLOBAL_STATSIG_METRICS_SETTINGS"]
    end

    subgraph ev["mod events"]
        ST["SessionTelemetry\nSessionTelemetryMetadata\nAuthEnvTelemetryMetadata"]
        SHARED["shared\nlog_event! · trace_event!\nlog_and_trace_event! · timestamp()"]
    end

    subgraph tc["mod trace_context"]
        TCF["current_span_w3c_trace_context\nspan_w3c_trace_context\ncurrent_span_trace_id\ncontext_from_w3c_trace_context\nset_parent_from_context\ntraceparent_context_from_env\nvalidate_tracestate_entries\nvalidate_tracestate_member"]
        TCSTATE["TRACESTATE_ENTRIES (RwLock)\nTRACEPARENT_CONTEXT (OnceLock)"]
    end

    subgraph tgt["mod targets (privé)"]
        TGTC["coder_otel.log_only\ncoder_otel.trace_safe\nis_log_export_target\nis_trace_safe_target"]
    end

    subgraph otlp_mod["mod otlp (privé)"]
        OTLPB["build_header_map\nbuild_grpc_tls_config\nbuild_http_client\nbuild_async_http_client\nresolve_otlp_timeout"]
    end

    REEXPORT --> cfg & prov & met & ev & tc

    OSET --> OPROV
    OEXP --> OSET
    OPROV --> BLDLOG & BLDTRACE
    BLDLOG & BLDTRACE --> OTLPB
    OPROV --> MC
    OPROV --> SAPPROC

    ST --> MC
    ST --> SHARED
    ST --> TGTC
    ST --> MRT

    MC --> MCFG
    MC --> MVAL
    MC --> MTAGS
    MC --> MNAMES
    MC --> MTIMER
    MC --> MRT
    MGLOBAL -.->|"install_global"| MC

    OPROV -.->|"global::set_tracer_provider"| OTEL["opentelemetry global"]
    OPROV -.->|"set_tracestate_entries"| TCSTATE
```

---

## 6. Diagramme de flux (initialisation d'un provider OTLP complet)

```mermaid
flowchart TD
    A["OtelProvider::from(settings)"] --> B{"logs / traces / métriques\nactivés ?"}
    B -->|"tout None"| Z0["clear tracestate\nretourne Ok(None)"]
    B -->|"au moins un actif"| C{"trace_enabled ?"}
    C -->|"oui"| D["validate_span_attributes\nvalidate_tracestate_entries"]
    C -->|"non"| E["validate_tracestate_entries seulement"]
    D & E --> F{"metrics_enabled ?"}
    F -->|"oui"| G["MetricsConfig::otlp()\n+ with_runtime_reader() si runtime_metrics\nMetricsClient::new()"]
    F -->|"non"| H["metrics = None"]
    G & H --> I["make_resource(Logs) / make_resource(Traces)"]
    I --> J{"log_enabled ?"}
    J -->|"oui"| K["build_logger(resource, exporter)\n→ resolve_exporter\n→ LogExporter (gRPC/HTTP)\n→ batch_exporter"]
    J -->|"non"| L["logger = None"]
    K & L --> M{"trace_enabled ?"}
    M -->|"oui"| N{"multi_thread runtime\net OtlpHttp ?"}
    N -->|"oui"| O["TokioBatchSpanProcessor\n(async reqwest client)"]
    N -->|"non"| P["BatchSpanProcessor\n(blocking reqwest client)"]
    O & P --> Q["tracer_provider_builder\n+ SpanAttributesProcessor si span_attributes"]
    M -->|"non"| R["tracer_provider = None"]
    Q & R --> S["set_tracestate_entries\nglobal::set_tracer_provider\nglobal::set_text_map_propagator\ninstall_global(metrics)"]
    S --> T["retourne Ok(Some(OtelProvider))"]
```

---

## 7. Diagramme de séquence (émission d'un événement d'outil via `SessionTelemetry`)

```mermaid
sequenceDiagram
    participant Caller as "coder-core (ou autre)"
    participant ST as "SessionTelemetry"
    participant MC as "MetricsClient"
    participant LOG as "log_event! (coder_otel.log_only)"
    participant TRC as "trace_event! (coder_otel.trace_safe)"
    participant OTEL as "OtelProvider layers (tracing_subscriber)"

    Caller->>ST: log_tool_result_with_tags(tool_name, call_id, args, extra_tags, trace_fields, future)
    ST->>ST: start = Instant::now()
    ST->>Caller: future().await -> result
    ST->>ST: duration = elapsed()
    ST->>ST: tool_result_with_tags(...)

    ST->>MC: counter("coder.tool.call", 1, tags)
    MC->>MC: validate_metric_name, validate_tags, attributes(tags)
    MC->>MC: meter.u64_counter.add(1, attributes)

    ST->>MC: record_duration("coder.tool.call.duration_ms", duration, tags)
    MC->>MC: meter.f64_histogram.record(ms, attributes)

    ST->>LOG: tracing::event!(target: coder_otel.log_only, tool_name, call_id, arguments, output, ...)
    LOG->>OTEL: filtre log_export_filter -> OtelLoggerProvider -> export OTLP

    ST->>TRC: tracing::event!(target: coder_otel.trace_safe, tool_name, call_id, output_length, ...)
    TRC->>OTEL: filtre trace_export_filter -> SdkTracerProvider -> export OTLP

    ST-->>Caller: result
```

---

## 8. Points d'attention

### Instrumentation OpenTelemetry

- **Deux signaux tracing distincts** : `coder_otel.log_only` est exporté
  uniquement vers les logs (données riches : prompt, output, arguments) ;
  `coder_otel.trace_safe` est exporté uniquement vers les traces (données à
  cardinalité réduite, pas de contenu utilisateur brut). La séparation est
  assurée par `is_log_export_target` / `is_trace_safe_target` dans `targets.rs`.
  Tout code ajoutant un événement doit choisir la bonne cible ou utiliser
  `log_and_trace_event!` pour émettre les deux.

- **Exporteurs** : le `BatchSpanProcessor` standard est utilisé pour les exports
  non-tokio ; le `TokioBatchSpanProcessor` (feature expérimentale du SDK) est
  activé uniquement sur les runtimes multi-thread, avec un client `reqwest::Client`
  async. Cette bifurcation dans `build_tracer_provider` est nécessaire car le
  SDK ne supporte pas encore `async fn` dans les processeurs de spans de façon
  universelle.

- **`GLOBAL_METRICS` est un `OnceLock`** : une fois installé par
  `OtelProvider::from`, le client global ne peut plus être remplacé dans le
  même processus. `SessionTelemetry::new` prend une snapshot du global à la
  construction ; les créations ultérieures de `SessionTelemetry` ne voient pas
  une reconfiguration du global après le premier `OtelProvider::from`.

- **`TRACESTATE_ENTRIES` est mutable** (`RwLock`) : contrairement au provider,
  les entrées de tracestate peuvent être réinitialisées (via
  `set_tracestate_entries`), ce qui est requis quand `OtelProvider::from` reçoit
  un `OtelExporter::None` (appel de `set_tracestate_entries(BTreeMap::new())`
  pour vider l'état précédent).

### Exporteurs

- **`OtelExporter::Statsig`** est désactivé en `debug_assertions` (retourne
  `OtelExporter::None`) pour éviter le bruit de trafic OTLP lors du
  développement local. En production (`release`), il résout vers un endpoint
  `https://ab.chatgpt.com/otlp/v1/metrics` avec une clé publique hard-codée.

- **Client HTTP bloquant vs async** : le client bloquant (`reqwest::blocking`)
  ne peut pas être construit depuis un contexte tokio multi-thread sans
  `block_in_place`. La fonction `build_http_client` gère trois cas : hors
  runtime (direct), runtime current-thread (spawn thread), runtime multi-thread
  (`block_in_place`). Ce pattern est fragile — tout changement de runtime à
  l'initialisation peut provoquer une panique tokio silencieuse.

- **mTLS** : `client_certificate` et `client_private_key` doivent être fournis
  ensemble — l'un sans l'autre retourne une erreur de configuration immédiate.

### Dette et points de vigilance

- **`SessionTelemetry` contient de nombreuses méthodes `#[allow(clippy::too_many_arguments)]`** :
  la signature de certaines méthodes (`record_api_request`, `record_websocket_connect`,
  `log_tool_result_with_tags`) dépasse 7 paramètres, ce qui est un signe de
  struct de contexte manquant. À terme, un type `ApiRequestContext` ou similaire
  permettrait d'alléger les signatures.

- **`MetricsClientInner` utilise des `Mutex` pour les caches de counters/histogrammes** :
  chaque premier appel à un nom de métrique acquiert le verrou pour insérer
  l'instrument. Les appels suivants accèdent directement au cache. En cas de
  poison mutex (panique dans le lock), `PoisonError::into_inner` est utilisé —
  comportement intentionnel pour éviter des silences de métriques.

- **`RuntimeMetricsSummary::merge` traite les champs `responses_api_*_ms`
  différemment de `tool_calls`** : les `RuntimeMetricTotals` sont cumulés
  (`saturating_add`) mais les champs scalaires de timing Responses API ne sont
  mis à jour que si la valeur entrante est non-nulle. Ce comportement est
  intentionnel (on préfère la valeur la plus récente non-zéro) mais peut être
  déroutant lors d'un merge de plusieurs snapshots.

- **Macros `log_event!` / `trace_event!` non exportées hors de `events`** :
  elles sont `pub(crate)` dans `shared.rs`. Tout nouveau site d'émission doit
  passer par `SessionTelemetry` ou utiliser les macros directement depuis les
  sous-modules de `events`. Il n'existe pas de point d'extension documenté pour
  les crates dépendantes.

- **Pas de doctests** (`doctest = false`) : la couverture vient des tests
  d'intégration dans `tests/suite/` (7 suites) et des `mod tests` inline
  (`config.rs`, `provider.rs`, `otlp.rs`, `trace_context.rs`, `tags.rs`).
