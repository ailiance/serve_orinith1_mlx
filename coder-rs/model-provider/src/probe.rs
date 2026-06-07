//! Reachability probe for a model provider's `/models` endpoint.
//!
//! Reuses [`crate::models_endpoint::OpenAiModelsEndpoint`] (the same client the
//! models-manager uses) so the wizard can tell the user *why* a gateway is or
//! isn't usable, and surface the gateway's real model list.

use std::sync::Arc;

use coder_login::AuthManager;
use coder_model_provider_info::ModelProviderInfo;
use coder_models_manager::manager::ModelsEndpointClient;
use coder_protocol::error::CoderErr;

use crate::models_endpoint::OpenAiModelsEndpoint;

/// Outcome of probing a provider's `/models` endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeResult {
    /// Reachable and authenticated. Carries the model slugs returned.
    Ok { models: Vec<String> },
    /// Network failure (DNS, connection refused, TLS, timeout) — the `base_url`
    /// is wrong or the gateway is down.
    Unreachable { detail: String },
    /// HTTP 401/403 — the API key is missing or invalid (`env_key` unset?).
    Unauthorized { detail: String },
    /// HTTP 404 — no `/models` endpoint at this `base_url`.
    NotFound { detail: String },
    /// Any other failure (unexpected status, malformed response, …).
    Other { detail: String },
}

impl ProbeResult {
    /// Whether the provider responded successfully.
    pub fn is_ok(&self) -> bool {
        matches!(self, ProbeResult::Ok { .. })
    }
}

/// Probes `provider_info`'s `/models` endpoint to verify reachability and auth.
///
/// Never returns an error: every failure mode is mapped to a [`ProbeResult`]
/// variant so the caller can render an actionable message.
pub async fn probe_provider(
    provider_info: ModelProviderInfo,
    auth_manager: Option<Arc<AuthManager>>,
    client_version: &str,
) -> ProbeResult {
    let endpoint = OpenAiModelsEndpoint::new(provider_info, auth_manager);
    match endpoint.list_models(client_version).await {
        Ok((models, _etag)) => ProbeResult::Ok {
            models: models.into_iter().map(|m| m.slug).collect(),
        },
        Err(err) => classify(err),
    }
}

/// Convenience probe for an OpenAI-compatible gateway described by primitive
/// fields (the shape a wizard front-end collects), so callers need not depend on
/// `coder-model-provider-info`. Authenticates from `env_key` (read from the
/// environment) without an [`AuthManager`].
pub async fn probe_openai_compatible(
    name: &str,
    base_url: &str,
    env_key: Option<&str>,
    client_version: &str,
) -> ProbeResult {
    // This fork only supports the "responses" wire API, which is already the
    // default set by `create_openai_provider`.
    let mut info = ModelProviderInfo::create_openai_provider(Some(base_url.to_string()));
    info.name = name.to_string();
    info.env_key = env_key.map(str::to_string);
    probe_provider(info, None, client_version).await
}

fn classify(err: CoderErr) -> ProbeResult {
    match err {
        CoderErr::UnexpectedStatus(resp) => {
            let detail = format!("HTTP {} — {}", resp.status.as_u16(), truncate(&resp.body));
            match resp.status.as_u16() {
                401 | 403 => ProbeResult::Unauthorized { detail },
                404 => ProbeResult::NotFound { detail },
                _ => ProbeResult::Other { detail },
            }
        }
        CoderErr::Timeout | CoderErr::RequestTimeout => ProbeResult::Unreachable {
            detail: "délai dépassé en contactant la gateway".to_string(),
        },
        // Network/build/transport failures are surfaced as `Stream` by `map_api_error`.
        CoderErr::Stream(msg, _) => ProbeResult::Unreachable { detail: msg },
        CoderErr::ConnectionFailed(_) => ProbeResult::Unreachable {
            detail: "connexion impossible à la gateway".to_string(),
        },
        other => ProbeResult::Other {
            detail: other.to_string(),
        },
    }
}

fn truncate(body: &str) -> String {
    const MAX: usize = 200;
    let trimmed = body.trim();
    if trimmed.len() <= MAX {
        return trimmed.to_string();
    }
    let mut end = MAX;
    while !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}…", &trimmed[..end])
}
