<!--
Documentation détaillée de la crate coder-api (coder-rs).
Rédigé en français ; identifiants Rust et extraits de code conservés.
Inventaire extrait du code réel (lecture intégrale des .rs sous coder-api/src/).
-->

# coder-api

> Clients typés des APIs Coder/OpenAI (Responses, Compaction, Memories,
> Search, Images, Models, Realtime) bâtis sur le transport générique de
> `coder-client`. Cette crate possède les modèles de requête/réponse, la
> configuration de provider (URLs, en-têtes, retry), l'injection des en-têtes
> d'authentification, le parsing des flux SSE/WebSocket en
> `ResponseEvent`/`ResponseStream`, et le mapping des erreurs HTTP et des
> instantanés de rate-limit.

| | |
|---|---|
| **Couche** | 4 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-api` est la **couche fil de fer** (« wire-level ») entre `coder-core`
(et les autres consommateurs métier) et les déploiements HTTP/WebSocket
concrets des APIs Coder/OpenAI. Elle :

- **Héberge les modèles** de requête/réponse et les constructeurs de requêtes
  pour les endpoints Responses et Compaction (`ResponsesApiRequest`,
  `CompactionInput`, `MemorySummarizeInput`, `SearchRequest`,
  `ImageGenerationRequest`…).
- **Possède la configuration de provider** : URL de base, en-têtes par défaut,
  paramètres de requête (query params), politique de retry (`RetryConfig` →
  `RetryPolicy`) et timeout d'inactivité du flux (`stream_idle_timeout`), via
  la struct [`Provider`].
- **Injecte l'authentification** sur les requêtes sortantes via le trait
  [`AuthProvider`] (en-têtes simples ou signature de requête complète).
- **Parse les flux SSE** (`text/event-stream`) en `ResponseEvent` poussés dans
  un `ResponseStream`, en incluant les instantanés de rate-limit, le modèle
  serveur, l'ETag de catalogue, les recommandations de vérification, et le
  mapping des erreurs spécifiques de l'API.
- **Parle WebSocket** : transport Responses sur WebSocket
  (`ResponsesWebsocketClient`) et transport temps réel audio/texte
  (`RealtimeWebsocketClient`) avec deux protocoles d'évènements (V1 / RealtimeV2).
- **Téléverse des fichiers locaux** vers le backend OpenAI/Coder
  (`upload_local_file`), et **mappe** les erreurs `ApiError` vers les erreurs
  de protocole `CoderErr` (`map_api_error`).

**Frontières (ce que la crate ne fait PAS)** :

- Elle n'effectue **aucun** rafraîchissement de jeton ni logique métier : la
  rotation/refresh de l'authentification et l'orchestration des tours
  appartiennent aux couches supérieures (`coder-core`). `coder-api` ne fait
  qu'**appliquer** l'auth fournie via `AuthProvider`.
- Elle ne réalise **pas** le transport HTTP lui-même : elle délègue à
  `coder-client` (`HttpTransport`, `ReqwestTransport`, `run_with_retry`). Le
  WebSocket est la seule exception (connexion directe via `tokio-tungstenite`,
  car `coder-client` ne couvre pas ce protocole).
- Elle ne décide **pas** de la politique de retry : elle l'**exprime**
  (`RetryConfig`) et la passe à `coder-client`.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-client` — transport HTTP générique (`HttpTransport`, `Request`,
    `Response`, `StreamResponse`, `ByteStream`, `RetryPolicy`, `run_with_retry`,
    `backoff`, `RequestTelemetry`, `TransportError`, builders rustls/CA).
  - `coder-protocol` — types de domaine partagés (`ResponseItem`, `TokenUsage`,
    `RateLimitSnapshot`, `RealtimeEvent`, `ModelInfo`, `CoderErr`,
    `SessionSource`, `PlanType`, `Verbosity`, `ReasoningEffort`…).
  - `coder-utils-rustls-provider` — `ensure_rustls_crypto_provider()` (init du
    fournisseur cryptographique rustls avant les connexions WebSocket TLS).
- **Dépendances externes notables** :
  - `reqwest` (features `json`, `stream`) — client HTTP utilisé directement par
    le module `files` (téléversement multipart/streamé).
  - `eventsource-stream` — décodage du framing SSE (`Eventsource`, `Event`).
  - `tokio-tungstenite` + `tungstenite` — connexions WebSocket (Responses WS et
    Realtime WS), TLS rustls, compression permessage-deflate.
  - `serde` / `serde_json` — sérialisation/désérialisation de tous les modèles.
  - `schemars` — `JsonSchema` sur les types de l'API Search.
  - `http` — `HeaderMap`, `Method`, `StatusCode`.
  - `regex-lite` — extraction du délai « try again in … » dans les erreurs SSE.
  - `base64` — décodage de l'en-tête `x-error-json`.
  - `chrono` — conversion d'un timestamp `resets_at` en `DateTime<Utc>`.
  - `async-channel`, `tokio` (`sync`, `time`, `net`, `fs`…), `futures`,
    `bytes`, `tokio-util`, `url`, `tracing`, `thiserror`, `async-trait`.
  - **dev** : `wiremock`, `tokio-test`, `pretty_assertions`, `assert_matches`,
    `tempfile`, `anyhow`.
