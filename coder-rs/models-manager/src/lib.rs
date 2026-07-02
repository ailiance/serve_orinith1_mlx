pub(crate) mod ailiance_models;
pub(crate) mod cache;
pub mod collaboration_mode_presets;
pub(crate) mod config;
pub mod manager;
pub mod model_info;
pub mod model_presets;
pub mod test_support;

pub use coder_app_server_protocol::AuthMode;
pub use config::ModelsManagerConfig;

/// Load the bundled model catalog shipped with `coder-models-manager`.
///
/// The catalog combines the JSON-embedded base models with the curated Ailiance
/// gateway aliases (see [`ailiance_models`]), so gateway aliases resolve as
/// known models instead of falling back to generic metadata.
///
/// # Errors
///
/// Returns a [`serde_json::Error`] if the embedded `models.json` fails to parse.
pub fn bundled_models_response()
-> std::result::Result<coder_protocol::openai_models::ModelsResponse, serde_json::Error> {
    let mut response: coder_protocol::openai_models::ModelsResponse =
        serde_json::from_str(include_str!("../models.json"))?;
    response.models.extend(ailiance_models::ailiance_models());
    Ok(response)
}

/// Convert the client version string to a whole version string (e.g. "1.2.3-alpha.4" -> "1.2.3").
pub fn client_version_to_whole() -> String {
    format!(
        "{}.{}.{}",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    )
}
