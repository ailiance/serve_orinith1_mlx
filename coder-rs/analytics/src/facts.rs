use crate::events::AppServerRpcTransport;
use crate::events::CoderRuntimeMetadata;
use crate::events::GuardianReviewEventParams;
use coder_app_server_protocol::ClientRequest;
use coder_app_server_protocol::ClientResponsePayload;
use coder_app_server_protocol::InitializeParams;
use coder_app_server_protocol::JSONRPCErrorError;
use coder_app_server_protocol::RequestId;
use coder_app_server_protocol::ServerNotification;
use coder_app_server_protocol::ServerRequest;
use coder_app_server_protocol::ServerResponse;
use coder_plugin::PluginTelemetryMetadata;
use coder_protocol::config_types::ApprovalsReviewer;
use coder_protocol::config_types::ModeKind;
use coder_protocol::config_types::Personality;
use coder_protocol::config_types::ReasoningSummary;
use coder_protocol::config_types::ServiceTier;
use coder_protocol::error::CoderErr;
use coder_protocol::models::PermissionProfile;
use coder_protocol::openai_models::ReasoningEffort;
use coder_protocol::protocol::AskForApproval;
use coder_protocol::protocol::HookEventName;
use coder_protocol::protocol::HookRunStatus;
use coder_protocol::protocol::HookSource;
use coder_protocol::protocol::SessionSource;
use coder_protocol::protocol::SkillScope;
use coder_protocol::protocol::SubAgentSource;
use coder_protocol::protocol::TokenUsage;
use coder_protocol::request_permissions::RequestPermissionsResponse;
use serde::Serialize;
use std::path::PathBuf;

const INVALID_REQUEST_SUBREASON_MAX_BYTES: usize = 512;
const INVALID_REQUEST_SUBREASON_TRUNCATION_SUFFIX: &str = "...";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AcceptedLineFingerprint {
    pub path_hash: String,
    pub line_hash: String,
}

#[derive(Clone)]
pub struct TrackEventsContext {
    pub model_slug: String,
    pub thread_id: String,
    pub turn_id: String,
}

