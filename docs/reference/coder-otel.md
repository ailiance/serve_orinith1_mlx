# `coder-otel`

> Crate `lib` — dossier `coder-rs/otel`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (30)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/config.rs` | — | `fn validate_span_attributes`, `struct OtelSettings`, `struct StatsigMetricsSettings`, `enum OtelHttpProtocol`, `struct OtelTlsConfig`, `enum OtelExporter` |
| `src/events/mod.rs` | — | — |
| `src/events/session_telemetry.rs` | — | `struct AuthEnvTelemetryMetadata`, `struct SessionTelemetryMetadata`, `struct SessionTelemetry`, `fn with_auth_env`, `fn with_model`, `fn with_metrics_service_name`, `fn with_metrics`, `fn with_metrics_without_metadata_tags`, `fn with_metrics_config`, `fn with_provider_metrics`, `fn counter`, `fn histogram`, `fn record_duration`, `fn record_startup_phase`, `fn record_turn_ttft`, `fn record_plugin_install_elicitation_sent`, `fn record_plugin_install_suggestion`, `fn start_timer`, `fn shutdown_metrics`, `fn snapshot_metrics`, `fn reset_runtime_metrics`, `fn runtime_metrics_summary`, `fn new`, `fn record_responses`, `fn conversation_starts` … (+15) |
| `src/events/shared.rs` | — | — |
| `src/lib.rs` | — | `use crate`, `use coder_utils_string`, `enum ToolDecisionSource`, `enum TelemetryAuthMode`, `fn start_global_timer`, `fn global_statsig_metrics_settings` |
| `src/metrics/client.rs` | — | `struct MetricsClient`, `fn new`, `fn counter`, `fn histogram`, `fn record_duration`, `fn start_timer`, `fn snapshot`, `fn shutdown` |
| `src/metrics/config.rs` | — | `enum MetricsExporter`, `struct MetricsConfig`, `fn otlp`, `fn in_memory`, `fn with_export_interval`, `fn with_runtime_reader`, `fn with_tag` |
| `src/metrics/error.rs` | — | `type Result`, `enum MetricsError` |
| `src/metrics/mod.rs` | — | `use crate`, `use names`, `use tags`, `fn global` |
| `src/metrics/names.rs` | — | `const TOOL_CALL_COUNT_METRIC`, `const TOOL_CALL_DURATION_METRIC`, `const TOOL_CALL_UNIFIED_EXEC_METRIC`, `const PROCESS_START_METRIC`, `const API_CALL_COUNT_METRIC`, `const API_CALL_DURATION_METRIC`, `const SSE_EVENT_COUNT_METRIC`, `const SSE_EVENT_DURATION_METRIC`, `const WEBSOCKET_REQUEST_COUNT_METRIC`, `const WEBSOCKET_REQUEST_DURATION_METRIC`, `const WEBSOCKET_EVENT_COUNT_METRIC`, `const WEBSOCKET_EVENT_DURATION_METRIC`, `const RESPONSES_API_OVERHEAD_DURATION_METRIC`, `const RESPONSES_API_INFERENCE_TIME_DURATION_METRIC`, `const RESPONSES_API_ENGINE_IAPI_TTFT_DURATION_METRIC`, `const RESPONSES_API_ENGINE_SERVICE_TTFT_DURATION_METRIC`, `const RESPONSES_API_ENGINE_IAPI_TBT_DURATION_METRIC`, `const RESPONSES_API_ENGINE_SERVICE_TBT_DURATION_METRIC`, `const TURN_E2E_DURATION_METRIC`, `const TURN_TTFT_DURATION_METRIC`, `const TURN_TTFM_DURATION_METRIC`, `const TURN_NETWORK_PROXY_METRIC`, `const TURN_MEMORY_METRIC`, `const TURN_TOOL_CALL_METRIC`, `const TURN_TOKEN_USAGE_METRIC` … (+26) |
| `src/metrics/process.rs` | — | `fn record_process_start_once` |
| `src/metrics/runtime_metrics.rs` | — | `struct RuntimeMetricTotals`, `fn is_empty`, `fn merge`, `struct RuntimeMetricsSummary`, `fn responses_api_summary` |
| `src/metrics/tags.rs` | — | `const APP_VERSION_TAG`, `const AUTH_MODE_TAG`, `const MODEL_TAG`, `const ORIGINATOR_TAG`, `const SERVICE_NAME_TAG`, `const SESSION_SOURCE_TAG`, `fn bounded_originator_tag_value`, `struct SessionMetricTagValues`, `fn into_tags` |
| `src/metrics/timer.rs` | — | `struct Timer`, `fn record` |
| `src/metrics/validation.rs` | — | — |
| `src/otlp.rs` | — | — |
| `src/provider.rs` | — | `struct OtelProvider`, `fn shutdown`, `fn from`, `fn logger_layer`, `fn tracing_layer`, `fn coder_export_filter`, `fn log_export_filter`, `fn trace_export_filter`, `fn metrics` |
| `src/targets.rs` | — | — |
| `src/trace_context.rs` | — | `fn current_span_w3c_trace_context`, `fn span_w3c_trace_context`, `fn current_span_trace_id`, `fn context_from_w3c_trace_context`, `fn set_parent_from_w3c_trace_context`, `fn set_parent_from_context`, `fn traceparent_context_from_env`, `fn validate_tracestate_entries`, `fn validate_tracestate_member` |
| `tests/harness/mod.rs` | _tests_ | — |
| `tests/suite/manager_metrics.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
| `tests/suite/otel_export_routing_policy.rs` | _tests_ | — |
| `tests/suite/otlp_http_loopback.rs` | _tests_ | — |
| `tests/suite/runtime_summary.rs` | _tests_ | — |
| `tests/suite/send.rs` | _tests_ | — |
| `tests/suite/snapshot.rs` | _tests_ | — |
| `tests/suite/timing.rs` | _tests_ | — |
| `tests/suite/validation.rs` | _tests_ | — |
| `tests/tests.rs` | _tests_ | — |
