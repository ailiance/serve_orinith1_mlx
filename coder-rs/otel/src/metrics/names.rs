pub const TOOL_CALL_COUNT_METRIC: &str = "coder.tool.call";
pub const TOOL_CALL_DURATION_METRIC: &str = "coder.tool.call.duration_ms";
pub const TOOL_CALL_UNIFIED_EXEC_METRIC: &str = "coder.tool.unified_exec";
pub const PROCESS_START_METRIC: &str = "coder.process.start";
pub const API_CALL_COUNT_METRIC: &str = "coder.api_request";
pub const API_CALL_DURATION_METRIC: &str = "coder.api_request.duration_ms";
pub const SSE_EVENT_COUNT_METRIC: &str = "coder.sse_event";
pub const SSE_EVENT_DURATION_METRIC: &str = "coder.sse_event.duration_ms";
pub const WEBSOCKET_REQUEST_COUNT_METRIC: &str = "coder.websocket.request";
pub const WEBSOCKET_REQUEST_DURATION_METRIC: &str = "coder.websocket.request.duration_ms";
pub const WEBSOCKET_EVENT_COUNT_METRIC: &str = "coder.websocket.event";
pub const WEBSOCKET_EVENT_DURATION_METRIC: &str = "coder.websocket.event.duration_ms";
pub const RESPONSES_API_OVERHEAD_DURATION_METRIC: &str = "coder.responses_api_overhead.duration_ms";
pub const RESPONSES_API_INFERENCE_TIME_DURATION_METRIC: &str =
    "coder.responses_api_inference_time.duration_ms";
pub const RESPONSES_API_ENGINE_IAPI_TTFT_DURATION_METRIC: &str =
    "coder.responses_api_engine_iapi_ttft.duration_ms";
pub const RESPONSES_API_ENGINE_SERVICE_TTFT_DURATION_METRIC: &str =
    "coder.responses_api_engine_service_ttft.duration_ms";
pub const RESPONSES_API_ENGINE_IAPI_TBT_DURATION_METRIC: &str =
    "coder.responses_api_engine_iapi_tbt.duration_ms";
pub const RESPONSES_API_ENGINE_SERVICE_TBT_DURATION_METRIC: &str =
    "coder.responses_api_engine_service_tbt.duration_ms";
pub const TURN_E2E_DURATION_METRIC: &str = "coder.turn.e2e_duration_ms";
pub const TURN_TTFT_DURATION_METRIC: &str = "coder.turn.ttft.duration_ms";
pub const TURN_TTFM_DURATION_METRIC: &str = "coder.turn.ttfm.duration_ms";
pub const TURN_NETWORK_PROXY_METRIC: &str = "coder.turn.network_proxy";
pub const TURN_MEMORY_METRIC: &str = "coder.turn.memory";
pub const TURN_TOOL_CALL_METRIC: &str = "coder.turn.tool.call";
pub const TURN_TOKEN_USAGE_METRIC: &str = "coder.turn.token_usage";
pub const GUARDIAN_REVIEW_COUNT_METRIC: &str = "coder.guardian.review";
pub const GUARDIAN_REVIEW_DURATION_METRIC: &str = "coder.guardian.review.duration_ms";
pub const GUARDIAN_REVIEW_TTFT_DURATION_METRIC: &str = "coder.guardian.review.ttft.duration_ms";
pub const GUARDIAN_REVIEW_TOKEN_USAGE_METRIC: &str = "coder.guardian.review.token_usage";
pub const GOAL_CREATED_METRIC: &str = "coder.goal.created";
pub const GOAL_RESUMED_METRIC: &str = "coder.goal.resumed";
pub const GOAL_COMPLETED_METRIC: &str = "coder.goal.completed";
pub const GOAL_BUDGET_LIMITED_METRIC: &str = "coder.goal.budget_limited";
pub const GOAL_USAGE_LIMITED_METRIC: &str = "coder.goal.usage_limited";
pub const GOAL_BLOCKED_METRIC: &str = "coder.goal.blocked";
pub const GOAL_TOKEN_COUNT_METRIC: &str = "coder.goal.token_count";
pub const GOAL_DURATION_SECONDS_METRIC: &str = "coder.goal.duration_s";
pub const PLUGIN_INSTALL_ELICITATION_SENT_METRIC: &str = "coder.plugins.install_elicitation.sent";
pub const PLUGIN_INSTALL_SUGGESTION_METRIC: &str = "coder.plugins.install_suggestion";
pub const CURATED_PLUGINS_STARTUP_SYNC_METRIC: &str = "coder.plugins.startup_sync";
pub const CURATED_PLUGINS_STARTUP_SYNC_FINAL_METRIC: &str = "coder.plugins.startup_sync.final";
pub const HOOK_RUN_METRIC: &str = "coder.hooks.run";
pub const HOOK_RUN_DURATION_METRIC: &str = "coder.hooks.run.duration_ms";
/// Duration for coarse startup phases, tagged by low-cardinality phase and status.
pub const STARTUP_PHASE_DURATION_METRIC: &str = "coder.startup.phase.duration_ms";
/// Total runtime of a startup prewarm attempt until it completes, tagged by final status.
pub const STARTUP_PREWARM_DURATION_METRIC: &str = "coder.startup_prewarm.duration_ms";
/// Age of the startup prewarm attempt when the first real turn resolves it, tagged by outcome.
pub const STARTUP_PREWARM_AGE_AT_FIRST_TURN_METRIC: &str =
    "coder.startup_prewarm.age_at_first_turn_ms";
pub const THREAD_STARTED_METRIC: &str = "coder.thread.started";
pub const THREAD_SKILLS_ENABLED_TOTAL_METRIC: &str = "coder.thread.skills.enabled_total";
pub const THREAD_SKILLS_KEPT_TOTAL_METRIC: &str = "coder.thread.skills.kept_total";
pub const THREAD_SKILLS_DESCRIPTION_TRUNCATED_CHARS_METRIC: &str =
    "coder.thread.skills.description_truncated_chars";
pub const THREAD_SKILLS_TRUNCATED_METRIC: &str = "coder.thread.skills.truncated";