pub fn build_track_events_context(
    model_slug: String,
    thread_id: String,
    turn_id: String,
) -> TrackEventsContext {
    TrackEventsContext {
        model_slug,
        thread_id,
        turn_id,
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnSubmissionType {
    Default,
    Queued,
}

#[derive(Clone)]
pub struct TurnResolvedConfigFact {
    pub turn_id: String,
    pub thread_id: String,
    pub num_input_images: usize,
    pub submission_type: Option<TurnSubmissionType>,
    pub ephemeral: bool,
    pub session_source: SessionSource,
    pub model: String,
    pub model_provider: String,
    pub permission_profile: PermissionProfile,
    pub permission_profile_cwd: PathBuf,
    pub reasoning_effort: Option<ReasoningEffort>,
    pub reasoning_summary: Option<ReasoningSummary>,
    pub service_tier: Option<ServiceTier>,
    pub approval_policy: AskForApproval,
    pub approvals_reviewer: ApprovalsReviewer,
    pub sandbox_network_access: bool,
    pub collaboration_mode: ModeKind,
    pub personality: Option<Personality>,
    pub workspace_kind: Option<String>,
    pub is_first_turn: bool,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ThreadInitializationMode {
    New,
    Forked,
    Resumed,
}

#[derive(Clone)]
pub struct TurnTokenUsageFact {
    pub turn_id: String,
    pub thread_id: String,
    pub token_usage: TokenUsage,
}

#[derive(Clone)]
pub struct TurnCodexErrorFact {
    pub(crate) turn_id: String,
    pub(crate) thread_id: String,
    pub(crate) error: TurnCodexError,
}

impl TurnCodexErrorFact {
    pub fn from_coder_err(thread_id: String, turn_id: String, error: &CoderErr) -> Self {
        Self {
            turn_id,
            thread_id,
            error: TurnCodexError::from_coder_err(error),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CoderErrKind {
    TurnAborted,
    Stream,
    ContextWindowExceeded,
    ThreadNotFound,
    AgentLimitReached,
    SessionConfiguredNotFirstEvent,
    Timeout,
    RequestTimeout,
    Spawn,
    Interrupted,
    UnexpectedStatus,
    InvalidRequest,
    InvalidImageRequest,
    UsageLimitReached,
    ServerOverloaded,
    CyberPolicy,
    ResponseStreamFailed,
    ConnectionFailed,
    QuotaExceeded,
    UsageNotIncluded,
    InternalServerError,
    RetryLimit,
    InternalAgentDied,
    Sandbox,
    LandlockSandboxExecutableNotProvided,
    UnsupportedOperation,
    RefreshTokenFailed,
    Fatal,
    Io,
    Json,
    #[cfg(target_os = "linux")]
    LandlockRuleset,
    #[cfg(target_os = "linux")]
    LandlockPathFd,
    TokioJoin,
    EnvVar,
}

#[derive(Clone)]
pub(crate) struct TurnCodexError {
    pub(crate) kind: CoderErrKind,
    pub(crate) subreason: Option<String>,
    pub(crate) http_status_code: Option<u16>,
}

impl TurnCodexError {
    fn from_coder_err(error: &CoderErr) -> Self {
        Self {
            kind: error.into(),
            subreason: match error {
                CoderErr::InvalidRequest(message) => {
                    // InvalidRequest can contain raw provider response bodies, so bound the
                    // analytics copy without changing the source CoderErr.
                    let subreason = if message.len() <= INVALID_REQUEST_SUBREASON_MAX_BYTES {
                        message.clone()
                    } else {
                        let truncated_len = message.floor_char_boundary(
                            INVALID_REQUEST_SUBREASON_MAX_BYTES
                                .saturating_sub(INVALID_REQUEST_SUBREASON_TRUNCATION_SUFFIX.len()),
                        );
                        format!(
                            "{}{INVALID_REQUEST_SUBREASON_TRUNCATION_SUFFIX}",
                            &message[..truncated_len]
                        )
                    };
                    Some(subreason)
                }
                _ => None,
            },
            http_status_code: error.http_status_code_value(),
        }
    }
}

impl From<&CoderErr> for CoderErrKind {
    fn from(error: &CoderErr) -> Self {
        match error {
            CoderErr::TurnAborted => CoderErrKind::TurnAborted,
            CoderErr::Stream(..) => CoderErrKind::Stream,
            CoderErr::ContextWindowExceeded => CoderErrKind::ContextWindowExceeded,
            CoderErr::ThreadNotFound(_) => CoderErrKind::ThreadNotFound,
            CoderErr::AgentLimitReached { .. } => CoderErrKind::AgentLimitReached,
            CoderErr::SessionConfiguredNotFirstEvent => {
                CoderErrKind::SessionConfiguredNotFirstEvent
            }
            CoderErr::Timeout => CoderErrKind::Timeout,
            CoderErr::RequestTimeout => CoderErrKind::RequestTimeout,
            CoderErr::Spawn => CoderErrKind::Spawn,
            CoderErr::Interrupted => CoderErrKind::Interrupted,
            CoderErr::UnexpectedStatus(_) => CoderErrKind::UnexpectedStatus,
            CoderErr::InvalidRequest(_) => CoderErrKind::InvalidRequest,
            CoderErr::InvalidImageRequest() => CoderErrKind::InvalidImageRequest,
            CoderErr::UsageLimitReached(_) => CoderErrKind::UsageLimitReached,
            CoderErr::ServerOverloaded => CoderErrKind::ServerOverloaded,
            CoderErr::CyberPolicy { .. } => CoderErrKind::CyberPolicy,
            CoderErr::ResponseStreamFailed(_) => CoderErrKind::ResponseStreamFailed,
            CoderErr::ConnectionFailed(_) => CoderErrKind::ConnectionFailed,
            CoderErr::QuotaExceeded => CoderErrKind::QuotaExceeded,
            CoderErr::UsageNotIncluded => CoderErrKind::UsageNotIncluded,
            CoderErr::InternalServerError => CoderErrKind::InternalServerError,
            CoderErr::RetryLimit(_) => CoderErrKind::RetryLimit,
            CoderErr::InternalAgentDied => CoderErrKind::InternalAgentDied,
            CoderErr::Sandbox(_) => CoderErrKind::Sandbox,
            CoderErr::LandlockSandboxExecutableNotProvided => {
                CoderErrKind::LandlockSandboxExecutableNotProvided
            }
            CoderErr::UnsupportedOperation(_) => CoderErrKind::UnsupportedOperation,
            CoderErr::RefreshTokenFailed(_) => CoderErrKind::RefreshTokenFailed,
            CoderErr::Fatal(_) => CoderErrKind::Fatal,
            CoderErr::Io(_) => CoderErrKind::Io,
            CoderErr::Json(_) => CoderErrKind::Json,
            #[cfg(target_os = "linux")]
            CoderErr::LandlockRuleset(_) => CoderErrKind::LandlockRuleset,
            #[cfg(target_os = "linux")]
            CoderErr::LandlockPathFd(_) => CoderErrKind::LandlockPathFd,
            CoderErr::TokioJoin(_) => CoderErrKind::TokioJoin,
            CoderErr::EnvVar(_) => CoderErrKind::EnvVar,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnStatus {
    Completed,
    Failed,
    Interrupted,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnSteerResult {
    Accepted,
    Rejected,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnSteerRejectionReason {
    NoActiveTurn,
    ExpectedTurnMismatch,
    NonSteerableReview,
    NonSteerableCompact,
    EmptyInput,
    InputTooLarge,
}

#[derive(Clone)]
pub struct CoderTurnSteerEvent {
    pub expected_turn_id: Option<String>,
    pub accepted_turn_id: Option<String>,
    pub num_input_images: usize,
    pub result: TurnSteerResult,
    pub rejection_reason: Option<TurnSteerRejectionReason>,
    pub created_at: u64,
}

#[derive(Clone, Copy, Debug)]
pub enum AnalyticsJsonRpcError {
    TurnSteer(TurnSteerRequestError),
    Input(InputError),
}

#[derive(Clone, Copy, Debug)]
pub enum TurnSteerRequestError {
    NoActiveTurn,
    ExpectedTurnMismatch,
    NonSteerableReview,
    NonSteerableCompact,
}

#[derive(Clone, Copy, Debug)]
pub enum InputError {
    Empty,
    TooLarge,
}

impl From<TurnSteerRequestError> for TurnSteerRejectionReason {
    fn from(error: TurnSteerRequestError) -> Self {
        match error {
            TurnSteerRequestError::NoActiveTurn => Self::NoActiveTurn,
            TurnSteerRequestError::ExpectedTurnMismatch => Self::ExpectedTurnMismatch,
            TurnSteerRequestError::NonSteerableReview => Self::NonSteerableReview,
            TurnSteerRequestError::NonSteerableCompact => Self::NonSteerableCompact,
        }
    }
}

impl From<InputError> for TurnSteerRejectionReason {
    fn from(error: InputError) -> Self {
        match error {
            InputError::Empty => Self::EmptyInput,
            InputError::TooLarge => Self::InputTooLarge,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SkillInvocation {
    pub skill_name: String,
    pub skill_scope: SkillScope,
    pub skill_path: PathBuf,
    pub plugin_id: Option<String>,
    pub invocation_type: InvocationType,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InvocationType {
    Explicit,
    Implicit,
}

pub struct AppInvocation {
    pub connector_id: Option<String>,
    pub app_name: Option<String>,
    pub invocation_type: Option<InvocationType>,
}

#[derive(Clone)]
pub struct SubAgentThreadStartedInput {
    pub session_id: String,
    pub thread_id: String,
    pub parent_thread_id: Option<String>,
    pub product_client_id: String,
    pub client_name: String,
    pub client_version: String,
    pub model: String,
    pub ephemeral: bool,
    pub subagent_source: SubAgentSource,
    pub created_at: u64,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CompactionTrigger {
    Manual,
    Auto,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CompactionReason {
    UserRequested,
    ContextLimit,
    ModelDownshift,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CompactionImplementation {
    Responses,
    ResponsesCompactionV2,
    ResponsesCompact,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CompactionPhase {
    StandaloneTurn,
    PreTurn,
    MidTurn,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CompactionStrategy {
    Memento,
    PrefixCompaction,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CompactionStatus {
    Completed,
    Failed,
    Interrupted,
}

#[derive(Clone)]
pub struct CoderCompactionEvent {
    pub thread_id: String,
    pub turn_id: String,
    pub trigger: CompactionTrigger,
    pub reason: CompactionReason,
    pub implementation: CompactionImplementation,
    pub phase: CompactionPhase,
    pub strategy: CompactionStrategy,
    pub status: CompactionStatus,
    pub error: Option<String>,
    pub active_context_tokens_before: i64,
    pub active_context_tokens_after: i64,
    pub started_at: u64,
    pub completed_at: u64,
    pub duration_ms: Option<u64>,
}

#[allow(dead_code)]
pub(crate) enum AnalyticsFact {
    Initialize {
        connection_id: u64,
        params: InitializeParams,
        product_client_id: String,
        runtime: CoderRuntimeMetadata,
        rpc_transport: AppServerRpcTransport,
    },
    ClientRequest {
        connection_id: u64,
        request_id: RequestId,
        request: Box<ClientRequest>,
    },
    ClientResponse {
        connection_id: u64,
        request_id: RequestId,
        response: Box<ClientResponsePayload>,
    },
    ErrorResponse {
        connection_id: u64,
        request_id: RequestId,
        error: JSONRPCErrorError,
        error_type: Option<AnalyticsJsonRpcError>,
    },
    ServerRequest {
        connection_id: u64,
        request: Box<ServerRequest>,
    },
    ServerResponse {
        completed_at_ms: u64,
        response: Box<ServerResponse>,
    },
    EffectivePermissionsApprovalResponse {
        completed_at_ms: u64,
        request_id: RequestId,
        response: Box<RequestPermissionsResponse>,
    },
    ServerRequestAborted {
        completed_at_ms: u64,
        request_id: RequestId,
    },
    Notification(Box<ServerNotification>),
    // Facts that do not naturally exist on the app-server protocol surface, or
    // would require non-trivial protocol reshaping on this branch.
    Custom(CustomAnalyticsFact),
}

pub(crate) enum CustomAnalyticsFact {
    SubAgentThreadStarted(SubAgentThreadStartedInput),
    Compaction(Box<CoderCompactionEvent>),
    GuardianReview(Box<GuardianReviewEventParams>),
    TurnResolvedConfig(Box<TurnResolvedConfigFact>),
    TurnTokenUsage(Box<TurnTokenUsageFact>),
    TurnCodexError(Box<TurnCodexErrorFact>),
    SkillInvoked(SkillInvokedInput),
    AppMentioned(AppMentionedInput),
    AppUsed(AppUsedInput),
    HookRun(HookRunInput),
    PluginUsed(PluginUsedInput),
    PluginStateChanged(PluginStateChangedInput),
}

pub(crate) struct SkillInvokedInput {
    pub tracking: TrackEventsContext,
    pub invocations: Vec<SkillInvocation>,
}

pub(crate) struct AppMentionedInput {
    pub tracking: TrackEventsContext,
    pub mentions: Vec<AppInvocation>,
}

pub(crate) struct AppUsedInput {
    pub tracking: TrackEventsContext,
    pub app: AppInvocation,
}

pub(crate) struct HookRunInput {
    pub tracking: TrackEventsContext,
    pub hook: HookRunFact,
}

pub struct HookRunFact {
    pub event_name: HookEventName,
    pub hook_source: HookSource,
    pub status: HookRunStatus,
}

pub(crate) struct PluginUsedInput {
    pub tracking: TrackEventsContext,
    pub plugin: PluginTelemetryMetadata,
}

pub(crate) struct PluginStateChangedInput {
    pub plugin: PluginTelemetryMetadata,
    pub state: PluginState,
}

#[derive(Clone, Copy)]
pub(crate) enum PluginState {
    Installed,
    Uninstalled,
    Enabled,
    Disabled,
}