- **Crates dépendantes** (qui l'utilisent) — 14 :
  `coder-app-server-transport`, `coder-backend-client`, `coder-cli`,
  `coder-cloud-tasks-client`, `coder-core`, `coder-exec-server`,
  `coder-image-generation-extension`, `coder-mcp`, `coder-model-provider`,
  `coder-model-provider-info`, `coder-otel`, `coder-response-debug-context`,
  `coder-rmcp-client`, `coder-web-search-extension`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade : déclare les modules (tous `pub(crate)`) et réexporte à plat l'API publique via `pub use` (voir §4.4). |
| `auth` | `pub(crate)` | Trait [`AuthProvider`] + `SharedAuthProvider`, `AuthError`, télémétrie d'en-tête d'auth. |
| `common` | `pub(crate)` | Modèles centraux : `ResponseEvent`, `ResponseStream`, `ResponsesApiRequest`, `CompactionInput`, `MemorySummarizeInput`, `Reasoning`, `TextControls`, requêtes WebSocket Responses, helpers de metadata. |
| `error` | `pub(crate)` | Enum `ApiError` (erreurs au niveau API) + conversions. |
| `provider` | `pub(crate)` | `Provider` (config endpoint), `RetryConfig`, détection Azure, construction d'URL HTTP/WS. |
| `rate_limits` | `pub(crate)` | Parsing des familles d'en-têtes de rate-limit et des évènements `coder.rate_limits` en `RateLimitSnapshot`. |
| `api_bridge` | `pub(crate)` | `map_api_error` : pont `ApiError` → `CoderErr` (couche protocole), décodage d'en-têtes d'erreur. |
| `requests` | `pub(crate)` | Sous-modules `headers` (construction d'en-têtes de session) et `responses` (`Compression`, `attach_item_ids`). |
| `requests::headers` | `pub(crate)` | `build_session_headers`, `subagent_header`, `insert_header`. |
| `requests::responses` | `pub(crate)` | enum `Compression`, `attach_item_ids`. |
| `sse` | `pub(crate)` | Façade SSE ; réexporte `spawn_response_stream`, `ResponsesStreamEvent`, `process_responses_event`. |
| `sse::responses` | `pub(crate)` | Cœur du parsing SSE : `spawn_response_stream`, `process_sse`, `process_responses_event`, modèles de désérialisation des évènements. |
| `telemetry` | `pub(crate)` | Traits de télémétrie `SseTelemetry`, `WebsocketTelemetry`, helper `run_with_request_telemetry`. |
| `files` | `pub(crate)` | Téléversement de fichiers locaux (`upload_local_file`) et erreurs `OpenAiFileError`. |
| `images` | `pub(crate)` | Modèles d'images (requêtes/réponses, qualité, fond). |
| `search` | `pub(crate)` | Modèles de l'API Search (commandes, opérations, paramètres). |
| `endpoint` | `pub(crate)` | Façade des clients d'endpoint ; réexporte tous les `*Client`. |
| `endpoint::session` | privé (`mod`) | `EndpointSession<T>` — couche commune execute/stream + retry + télémétrie partagée par tous les clients unaires. |
| `endpoint::compact` | `pub(crate)` | `CompactClient` (POST `responses/compact`). |
| `endpoint::memories` | `pub(crate)` | `MemoriesClient` (POST `memories/trace_summarize`). |
| `endpoint::models` | `pub(crate)` | `ModelsClient` (GET `models`, ETag, `client_version`). |
| `endpoint::images` | `pub(crate)` | `ImagesClient` (POST `images/generations`, `images/edits`). |
| `endpoint::search` | `pub(crate)` | `SearchClient` (POST `alpha/search`). |
| `endpoint::responses` | `pub(crate)` | `ResponsesClient` + `ResponsesOptions` (stream SSE POST `responses`). |
| `endpoint::responses_websocket` | `pub(crate)` | `ResponsesWebsocketClient`/`Connection`/`Probe`/`Close` (transport Responses sur WebSocket). |
| `endpoint::realtime_call` | `pub(crate)` | `RealtimeCallClient` (POST `realtime/calls`, WebRTC SDP, multipart/JSON). |
| `endpoint::realtime_websocket` | `pub(crate)` | Façade Realtime WS ; réexporte client, connexion, parser, config de session. |
| `endpoint::realtime_websocket::methods` | `pub(crate)` | `RealtimeWebsocketClient`/`Connection`/`Writer`/`Events`, `WsStream` (pompe), gestion du transcript actif, construction d'URL WS. |
| `endpoint::realtime_websocket::methods_common` | privé | Dispatch V1/V2 des messages sortants et de la `session.update` ; `session_update_session_json`. |
| `endpoint::realtime_websocket::methods_v1` | privé | Constructeurs de messages V1 (« quicksilver »). |
| `endpoint::realtime_websocket::methods_v2` | privé | Constructeurs de messages RealtimeV2 (outils background_agent / remain_silent). |
| `endpoint::realtime_websocket::protocol` | `pub(crate)` | Types de session/messages WS (sérialisation) + enums publics (`RealtimeEventParser`…) + dispatch `parse_realtime_event`. |
| `endpoint::realtime_websocket::protocol_common` | privé | Helpers de parsing d'évènements partagés V1/V2. |
| `endpoint::realtime_websocket::protocol_v1` | privé | `parse_realtime_event_v1`. |
| `endpoint::realtime_websocket::protocol_v2` | privé | `parse_realtime_event_v2`. |

> Tous les modules de premier niveau sont déclarés `pub(crate)` dans `lib.rs` ;
> leur API publique est exposée **à plat** à la racine de la crate via `pub use`
> (voir §4.4). Les fichiers `*_tests.rs` et blocs `#[cfg(test)] mod tests` ne
> sont pas inventoriés ci-dessous (sauf le module `api_bridge_tests`, déclaré
> via `#[path]`).

## 4. Inventaire complet (pub + privé)

> Convention de visibilité : **pub** = exporté hors crate (généralement
> réexporté à plat par `lib.rs`) ; **pub(crate)** / **pub(super)** = interne au
> crate/module parent ; **privé** = local au module. Les types de protocole
> Realtime WS marqués `pub(super)` ne sortent pas du sous-module
> `realtime_websocket`.

### 4.1 Types (structs / enums / traits / impls)

#### Module `error`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum ApiError` | **pub** | Erreurs au niveau API : `Transport`, `Api{status,message}`, `Stream`, `ContextWindowExceeded`, `QuotaExceeded`, `UsageNotIncluded`, `Retryable{message,delay}`, `RateLimit`, `InvalidRequest`, `CyberPolicy`, `ServerOverloaded`. |
| `impl From<RateLimitError> for ApiError` | privé | Convertit une erreur de rate-limit en `ApiError::RateLimit`. |

#### Module `auth`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum AuthError` | **pub** | `Build(String)` / `Transient(String)` ; erreur lors de l'application de l'auth. |
| `impl From<AuthError> for TransportError` | privé | Mappe `Build`→`Build`, `Transient`→`Network`. |
| `trait AuthProvider: Send + Sync` | **pub** | `add_auth_headers` (obligatoire), `to_auth_headers` (défaut), `apply_auth` async (défaut header-only). |
| `type SharedAuthProvider = Arc<dyn AuthProvider>` | **pub** | Handle d'auth partagé passé aux clients. |
| `struct AuthHeaderTelemetry { attached: bool, name: Option<&'static str> }` | **pub** | Indicateur de présence de l'en-tête d'auth. |

#### Module `provider`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RetryConfig { max_attempts, base_delay, retry_429, retry_5xx, retry_transport }` | **pub** | Config retry haut niveau → `RetryPolicy`. |
| `impl RetryConfig` (`to_policy`) | **pub** | Conversion en `coder_client::RetryPolicy`. |
| `struct Provider { name, base_url, query_params, headers, retry, stream_idle_timeout }` | **pub** | Config d'un déploiement d'API concret. |
| `impl Provider` | **pub** | `url_for_path`, `build_request`, `is_azure_responses_endpoint`, `websocket_url_for_path`. |
| `mod tests` | privé (`cfg(test)`) | Détection d'URLs Azure. |

#### Module `common`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct CompactionInput<'a>` | **pub** | Payload d'entrée de l'endpoint de compaction (référence à `&[ResponseItem]`, `Serialize`). |
| `struct MemorySummarizeInput` | **pub** | Payload de l'endpoint de résumé mémoire ; `raw_memories` sérialisé en `traces`. |
| `struct RawMemory { id, metadata, items }` | **pub** | Une mémoire brute à résumer. |
| `struct RawMemoryMetadata { source_path }` | **pub** | Métadonnées d'une mémoire brute. |
| `struct MemorySummarizeOutput { raw_memory, memory_summary }` | **pub** | Sortie d'un résumé (`Deserialize`, alias `trace_summary`/`raw_memory`). |
| `enum ResponseEvent` | **pub** | Évènement de flux : `Created`, `OutputItemDone/Added`, `ServerModel`, `ModelVerifications`, `ServerReasoningIncluded`, `Completed{…}`, `OutputTextDelta`, `ToolCallInputDelta{…}`, `ReasoningSummaryDelta`, `ReasoningContentDelta`, `ReasoningSummaryPartAdded`, `RateLimits`, `ModelsEtag`. |
| `struct Reasoning { effort, summary }` | **pub** | Contrôles de raisonnement (`Serialize`). |
| `enum TextFormatType` | privé | `JsonSchema` (défaut), pour le champ `text.format.type`. |
| `struct TextFormat { type, strict, schema, name }` | privé | Format de sortie JSON Schema. |
| `struct TextControls { verbosity, format }` | **pub** | Contrôles du champ `text` de l'API Responses. |
| `enum OpenAiVerbosity` | **pub** | `Low` / `Medium` (défaut) / `High`. |
| `impl From<VerbosityConfig> for OpenAiVerbosity` | privé | Conversion depuis la config de protocole. |
| `struct ResponsesApiRequest` | **pub** | Corps complet de la requête Responses (modèle, instructions, input, tools, reasoning, store, stream, include, text, client_metadata…). |
| `impl From<&ResponsesApiRequest> for ResponseCreateWsRequest` | privé | Conversion HTTP→WS de la requête. |
| `struct ResponseCreateWsRequest` | **pub** | Variante WebSocket de la requête Responses (ajoute `previous_response_id`, `generate`). |
| `struct ResponseProcessedWsRequest { response_id }` | **pub** | Accusé de traitement WS (`response.processed`). |
| `enum ResponsesWsRequest` | **pub** | `#[serde(tag="type")]` : `ResponseCreate` / `ResponseProcessed`. |
| `struct ResponseStream { rx_event, upstream_request_id }` | **pub** | Flux d'évènements (récepteur `mpsc`) + `x-request-id` amont. |
| `impl Stream for ResponseStream` | **pub** | Implémente `futures::Stream<Item=Result<ResponseEvent, ApiError>>`. |

#### Module `rate_limits`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct RateLimitError { message }` | **pub** | Erreur de rate-limit (`Display`). |
| `impl Display for RateLimitError` | privé | Formatage du message. |
| `struct RateLimitEventWindow` | privé | Fenêtre d'un évènement `coder.rate_limits` (`used_percent`, `window_minutes`, `reset_at`). |
| `struct RateLimitEventDetails { primary, secondary }` | privé | Détails primaire/secondaire d'un évènement. |
| `struct RateLimitEventCredits { has_credits, unlimited, balance }` | privé | Crédits d'un évènement. |
| `struct RateLimitEvent { kind, plan_type, rate_limits, credits, metered_limit_name, limit_name }` | privé | Évènement de rate-limit désérialisé. |
| `mod tests` | privé (`cfg(test)`) | Tests de parsing d'en-têtes. |

#### Module `api_bridge`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct UsageErrorResponse { error }` | privé | Enveloppe d'erreur d'usage (429). |
| `struct UsageErrorBody { error_type, plan_type, resets_at }` | privé | Corps d'erreur d'usage. |
| `mod tests` (`#[path="api_bridge_tests.rs"]`) | privé (`cfg(test)`) | Tests du mapping d'erreurs (fichier `api_bridge_tests.rs`). |

#### Module `requests::responses`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum Compression` | **pub** | `None` (défaut) / `Zstd` ; compression du corps de requête. |

#### Module `sse::responses`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct Error` | privé (`#[allow(dead_code)]`) | Erreur SSE désérialisée (`type`, `code`, `message`, `plan_type`, `resets_at`). |
| `struct ResponseCompleted { id, usage, end_turn }` | privé | Payload de `response.completed`. |
| `struct ResponseCompletedUsage` | privé | Comptage de tokens du complété. |
| `impl From<ResponseCompletedUsage> for TokenUsage` | privé | Conversion vers le type de protocole. |
| `struct ResponseCompletedInputTokensDetails { cached_tokens }` | privé | Détail tokens d'entrée. |
| `struct ResponseCompletedOutputTokensDetails { reasoning_tokens }` | privé | Détail tokens de sortie. |
| `struct ResponsesStreamEvent` | `pub(crate)` | Évènement SSE/WS brut désérialisé (`kind`, `headers`, `metadata`, `response`, `item`, deltas…). |
| `impl ResponsesStreamEvent` | (méthodes mixtes) | `kind` (**pub**), `response_model` (**pub**), `model_verifications` (`pub(crate)`). |
| `enum ResponsesEventError { Api(ApiError) }` | **pub** | Erreur issue du traitement d'un évènement. |
| `impl ResponsesEventError` (`into_api_error`) | **pub** | Extraction de l'`ApiError`. |
| `mod tests` | privé (`cfg(test)`) | Tests de parsing SSE. |

#### Module `telemetry`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `trait SseTelemetry: Send + Sync` | **pub** | `on_sse_poll(result, duration)` — observabilité des polls SSE. |
| `trait WebsocketTelemetry: Send + Sync` | **pub** | `on_ws_request`, `on_ws_event` — observabilité du transport WS. |
| `trait WithStatus` | `pub(crate)` | Abstrait `status()` sur `Response`/`StreamResponse`. |
| `impl WithStatus for Response` / `for StreamResponse` | `pub(crate)` | Implémentations de `status()`. |

#### Module `files`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct UploadedOpenAiFile` | **pub** | Résultat d'un téléversement (`file_id`, `uri`, `download_url`, `file_name`, `file_size_bytes`, `mime_type`, `path`). |
| `enum OpenAiFileError` | **pub** | Erreurs de téléversement (`MissingPath`, `NotAFile`, `ReadFile`, `FileTooLarge`, `Request`, `UnexpectedStatus`, `Decode`, `UploadNotReady`, `UploadFailed`). |
| `struct CreateFileResponse { file_id, upload_url }` | privé | Réponse de création de fichier. |
| `struct DownloadLinkResponse` | privé | Réponse de finalisation (`status`, `download_url`, `file_name`, `mime_type`, `error_message`). |
| `mod tests` | privé (`cfg(test)`) | Tests `wiremock` du flux d'upload. |

#### Module `images`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ImageGenerationRequest` | **pub** | Requête de génération d'image (`prompt`, `background`, `model`, `n`, `quality`, `size`). |
| `struct ImageEditRequest` | **pub** | Requête d'édition d'image (ajoute `images: Vec<ImageUrl>`). |
| `struct ImageUrl { image_url }` | **pub** | URL/data-URL d'une image source. |
| `enum ImageBackground` | **pub** | `Transparent` / `Opaque` / `Auto`. |
| `enum ImageQuality` | **pub** | `Low` / `Medium` / `High` / `Auto`. |
| `struct ImageResponse` | **pub** | Réponse (`created`, `data`, `background`, `quality`, `size`). |
| `struct ImageData { b64_json }` | **pub** | Image encodée base64. |

#### Module `search`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SearchRequest` | **pub** | Requête Search (`id`, `model`, `reasoning`, `input`, `commands`, `settings`, `max_output_tokens`). |
| `enum SearchInput` | **pub** | `#[serde(untagged)]` : `Text(String)` / `Items(Vec<ResponseItem>)`. |
| `struct SearchCommands` | **pub** | Commandes de recherche (`search_query`, `image_query`, `open`, `click`, `find`, `screenshot`, `finance`, `weather`, `sports`, `time`, `response_length`). `JsonSchema`. |
| `struct SearchQuery { q, recency, domains }` | **pub** | Requête de moteur de recherche. `JsonSchema`. |
| `struct OpenOperation { ref_id, lineno }` | **pub** | Ouverture de page. `JsonSchema`. |
| `struct ClickOperation { ref_id, id }` | **pub** | Clic sur lien numéroté. `JsonSchema`. |
| `struct FindOperation { ref_id, pattern }` | **pub** | Recherche de motif dans une page. `JsonSchema`. |
| `struct ScreenshotOperation { ref_id, pageno }` | **pub** | Capture d'une page PDF. `JsonSchema`. |
| `struct FinanceOperation { ticker, type, market }` | **pub** | Cours financier. `JsonSchema`. |
| `enum FinanceAssetType` | **pub** | `Equity` / `Fund` / `Crypto` / `Index`. `JsonSchema`. |
| `struct WeatherOperation { location, start, duration }` | **pub** | Prévision météo. `JsonSchema`. |
| `struct SportsOperation` | **pub** | Calendrier/classement sportif (`tool`, `fn`, `league`, `team`…). `JsonSchema`. |
| `enum SportsToolName` | **pub** | `Sports`. `JsonSchema`. |
| `enum SportsFunction` | **pub** | `Schedule` / `Standings`. `JsonSchema`. |
| `enum SportsLeague` | **pub** | `Nba`/`Wnba`/`Nfl`/`Nhl`/`Mlb`/`Epl`/`Ncaamb`/`Ncaawb`/`Ipl`. `JsonSchema`. |
| `struct TimeOperation { utc_offset }` | **pub** | Heure par décalage UTC. `JsonSchema`. |
| `enum SearchResponseLength` | **pub** | `Short` / `Medium` / `Long`. `JsonSchema`. |
| `struct SearchSettings` | **pub** | Paramètres (`user_location`, `search_context_size`, `filters`, `image_settings`, `allowed_callers`, `external_web_access`). |
| `struct ApproximateLocation { type, country, region, city, timezone }` | **pub** | Localisation approximative. |
| `enum LocationType` | **pub** | `Approximate`. |
| `enum SearchContextSize` | **pub** | `Low` / `Medium` / `High`. |
| `struct SearchFilters { allowed_domains, blocked_domains }` | **pub** | Filtres de domaines. |
| `struct SearchImageSettings { max_results, caption }` | **pub** | Paramètres de recherche d'images. |
| `enum AllowedCaller` | **pub** | `Direct` / `Shell` / `CodeInterpreter`. |
| `struct SearchResponse { encrypted_output }` | **pub** | Réponse Search (sortie chiffrée). |

#### Module `endpoint::session`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct EndpointSession<T: HttpTransport>` | `pub(crate)` | Couche commune : transport + provider + auth + télémétrie de requête. |
| `impl<T> EndpointSession<T>` | `pub(crate)` | `new`, `with_request_telemetry`, `provider`, `make_request` (privé), `execute`, `execute_with`, `stream_with`. |

#### Clients d'endpoint (un type par module)

| Symbole | Module | Visibilité | Rôle |
|---------|--------|-----------|------|
| `struct CompactClient<T>` | `endpoint::compact` | **pub** | Client de l'endpoint de compaction. |
| `struct CompactHistoryResponse { output }` | `endpoint::compact` | privé | Désérialisation de la réponse. |
| `struct MemoriesClient<T>` | `endpoint::memories` | **pub** | Client de résumé mémoire. |
| `struct SummarizeResponse { output }` | `endpoint::memories` | privé | Désérialisation de la réponse. |
| `struct ModelsClient<T>` | `endpoint::models` | **pub** | Client de listage des modèles (ETag, `client_version`). |
| `struct ImagesClient<T>` | `endpoint::images` | **pub** | Client de génération/édition d'images. |
| `struct SearchClient<T>` | `endpoint::search` | **pub** | Client de recherche. |
| `struct ResponsesClient<T>` | `endpoint::responses` | **pub** | Client Responses (stream SSE). |
| `struct ResponsesOptions` | `endpoint::responses` | **pub** | Options transport/en-têtes (`session_id`, `thread_id`, `session_source`, `extra_headers`, `compression`, `turn_state`). `Default`. |
| `struct RealtimeCallClient<T>` | `endpoint::realtime_call` | **pub** | Client de création d'appel WebRTC. |
| `struct RealtimeCallResponse { sdp, call_id }` | `endpoint::realtime_call` | **pub** | Réponse d'appel WebRTC (SDP + `call_id` depuis `Location`). |
| `struct BackendRealtimeCallRequest<'a> { sdp, session }` | `endpoint::realtime_call` | privé | Corps JSON pour le shape backend (`/backend-api`). |

#### Module `endpoint::responses_websocket`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct WsStream` | privé | Pompe WebSocket (tâche tokio, canal de commandes, réception). |
| `enum WsCommand { Send{…} }` | privé | Commande envoyée à la pompe. |
| `impl WsStream` (+ `impl Drop`) | privé | `new`, `request`, `send`, `next` ; `drop` annule la pompe. |
| `struct ResponsesWebsocketConnection` | **pub** | Connexion WS Responses (stream partagé, idle timeout, drapeaux serveur). |
| `impl std::fmt::Debug for ResponsesWebsocketConnection` | privé | `Debug` masquant le stream. |
| `impl ResponsesWebsocketConnection` | **pub** | `is_closed`, `send_response_processed`, `stream_request`. |
| `struct ResponsesWebsocketClient { provider, auth }` | **pub** | Client de connexion WS Responses. |
| `struct ResponsesWebsocketClose { code, reason }` | **pub** | Frame de fermeture capturé par un probe. |
| `struct ResponsesWebsocketProbe` | **pub** | Résultat d'un probe handshake (`url`, `status`, `reasoning_included`, `models_etag_present`, `server_model_present`, `immediate_close`). |
| `impl ResponsesWebsocketClient` | **pub** | `new`, `connect`, `probe_handshake`. |
| `struct WrappedWebsocketError { code, message }` | privé | Erreur WS enveloppée. |
| `struct WrappedWebsocketErrorEvent { kind, status, error, headers }` | privé | Évènement `type:"error"` enveloppé. |
| `mod tests` | privé (`cfg(test)`) | Tests du parsing d'erreurs WS et du merge d'en-têtes. |

#### Module `endpoint::realtime_websocket::methods`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct WsStream` | privé | Pompe WS realtime (canal `async-channel` + commande `Send`/`Close`). |
| `enum WsCommand { Send{…}, Close{…} }` | privé | Commandes de la pompe (avec fermeture explicite). |
| `impl WsStream` (+ `impl Drop`) | privé | `new` (renvoie `(Self, Receiver)`), `request`, `send`, `close` ; `drop` annule. |
| `struct RealtimeWebsocketConnection { writer, events }` | **pub** | Connexion temps réel (façade lecture+écriture). |
| `struct RealtimeWebsocketWriter` | **pub** (`Clone`) | Côté écriture (stream partagé, `is_closed`, parser). |
| `struct RealtimeWebsocketEvents` | **pub** (`Clone`) | Côté lecture (récepteur, état transcript, parser). |
| `struct ActiveTranscriptState` | privé (`Default`) | État du transcript reconstitué (`entries`, compteurs). |
| `impl RealtimeWebsocketConnection` | **pub** | `send_audio_frame`, `send_conversation_item_create`, `send_conversation_function_call_output`, `close`, `next_event`, `writer`, `events`, `new` (privé). |
| `impl RealtimeWebsocketWriter` | **pub** | `send_audio_frame`, `send_conversation_item_create`, `send_conversation_function_call_output`, `send_response_create`, `send_session_update`, `close`, `send_json` (privé), `send_payload`. |
| `impl RealtimeWebsocketEvents` | **pub** | `next_event`, `update_active_transcript` (privé). |
| `struct RealtimeWebsocketClient { provider }` | **pub** | Client realtime WS. |
| `impl RealtimeWebsocketClient` | **pub** | `new`, `connect`, `connect_webrtc_sideband`, `connect_webrtc_sideband_once` (privé), `connect_realtime_websocket_url` (privé). |
| `mod tests` | privé (`cfg(test)`) | Tests de parsing V1/V2 et d'URL WS (dont e2e). |

#### Module `endpoint::realtime_websocket::protocol`

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `enum RealtimeEventParser { V1, RealtimeV2 }` | **pub** | Sélecteur de protocole d'évènements. |
| `enum RealtimeSessionMode { Conversational, Transcription }` | **pub** | Mode de session. |
| `struct RealtimeSessionConfig` | **pub** | Config de session (`instructions`, `model`, `session_id`, `event_parser`, `session_mode`, `output_modality`, `voice`). |
| `enum RealtimeOutboundMessage` | `pub(super)` | Messages sortants WS (`input_audio_buffer.append`, `conversation.handoff.append`, `response.create`, `session.update`, `conversation.item.create`). |
| `struct SessionUpdateSession` | `pub(super)` | Payload `session.update` (`id`, `type`, `model`, `instructions`, `output_modalities`, `audio`, `tools`, `tool_choice`). |
| `enum SessionType { Quicksilver, Realtime, Transcription }` | `pub(super)` | Type de session. |
| `struct SessionAudio { input, output }` | `pub(super)` | Bloc audio. |
| `struct SessionAudioInput` | `pub(super)` | Entrée audio (`format`, `noise_reduction`, `transcription`, `turn_detection`). |
| `struct SessionInputAudioTranscription { model }` | `pub(super)` | Modèle de transcription. |
| `struct SessionAudioFormat { type, rate }` | `pub(super)` | Format audio. |
| `enum AudioFormatType { AudioPcm }` | `pub(super)` | `audio/pcm`. |
| `struct SessionAudioOutput { format, voice }` | `pub(super)` | Sortie audio. |
| `struct SessionNoiseReduction { type }` | `pub(super)` | Réduction de bruit. |
| `enum NoiseReductionType { NearField }` | `pub(super)` | Type de réduction. |
| `struct SessionTurnDetection` | `pub(super)` | Détection de tour (`type`, `interrupt_response`, `create_response`, `silence_duration_ms`). |
| `enum TurnDetectionType { ServerVad }` | `pub(super)` | VAD serveur. |
| `struct SessionAudioOutputFormat { type, rate }` | `pub(super)` | Format de sortie audio. |
| `struct ConversationMessageItem { type, role, content }` | `pub(super)` | Item message. |
| `enum ConversationItemType { Message, FunctionCallOutput }` | `pub(super)` | Type d'item. |
| `enum ConversationRole { User }` | `pub(super)` | Rôle. |
| `enum ConversationItemPayload` | `pub(super)` | `#[serde(untagged)]` : `Message` / `FunctionCallOutput`. |
| `struct ConversationFunctionCallOutputItem { type, call_id, output }` | `pub(super)` | Sortie d'appel de fonction. |
| `struct ConversationItemContent { type, text }` | `pub(super)` | Contenu d'item. |
| `enum ConversationContentType { InputText }` | `pub(super)` | Type de contenu. |
| `struct SessionFunctionTool { type, name, description, parameters }` | `pub(super)` | Outil de fonction. |
| `enum SessionToolType { Function }` | `pub(super)` | Type d'outil. |

### 4.2 Fonctions et méthodes

> Les méthodes des `impl` listés en §4.1 ne sont pas répétées ici (résumées
> dans la colonne « Rôle »). Cette section liste les **fonctions libres** et
> les méthodes notables porteuses de logique.

#### `provider`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `Provider::url_for_path(&self, path) -> String` | **pub** | Concatène base + path + query params. |
| `Provider::build_request(&self, method, path) -> Request` | **pub** | Construit une `coder_client::Request`. |
| `Provider::is_azure_responses_endpoint(&self) -> bool` | **pub** | Détecte un endpoint Azure Responses. |
| `Provider::websocket_url_for_path(&self, path) -> Result<Url, url::ParseError>` | **pub** | Convertit le scheme http(s)→ws(s). |
| `RetryConfig::to_policy(&self) -> RetryPolicy` | **pub** | Construit la `RetryPolicy`. |
| `is_azure_responses_provider(name, base_url) -> bool` | **pub** | Détection Azure par nom ou marqueur d'URL. |
| `matches_azure_responses_base_url(base_url) -> bool` | privé | Compare l'URL aux 6 marqueurs Azure. |

#### `auth`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `AuthProvider::add_auth_headers(&self, &mut HeaderMap)` | **pub** (trait) | Ajoute les en-têtes d'auth disponibles sans le corps. |
| `AuthProvider::to_auth_headers(&self) -> HeaderMap` | **pub** (défaut) | Retourne les en-têtes d'auth. |
| `AuthProvider::apply_auth(&self, Request) -> Result<Request, AuthError>` | **pub** (async, défaut) | Applique l'auth à la requête complète. |
| `auth_header_telemetry(auth) -> AuthHeaderTelemetry` | **pub** | Indique si `authorization` est attaché. |

#### `common`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `response_create_client_metadata(client_metadata, trace) -> Option<HashMap<String,String>>` | **pub** | Injecte `traceparent`/`tracestate` W3C dans les métadonnées client. |
| `create_text_param_for_request(verbosity, output_schema, output_schema_strict) -> Option<TextControls>` | **pub** | Construit `TextControls` (nom de format `"coder_output_schema"`). |
| `ResponsesStreamEvent` impl (cf. §4.1) | mixte | `kind`/`response_model`/`model_verifications`. |

#### `rate_limits`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `parse_default_rate_limit(headers) -> Option<RateLimitSnapshot>` | **pub** | Famille d'en-têtes `coder` par défaut. |
| `parse_all_rate_limits(headers) -> Vec<RateLimitSnapshot>` | **pub** | Toutes les familles connues, clés par limit id. |
| `parse_rate_limit_for_limit(headers, limit_id) -> Option<RateLimitSnapshot>` | **pub** | Famille pour un limit id donné. |
| `parse_rate_limit_event(payload) -> Option<RateLimitSnapshot>` | **pub** | Évènement `coder.rate_limits` (JSON). |
| `parse_promo_message(headers) -> Option<String>` | **pub** | En-tête `x-coder-promo-message`. |
| `parse_rate_limit_reached_type(headers) -> Option<RateLimitReachedType>` | `pub(crate)` | En-tête `x-coder-rate-limit-reached-type`. |
| `map_event_window` / `parse_rate_limit_window` / `parse_credits_snapshot` | privé | Helpers de parsing de fenêtres/crédits. |
| `parse_header_f64` / `_i64` / `_bool` / `_str` | privé | Lecture typée d'un en-tête. |
| `has_rate_limit_data` / `header_name_to_limit_id` / `normalize_limit_id` | privé | Détection/normalisation de limit id. |

#### `api_bridge`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `map_api_error(err: ApiError) -> CoderErr` | **pub** | Mappe les erreurs API vers les erreurs de protocole (overload, cyber, usage limit, 429, 4xx/5xx…). |
| `extract_request_tracking_id` / `extract_request_id` / `extract_header` | privé | Extraction d'en-têtes d'identifiants. |
| `extract_x_error_json_code(headers) -> Option<String>` | privé | Décode `x-error-json` (base64→JSON→`error.code`). |

#### `requests::headers`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `build_session_headers(session_id, thread_id) -> HeaderMap` | **pub** | En-têtes `session-id` / `thread-id`. |
| `subagent_header(&Option<SessionSource>) -> Option<String>` | `pub(crate)` | Étiquette de sous-agent (`review`, `compact`, `memory_consolidation`, `collab_spawn`, `Other`). |
| `insert_header(&mut HeaderMap, name, value)` | `pub(crate)` | Insertion tolérante (ignore les noms/valeurs invalides). |

#### `requests::responses`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `attach_item_ids(&mut Value, &[ResponseItem])` | `pub(crate)` | Réinjecte les `id` d'items dans le corps JSON (cas Azure store). |

#### `sse::responses`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `spawn_response_stream(stream_response, idle_timeout, telemetry, turn_state) -> ResponseStream` | **pub** | Émet d'abord les évènements d'en-tête (ServerModel, RateLimits, ModelsEtag, ReasoningIncluded) puis lance `process_sse` dans une tâche. |
| `process_sse(stream, tx_event, idle_timeout, telemetry)` | (module) | Boucle de lecture SSE avec timeout d'inactivité, émission des évènements jusqu'au `response.completed`. |
| `process_responses_event(event) -> Result<Option<ResponseEvent>, ResponsesEventError>` | `pub(crate)` | Mappe un évènement brut vers un `ResponseEvent` ou une erreur API. |
| `header_openai_model_value_from_json` / `model_verifications_from_json_value` / `parse_model_verification` / `json_value_as_string` | privé | Helpers d'extraction depuis le JSON. |
| `try_parse_retry_after(&Error) -> Option<Duration>` | privé | Extrait « try again in N s/ms » via regex. |
| `is_context_window_error` / `is_quota_exceeded_error` / `is_usage_not_included` / `is_invalid_prompt_error` / `is_cyber_policy_error` / `is_server_overloaded_error` | privé | Prédicats de classification d'erreur SSE. |
| `cyber_policy_fallback_message` / `cyber_policy_message` | privé | Message de repli pour la politique cyber. |
| `rate_limit_regex() -> &'static Regex` | privé | Regex `OnceLock` du délai de rate-limit. |

#### `telemetry`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `run_with_request_telemetry(policy, telemetry, make_request, send) -> Result<T, TransportError>` | `pub(crate)` | Enveloppe `run_with_retry` pour attacher la télémétrie par tentative (unaire et streaming). |
| `http_status(&TransportError) -> Option<StatusCode>` | privé | Extrait le statut d'une erreur HTTP. |

#### `files`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `openai_file_uri(file_id) -> String` | **pub** | Préfixe `sediment://` + id. |
| `upload_local_file(base_url, auth, path) -> Result<UploadedOpenAiFile, OpenAiFileError>` | **pub** | Téléverse un fichier local (create → PUT blob → finalize avec retry). |
| `authorized_request(auth, method, url) -> reqwest::RequestBuilder` | privé | Builder reqwest avec en-têtes d'auth + timeout. |
| `build_reqwest_client() -> reqwest::Client` | privé | Client reqwest avec CA personnalisée (fallback par défaut). |

#### `endpoint::session`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `EndpointSession::new(transport, provider, auth) -> Self` | `pub(crate)` | Construit la session. |
| `EndpointSession::with_request_telemetry(self, telemetry) -> Self` | `pub(crate)` | Attache la télémétrie de requête. |
| `EndpointSession::provider(&self) -> &Provider` | `pub(crate)` | Accès au provider. |
| `EndpointSession::make_request(&self, …) -> Request` | privé | Construit la requête (en-têtes + corps JSON). |
| `EndpointSession::execute(method, path, headers, body) -> Result<Response, ApiError>` | `pub(crate)` | Appel unaire (délègue à `execute_with`). |
| `EndpointSession::execute_with(…, configure) -> Result<Response, ApiError>` | `pub(crate)` (`#[instrument]`) | Appel unaire avec hook de configuration de requête + retry + auth. |
| `EndpointSession::stream_with(…, configure) -> Result<StreamResponse, ApiError>` | `pub(crate)` (`#[instrument]`) | Appel streaming avec hook + retry + auth. |

#### Clients d'endpoint (méthodes publiques)

| Signature | Module | Rôle |
|-----------|--------|------|
| `CompactClient::{new, with_telemetry, compact, compact_input}` ; `path` (privé) | `compact` | POST `responses/compact` ; `compact_input` encode `CompactionInput`. |
| `MemoriesClient::{new, with_telemetry, summarize, summarize_input}` ; `path` (privé) | `memories` | POST `memories/trace_summarize`. |
| `ModelsClient::{new, with_telemetry, list_models}` ; `path`, `append_client_version_query` (privés) | `models` | GET `models?client_version=…` ; retourne `(Vec<ModelInfo>, Option<ETag>)`. |
| `ImagesClient::{new, with_telemetry, generate, edit}` ; `post_image_request` (privé) | `images` | POST `images/generations` / `images/edits`. |
| `SearchClient::{new, with_telemetry, search}` ; `path` (privé) | `search` | POST `alpha/search`. |
| `ResponsesClient::{new, with_telemetry, stream_request, stream}` ; `path` (privé) | `responses` | Stream SSE POST `responses` ; `stream_request` gère en-têtes de session, subagent, item ids Azure. |
| `RealtimeCallClient::{new, with_telemetry, create, create_with_session, create_with_headers, create_with_session_and_headers}` ; `path`, `uses_backend_request_shape` (privés) | `realtime_call` | POST `realtime/calls` ; corps SDP brut, multipart (API) ou JSON (`/backend-api`). |
| `realtime_session_json` / `decode_sdp_response` / `decode_call_id_from_location` | `realtime_call` (privés) | Encodage session + décodage réponse/`Location`. |

#### `endpoint::responses_websocket` (fonctions libres)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `ResponsesWebsocketClient::{new, connect, probe_handshake}` | **pub** | Connexion + probe handshake (diagnostic). |
| `ResponsesWebsocketConnection::{is_closed, send_response_processed, stream_request}` | **pub** | État + envoi d'accusé + stream de requête WS. |
| `immediate_close_from_message` / `close_frame_to_probe` | privé | Capture du frame de fermeture immédiat. |
| `merge_request_headers(provider, extra, default) -> HeaderMap` | privé | Fusion d'en-têtes (provider > extra > default). |
| `connect_websocket(url, headers, turn_state) -> Result<(WsStream, StatusCode, bool, Option<String>, Option<String>), ApiError>` | privé | Handshake WS (TLS rustls/CA, deflate), lit les en-têtes serveur. |
| `websocket_config() -> WebSocketConfig` | privé | Active permessage-deflate. |
| `map_ws_error(err, url) -> ApiError` | privé | Mappe `WsError` vers `ApiError`. |
| `parse_wrapped_websocket_error_event` / `map_wrapped_websocket_error_event` | privé | Parsing/mapping des évènements `type:"error"` enveloppés. |
| `json_headers_to_http_headers` / `json_header_value` | privé | Conversion en-têtes JSON → `HeaderMap`. |
| `run_websocket_response_stream(…)` | privé | Boucle de réception WS → `ResponseEvent` (rate-limits, modèle, vérifications). |
| `send_websocket_request(…)` | privé | Envoi du frame de requête WS avec timeout + télémétrie. |

#### `endpoint::realtime_websocket` (fonctions libres)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `session_update_session_json(config) -> serde_json::Result<Value>` | **pub** (`methods_common`) | Sérialise la `session.update` finale (id/model injectés). |
| `parse_realtime_event(payload, parser) -> Option<RealtimeEvent>` | `pub(super)` (`protocol`) | Dispatch V1/V2. |
| `parse_realtime_event_v1(payload)` / `parse_conversation_item_done_event` | privé (`protocol_v1`) | Parsing V1. |
| `parse_realtime_event_v2(payload)` + helpers (`parse_response_event_response_id`, `parse_output_audio_delta_event`, `parse_conversation_item_done_event`, `parse_handoff_requested_event`, `parse_noop_requested_event`, `extract_input_transcript`) | privé (`protocol_v2`) | Parsing RealtimeV2 (outils background_agent/remain_silent). |
| `parse_realtime_payload` / `parse_session_updated_event` / `parse_transcript_delta_event` / `parse_transcript_done_event` / `parse_error_event` | `pub(super)` (`protocol_common`) | Helpers de parsing partagés. |
| `normalized_session_mode` / `conversation_item_create_message` / `conversation_function_call_output_message` / `session_update_session` / `websocket_intent` | `pub(super)` (`methods_common`) | Dispatch V1/V2 des messages sortants. |
| `conversation_item_create_message` / `conversation_handoff_append_message` / `session_update_session` / `websocket_intent` (V1) | `pub(super)` (`methods_v1`) | Constructeurs V1 (« quicksilver »). |
| `conversation_item_create_message` / `conversation_function_call_output_message` / `session_update_session` / `output_modality_value` / `websocket_intent` (V2) | privé/`pub(super)` (`methods_v2`) | Constructeurs RealtimeV2. |
| `merge_request_headers` / `with_session_id_header` / `websocket_config` / `websocket_url_from_api_url` / `websocket_url_from_api_url_for_call` / `normalize_realtime_path` | privé (`methods`) | Fusion d'en-têtes, en-tête `x-session-id`, construction/normalisation de l'URL WS realtime. |
| `append_transcript_delta` / `apply_transcript_done` / `append_handoff_input` / `contains_transcript_entry` | privé (`methods`) | Reconstruction du transcript actif. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `WS_REQUEST_HEADER_TRACEPARENT_CLIENT_METADATA_KEY` | **pub** `const &str` | `common` | `"ws_request_header_traceparent"`. |
| `WS_REQUEST_HEADER_TRACESTATE_CLIENT_METADATA_KEY` | **pub** `const &str` | `common` | `"ws_request_header_tracestate"`. |
| `ACTIVE_LIMIT_HEADER` | privé `const &str` | `api_bridge` | `"x-coder-active-limit"`. |
| `REQUEST_ID_HEADER` | privé `const &str` | `api_bridge` | `"x-request-id"`. |
| `OAI_REQUEST_ID_HEADER` | privé `const &str` | `api_bridge` | `"x-oai-request-id"`. |
| `CF_RAY_HEADER` | privé `const &str` | `api_bridge` | `"cf-ray"`. |
| `X_OPENAI_AUTHORIZATION_ERROR_HEADER` | privé `const &str` | `api_bridge` | `"x-openai-authorization-error"`. |
| `X_ERROR_JSON_HEADER` | privé `const &str` | `api_bridge` | `"x-error-json"`. |
| `CYBER_POLICY_ERROR_CODE` | privé `const &str` | `api_bridge` | `"cyber_policy"`. |
| `CYBER_POLICY_FALLBACK_MESSAGE` | privé `const &str` | `api_bridge` | Message de repli politique cyber. |
| `OPENAI_FILE_URI_PREFIX` | **pub** `const &str` | `files` | `"sediment://"`. |
| `OPENAI_FILE_UPLOAD_LIMIT_BYTES` | **pub** `const u64` | `files` | `512 * 1024 * 1024` (512 Mo). |
| `OPENAI_FILE_REQUEST_TIMEOUT` | privé `const Duration` | `files` | 60 s. |
| `OPENAI_FILE_FINALIZE_TIMEOUT` | privé `const Duration` | `files` | 30 s. |
| `OPENAI_FILE_FINALIZE_RETRY_DELAY` | privé `const Duration` | `files` | 250 ms. |
| `OPENAI_FILE_USE_CASE` | privé `const &str` | `files` | `"coder"`. |
| `X_REASONING_INCLUDED_HEADER` | privé `const &str` | `sse::responses` | `"x-reasoning-included"`. |
| `OPENAI_MODEL_HEADER` | privé `const &str` | `sse::responses` | `"openai-model"`. |
| `REQUEST_ID_HEADER` | privé `const &str` | `sse::responses` | `"x-request-id"`. |
| `TRUSTED_ACCESS_FOR_CYBER_VERIFICATION` | privé `const &str` | `sse::responses` | `"trusted_access_for_cyber"`. |
| `MULTIPART_BOUNDARY` | privé `const &str` | `realtime_call` | `"coder-realtime-call-boundary"`. |
| `MULTIPART_CONTENT_TYPE` | privé `const &str` | `realtime_call` | `multipart/form-data; boundary=…`. |
| `X_AILIANCE_CODER_TURN_STATE_HEADER` | privé `const &str` | `responses_websocket` | `"x-coder-turn-state"`. |
| `X_MODELS_ETAG_HEADER` | privé `const &str` | `responses_websocket` | `"x-models-etag"`. |
| `X_REASONING_INCLUDED_HEADER` | privé `const &str` | `responses_websocket` | `"x-reasoning-included"`. |
| `OPENAI_MODEL_HEADER` | privé `const &str` | `responses_websocket` | `"openai-model"`. |
| `WEBSOCKET_CONNECTION_LIMIT_REACHED_CODE` | privé `const &str` | `responses_websocket` | `"websocket_connection_limit_reached"`. |
| `WEBSOCKET_CONNECTION_LIMIT_REACHED_MESSAGE` | privé `const &str` | `responses_websocket` | Message de limite de connexion (60 min). |
| `REALTIME_WIRE_LOG_TARGET` | privé `const &str` | `realtime_websocket::methods` | `"coder_api::realtime_websocket::wire"`. |
| `REALTIME_AUDIO_SAMPLE_RATE` | `pub(super)` `const u32` | `methods_common` | `24_000`. |
| `AGENT_FINAL_MESSAGE_PREFIX` | privé `const &str` | `methods_common` | `"\"Agent Final Message\":\n\n"`. |
| `BACKGROUND_AGENT_TOOL_NAME` / `SILENCE_TOOL_NAME` | privé `const &str` | `protocol_v2` | `"background_agent"` / `"remain_silent"`. |
| `DEFAULT_AUDIO_SAMPLE_RATE` / `DEFAULT_AUDIO_CHANNELS` | privé `const` | `protocol_v2` | `24_000` / `1`. |
| `TOOL_ARGUMENT_KEYS` | privé `const [&str;5]` | `protocol_v2` | `["input_transcript","input","text","prompt","query"]`. |
| `REALTIME_V2_OUTPUT_MODALITY_AUDIO/_TEXT` / `_TOOL_CHOICE` / `_BACKGROUND_AGENT_TOOL_NAME` / `_BACKGROUND_AGENT_TOOL_DESCRIPTION` / `_SILENCE_TOOL_NAME` / `_SILENCE_TOOL_DESCRIPTION` / `_INPUT_TRANSCRIPTION_MODEL` | privé `const &str` | `methods_v2` | Constantes des outils/modalités RealtimeV2 (`"audio"`, `"text"`, `"auto"`, `"gpt-4o-mini-transcribe"`…). |

### 4.4 API publique exportée (`pub use` dans `lib.rs`)

| Réexport | Source |
|----------|--------|
| `build_session_headers` | `crate::requests::headers` |
| `RequestTelemetry`, `ReqwestTransport`, `TransportError` | `coder_client` (ré-exposés) |
| `map_api_error` | `crate::api_bridge` |
| `AuthError`, `AuthProvider`, `SharedAuthProvider`, `AuthHeaderTelemetry`, `auth_header_telemetry` | `crate::auth` |
| `CompactionInput`, `MemorySummarizeInput`, `MemorySummarizeOutput`, `RawMemory`, `RawMemoryMetadata`, `Reasoning`, `OpenAiVerbosity`, `TextControls` | `crate::common` |
| `ResponseEvent`, `ResponseStream`, `ResponsesApiRequest`, `ResponsesWsRequest`, `ResponseCreateWsRequest`, `ResponseProcessedWsRequest` | `crate::common` |
| `WS_REQUEST_HEADER_TRACEPARENT_CLIENT_METADATA_KEY`, `WS_REQUEST_HEADER_TRACESTATE_CLIENT_METADATA_KEY`, `create_text_param_for_request`, `response_create_client_metadata` | `crate::common` |
| `CompactClient`, `MemoriesClient`, `ModelsClient`, `ImagesClient`, `SearchClient` | `crate::endpoint` |
| `ResponsesClient`, `ResponsesOptions` | `crate::endpoint` |
| `ResponsesWebsocketClient`, `ResponsesWebsocketConnection`, `ResponsesWebsocketClose`, `ResponsesWebsocketProbe` | `crate::endpoint` |
| `RealtimeCallClient`, `RealtimeCallResponse` | `crate::endpoint` |
| `RealtimeWebsocketClient`, `RealtimeWebsocketConnection`, `RealtimeWebsocketWriter`, `RealtimeWebsocketEvents` | `crate::endpoint` |
| `RealtimeEventParser`, `RealtimeOutputModality`, `RealtimeSessionConfig`, `RealtimeSessionMode` | `crate::endpoint` |
| `session_update_session_json` | `crate::endpoint` |
| `ApiError` | `crate::error` |
| `upload_local_file` | `crate::files` |
| `ImageBackground`, `ImageData`, `ImageEditRequest`, `ImageGenerationRequest`, `ImageQuality`, `ImageResponse`, `ImageUrl` | `crate::images` |
| `Provider`, `RetryConfig`, `is_azure_responses_provider` | `crate::provider` |
| `Compression` | `crate::requests` |
| Tous les types de `crate::search` (cf. §4.1) | `crate::search` |
| `SseTelemetry`, `WebsocketTelemetry` | `crate::telemetry` |
| `RealtimeAudioFrame`, `RealtimeEvent` | `coder_protocol::protocol` (ré-exposés) |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_api (lib.rs - façade pub use)"]
        ROOT["lib.rs<br/>(réexports à plat)"]
    end

    subgraph core["Noyau (modèles & config)"]
        COMMON["common<br/>(ResponseEvent, ResponseStream,<br/>ResponsesApiRequest, CompactionInput…)"]
        PROVIDER["provider<br/>(Provider, RetryConfig)"]
        AUTH["auth<br/>(AuthProvider, SharedAuthProvider)"]
        ERROR["error<br/>(ApiError)"]
        REQS["requests<br/>(headers, Compression, attach_item_ids)"]
    end

    subgraph parse["Parsing & mapping"]
        SSE["sse::responses<br/>(spawn_response_stream,<br/>process_sse, process_responses_event)"]
        RL["rate_limits<br/>(parse_*_rate_limit*)"]
        BRIDGE["api_bridge<br/>(map_api_error)"]
        TEL["telemetry<br/>(SseTelemetry, WebsocketTelemetry,<br/>run_with_request_telemetry)"]
    end

    subgraph ep["endpoint (clients)"]
        SESSION["session<br/>(EndpointSession execute/stream)"]
        RESP["responses (ResponsesClient)"]
        COMPACT["compact / memories / models /<br/>images / search"]
        RCALL["realtime_call (RealtimeCallClient)"]
        RWS["realtime_websocket<br/>(methods, protocol, v1/v2)"]
        RESPWS["responses_websocket<br/>(ResponsesWebsocketClient)"]
    end

    FILES["files<br/>(upload_local_file)"]

    ROOT --> COMMON & PROVIDER & AUTH & ERROR & SSE & RL & BRIDGE & TEL & FILES
    ROOT --> RESP & COMPACT & RCALL & RWS & RESPWS

    RESP --> SESSION
    COMPACT --> SESSION
    RCALL --> SESSION
    SESSION --> PROVIDER
    SESSION --> AUTH
    SESSION --> TEL
    RESP --> SSE
    SSE --> RL
    SSE --> COMMON
    RESPWS --> SSE
    RESPWS --> RL
    BRIDGE --> RL
    BRIDGE --> ERROR
    FILES --> AUTH

    SESSION -.->|HttpTransport| CLIENT["coder-client"]
    RWS -.->|tokio-tungstenite| WS["WebSocket TLS"]
    RESPWS -.->|tokio-tungstenite| WS
    COMMON -.->|types| PROTO["coder-protocol"]
    BRIDGE -.->|CoderErr| PROTO
```

## 6. Diagramme de flux (requête Responses → SSE → ResponseEvent)

```mermaid
flowchart TD
    A["ResponsesClient::stream_request(request, options)"] --> B["serde_json::to_value(request)"]
    B --> C{"store && provider Azure ?"}
    C -->|oui| D["attach_item_ids(body, input)"]
    C -->|non| E["en-têtes session / subagent"]
    D --> E
    E --> F["ResponsesClient::stream(body, headers, compression, turn_state)"]
    F --> G["EndpointSession::stream_with(POST responses)<br/>(Accept: text/event-stream)"]
    G --> H["run_with_request_telemetry → run_with_retry<br/>(auth.apply_auth puis transport.stream)"]
    H --> I["StreamResponse (headers + ByteStream)"]
    I --> J["spawn_response_stream(...)"]
    J --> K["émet en-têtes :<br/>ServerModel / RateLimits /<br/>ModelsEtag / ReasoningIncluded"]
    K --> L["process_sse : boucle eventsource<br/>(timeout idle_timeout)"]
    L --> M{"type d'évènement SSE"}
    M -->|output_item.* / *.delta / created| N["ResponseEvent::*"]
    M -->|response.completed| O["ResponseEvent::Completed → fin"]
    M -->|response.failed / incomplete| P["classification erreur<br/>(ContextWindow, Quota, CyberPolicy,<br/>InvalidRequest, ServerOverloaded, Retryable)"]
    N --> Q["tx_event.send → ResponseStream.rx_event"]
    O --> Q
    P --> R["ApiError stocké → envoyé en fin de flux"]
    R --> Q
    Q --> S["Consommateur (coder-core) : Stream<Result<ResponseEvent, ApiError>>"]
    S --> T{"ApiError ?"}
    T -->|oui| U["map_api_error(err) → CoderErr"]
    T -->|non| V["traitement métier"]
```

## 7. Diagramme de séquence (coder-core → coder-api → endpoint HTTP → flux d'events)

```mermaid
sequenceDiagram
    participant Core as coder-core (appelant)
    participant RC as ResponsesClient
    participant ES as EndpointSession
    participant Auth as AuthProvider
    participant TR as coder-client (HttpTransport)
    participant HTTP as Endpoint HTTP (/responses)
    participant SSE as spawn_response_stream / process_sse
    participant RS as ResponseStream

    Core->>RC: stream_request(request, options)
    RC->>RC: to_value + en-têtes (session, subagent)
    RC->>ES: stream_with(POST "responses", body, configure)
    ES->>ES: run_with_request_telemetry(retry policy)
    loop par tentative (retry 429/5xx/transport)
        ES->>Auth: apply_auth(request)
        Auth-->>ES: Request (en-têtes d'auth ajoutés)
        ES->>TR: transport.stream(request)
        TR->>HTTP: POST /responses (Accept: text/event-stream)
        HTTP-->>TR: 200 + en-têtes + flux SSE
        TR-->>ES: StreamResponse
    end
    ES-->>RC: StreamResponse
    RC->>SSE: spawn_response_stream(stream, idle_timeout, telemetry, turn_state)
    SSE->>RS: ServerModel / RateLimits / ModelsEtag / ReasoningIncluded
    par tâche tokio (process_sse)
        HTTP-->>SSE: event: response.output_item.done …
        SSE->>RS: ResponseEvent::OutputItemDone(item)
        HTTP-->>SSE: event: response.output_text.delta …
        SSE->>RS: ResponseEvent::OutputTextDelta(delta)
        HTTP-->>SSE: event: response.completed
        SSE->>RS: ResponseEvent::Completed{response_id, usage, end_turn}
    end
    RS-->>Core: Stream<Result<ResponseEvent, ApiError>>
    Core->>Core: en cas d'ApiError → map_api_error → CoderErr
```

## 8. Points d'attention

- **WebSocket hors `coder-client`** : `coder-client` ne couvre que le transport
  HTTP. Les chemins WebSocket (`responses_websocket`, `realtime_websocket`)
  ouvrent eux-mêmes la connexion via `tokio-tungstenite` et **rejouent**
  manuellement la politique de CA personnalisée
  (`maybe_build_rustls_client_config_with_custom_ca`) + l'init du provider rustls
  (`ensure_rustls_crypto_provider`). Tout changement de politique TLS côté HTTP
  doit être répercuté ici, sinon ces deux chemins divergent silencieusement.
- **Deux `WsStream` distincts** : `responses_websocket::WsStream` (canal tokio
  `unbounded`, commande `Send` uniquement) et `realtime_websocket::methods::WsStream`
  (canal `async-channel`, commandes `Send`+`Close`, renvoie un `Receiver`
  clonable). Ils ne partagent pas de code malgré un rôle proche — c'est
  intentionnel (l'écriture et la lecture realtime sont séparées via `Writer`/`Events`).
- **`#[expect(clippy::await_holding_invalid_type)]`** sur `send_response_processed`
  et `stream_request` (responses WS) : le `Mutex` tokio est tenu volontairement
  pendant l'attente pour sérialiser l'usage exclusif du socket. Ne pas
  « corriger » ce lint sans repenser la sérialisation.
- **`map_api_error` vs parsing SSE** : la classification d'erreur existe à **deux**
  endroits. `sse::responses` classe les erreurs **dans le flux** (`response.failed`/
  `incomplete`) en `ApiError`, puis `api_bridge::map_api_error` reclasse l'`ApiError`
  en `CoderErr` au niveau transport (statuts HTTP, en-têtes 429, `x-error-json`).
  Une nouvelle classe d'erreur doit potentiellement être ajoutée aux deux.
- **Heuristique du `call_id` realtime** : `decode_call_id_from_location` cherche le
  dernier segment commençant par `rtc_` dans l'en-tête `Location` (après avoir
  retiré la query). Le double segment `/calls/calls/` côté backend est géré par
  cette recherche du **dernier** segment.
- **Compatibilité fil de fer** : plusieurs champs sont renommés à la
  sérialisation pour rester compatibles avec le serveur :
  `MemorySummarizeInput.raw_memories` → `traces` ; `MemorySummarizeOutput`
  accepte l'alias `trace_summary`/`raw_memory` ; l'endpoint Memories utilise le
  chemin `memories/trace_summarize`. Renommer ces symboles côté Rust ne doit pas
  changer le nom sur le fil.
- **`attach_item_ids` ciblé Azure** : la réinjection des `id` d'items n'a lieu que
  si `store` est vrai **et** que le provider est détecté Azure
  (`is_azure_responses_endpoint`). C'est un contournement spécifique au backend
  Azure Responses, pas un comportement général.
- **`ResponseEvent::Created {}`** : l'évènement `response.created` est mappé en
  `ResponseEvent::Created` (variante sans champ) ; le `{}` dans le code est une
  initialisation de variant unit-like, à ne pas confondre avec des données.
- **Détection Azure par marqueurs d'URL** : `matches_azure_responses_base_url`
  s'appuie sur 6 sous-chaînes (`openai.azure.`, `cognitiveservices.azure.`,
  `aoai.azure.`, `azure-api.`, `azurefd.`, `windows.net/openai`). Un proxy
  `*.azurewebsites.net` n'est **pas** considéré Azure (couvert par les tests).
- **Capacité du canal SSE/WS** : le canal `mpsc` du flux est dimensionné à `1600`
  (`spawn_response_stream` et `stream_request` WS). Un consommateur lent peut
  faire reculer la pression (back-pressure) jusqu'au producteur.
- **Symboles `coder_*`** : les identifiants importés depuis les crates internes
  (`coder_client`, `coder_protocol`, `coder_utils_rustls_provider`) reflètent le
  rebrand « coder » du dépôt upstream ex-Codex ; ils sont conservés tels quels.
- **Doctests désactivés** (`doctest = false`) : la couverture provient des
  nombreux `#[cfg(test)] mod tests` (provider, rate_limits, sse, files, chaque
  client d'endpoint, realtime) et des tests d'intégration `tests/`
  (`clients.rs`, `models_integration.rs`, `realtime_websocket_e2e.rs`,
  `sse_end_to_end.rs`).
