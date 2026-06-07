# `coder-analytics`

> Crate `lib` — dossier `coder-rs/analytics`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (8)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/accepted_lines.rs` | — | `struct AcceptedLineFingerprintSummary`, `fn accepted_line_fingerprints_from_unified_diff`, `fn fingerprint_hash`, `fn accepted_line_repo_hash_for_cwd` |
| `src/analytics_client_tests.rs` | _tests_ | — |
| `src/client.rs` | — | `struct AnalyticsEventsClient`, `fn new`, `fn disabled`, `fn track_skill_invocations`, `fn track_initialize`, `fn track_subagent_thread_started`, `fn track_guardian_review`, `fn track_app_mentioned`, `fn track_request`, `fn track_app_used`, `fn track_hook_run`, `fn track_plugin_used`, `fn track_compaction`, `fn track_turn_resolved_config`, `fn track_turn_token_usage`, `fn track_turn_codex_error`, `fn track_plugin_installed`, `fn track_plugin_uninstalled`, `fn track_plugin_enabled`, `fn track_plugin_disabled`, `fn track_response`, `fn track_error_response`, `fn track_server_request`, `fn track_server_response`, `fn track_effective_permissions_approval_response` … (+2) |
| `src/client_tests.rs` | _tests_ | — |
| `src/events.rs` | — | `enum AppServerRpcTransport`, `enum GuardianReviewDecision`, `enum GuardianReviewTerminalStatus`, `enum GuardianReviewFailureReason`, `enum GuardianReviewSessionKind`, `enum GuardianApprovalRequestSource`, `enum GuardianReviewedAction`, `struct GuardianReviewEventParams`, `struct GuardianReviewTrackContext`, `fn new`, `struct GuardianReviewAnalyticsResult`, `fn without_session`, `fn from_session` |
| `src/facts.rs` | — | `struct AcceptedLineFingerprint`, `struct TrackEventsContext`, `fn build_track_events_context`, `enum TurnSubmissionType`, `struct TurnResolvedConfigFact`, `enum ThreadInitializationMode`, `struct TurnTokenUsageFact`, `struct TurnCodexErrorFact`, `fn from_codex_err`, `enum TurnStatus`, `enum TurnSteerResult`, `enum TurnSteerRejectionReason`, `struct CoderTurnSteerEvent`, `enum AnalyticsJsonRpcError`, `enum TurnSteerRequestError`, `enum InputError`, `struct SkillInvocation`, `enum InvocationType`, `struct AppInvocation`, `struct SubAgentThreadStartedInput`, `enum CompactionTrigger`, `enum CompactionReason`, `enum CompactionImplementation`, `enum CompactionPhase`, `enum CompactionStrategy` … (+3) |
| `src/lib.rs` | — | `use accepted_lines`, `use client`, `use events`, `use facts`, `fn now_unix_seconds`, `fn now_unix_millis` |
| `src/reducer.rs` | — | — |
