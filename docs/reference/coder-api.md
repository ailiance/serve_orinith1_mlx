# `coder-api`

> Crate `lib` — dossier `coder-rs/coder-api`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (40)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/api_bridge.rs` | — | `fn map_api_error` |
| `src/api_bridge_tests.rs` | _tests_ | — |
| `src/auth.rs` | — | `enum AuthError`, `trait AuthProvider`, `type SharedAuthProvider`, `struct AuthHeaderTelemetry`, `fn auth_header_telemetry` |
| `src/common.rs` | — | `const WS_REQUEST_HEADER_TRACEPARENT_CLIENT_METADATA_KEY`, `const WS_REQUEST_HEADER_TRACESTATE_CLIENT_METADATA_KEY`, `struct CompactionInput`, `struct MemorySummarizeInput`, `struct RawMemory`, `struct RawMemoryMetadata`, `struct MemorySummarizeOutput`, `enum ResponseEvent`, `struct Reasoning`, `enum TextFormatType`, `struct TextFormat`, `struct TextControls`, `enum OpenAiVerbosity`, `struct ResponsesApiRequest`, `struct ResponseCreateWsRequest`, `struct ResponseProcessedWsRequest`, `fn response_create_client_metadata`, `enum ResponsesWsRequest`, `fn create_text_param_for_request`, `struct ResponseStream` |
| `src/endpoint/compact.rs` | — | `struct CompactClient`, `fn new`, `fn with_telemetry`, `fn compact`, `fn compact_input` |
| `src/endpoint/images.rs` | — | `struct ImagesClient`, `fn new`, `fn with_telemetry`, `fn generate`, `fn edit` |
| `src/endpoint/memories.rs` | — | `struct MemoriesClient`, `fn new`, `fn with_telemetry`, `fn summarize`, `fn summarize_input` |
| `src/endpoint/mod.rs` | — | `use compact`, `use images`, `use memories`, `use models`, `use realtime_call`, `use realtime_websocket`, `use responses`, `use responses_websocket`, `use search` |
| `src/endpoint/models.rs` | — | `struct ModelsClient`, `fn new`, `fn with_telemetry`, `fn list_models` |
| `src/endpoint/realtime_call.rs` | — | `struct RealtimeCallClient`, `struct RealtimeCallResponse`, `fn new`, `fn with_telemetry`, `fn create`, `fn create_with_session`, `fn create_with_headers`, `fn create_with_session_and_headers` |
| `src/endpoint/realtime_websocket/methods.rs` | — | `struct RealtimeWebsocketConnection`, `struct RealtimeWebsocketWriter`, `struct RealtimeWebsocketEvents`, `fn send_audio_frame`, `fn send_conversation_item_create`, `fn send_conversation_function_call_output`, `fn close`, `fn next_event`, `fn writer`, `fn events`, `fn send_response_create`, `fn send_session_update`, `fn send_payload`, `struct RealtimeWebsocketClient`, `fn new`, `fn connect`, `fn connect_webrtc_sideband` |
| `src/endpoint/realtime_websocket/methods_common.rs` | — | `fn session_update_session_json` |
| `src/endpoint/realtime_websocket/methods_v1.rs` | — | — |
| `src/endpoint/realtime_websocket/methods_v2.rs` | — | — |
| `src/endpoint/realtime_websocket/mod.rs` | — | `use methods`, `use methods_common`, `use protocol` |
| `src/endpoint/realtime_websocket/protocol.rs` | — | `use coder_protocol`, `enum RealtimeEventParser`, `enum RealtimeSessionMode`, `struct RealtimeSessionConfig` |
| `src/endpoint/realtime_websocket/protocol_common.rs` | — | — |
| `src/endpoint/realtime_websocket/protocol_v1.rs` | — | — |
| `src/endpoint/realtime_websocket/protocol_v2.rs` | — | — |
| `src/endpoint/responses.rs` | — | `struct ResponsesClient`, `struct ResponsesOptions`, `fn new`, `fn with_telemetry`, `fn stream_request`, `fn stream` |
| `src/endpoint/responses_websocket.rs` | — | `struct ResponsesWebsocketConnection`, `fn is_closed`, `fn send_response_processed`, `fn stream_request`, `struct ResponsesWebsocketClient`, `struct ResponsesWebsocketClose`, `struct ResponsesWebsocketProbe`, `fn new`, `fn connect`, `fn probe_handshake` |
| `src/endpoint/search.rs` | — | `struct SearchClient`, `fn new`, `fn with_telemetry`, `fn search` |
| `src/endpoint/session.rs` | — | — |
| `src/error.rs` | — | `enum ApiError` |
| `src/files.rs` | — | `const OPENAI_FILE_URI_PREFIX`, `const OPENAI_FILE_UPLOAD_LIMIT_BYTES`, `struct UploadedOpenAiFile`, `enum OpenAiFileError`, `fn openai_file_uri`, `fn upload_local_file` |
| `src/images.rs` | — | `struct ImageGenerationRequest`, `struct ImageEditRequest`, `struct ImageUrl`, `enum ImageBackground`, `enum ImageQuality`, `struct ImageResponse`, `struct ImageData` |
| `src/lib.rs` | — | `use crate`, `use coder_client`, `use coder_protocol` |
| `src/provider.rs` | — | `struct RetryConfig`, `fn to_policy`, `struct Provider`, `fn url_for_path`, `fn build_request`, `fn is_azure_responses_endpoint`, `fn websocket_url_for_path`, `fn is_azure_responses_provider` |
| `src/rate_limits.rs` | — | `struct RateLimitError`, `fn parse_default_rate_limit`, `fn parse_all_rate_limits`, `fn parse_rate_limit_for_limit`, `fn parse_rate_limit_event`, `fn parse_promo_message` |
| `src/requests/headers.rs` | — | `fn build_session_headers` |
| `src/requests/mod.rs` | — | `use responses` |
| `src/requests/responses.rs` | — | `enum Compression` |
| `src/search.rs` | — | `struct SearchRequest`, `enum SearchInput`, `struct SearchCommands`, `struct SearchQuery`, `struct OpenOperation`, `struct ClickOperation`, `struct FindOperation`, `struct ScreenshotOperation`, `struct FinanceOperation`, `enum FinanceAssetType`, `struct WeatherOperation`, `struct SportsOperation`, `enum SportsToolName`, `enum SportsFunction`, `enum SportsLeague`, `struct TimeOperation`, `enum SearchResponseLength`, `struct SearchSettings`, `struct ApproximateLocation`, `enum LocationType`, `enum SearchContextSize`, `struct SearchFilters`, `struct SearchImageSettings`, `enum AllowedCaller`, `struct SearchResponse` |
| `src/sse/mod.rs` | — | `use responses` |
| `src/sse/responses.rs` | — | `fn spawn_response_stream`, `struct ResponsesStreamEvent`, `fn kind`, `fn response_model`, `enum ResponsesEventError`, `fn into_api_error`, `fn process_responses_event`, `fn process_sse` |
| `src/telemetry.rs` | — | `trait SseTelemetry`, `trait WebsocketTelemetry` |
| `tests/clients.rs` | _tests_ | — |
| `tests/models_integration.rs` | _tests_ | — |
| `tests/realtime_websocket_e2e.rs` | _tests_ | — |
| `tests/sse_end_to_end.rs` | _tests_ | — |
