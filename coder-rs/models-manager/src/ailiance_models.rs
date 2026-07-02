//! Built-in catalog of Ailiance gateway model aliases.
//!
//! The Ailiance gateway (`https://gateway.ailiance.fr/v1`) publishes a set of
//! stable aliases via `GET /v1/models` but serves no capability metadata, so
//! each alias would otherwise resolve to generic fallback metadata (wrong
//! context window, no picker visibility, no reasoning levels). This module
//! supplies a curated [`ModelInfo`] per alias, reusing the canonical base
//! instructions, so the aliases resolve as known models.
//!
//! The catalog is a single source of truth (the [`AILIANCE_MODELS`] table); the
//! per-model wire metadata (context window, base model) was captured from the
//! `x-ailiance-context-window` / `x-ailiance-base-model` response headers. See
//! `docs/plans/exploitation-modeles-gateway-ailiance.md`, Annexe §A.
//!
//! The two aliases that returned `502` at capture time (`ailiance-apertus`,
//! `ailiance-schgen-kicad`) are intentionally omitted until the gateway repairs
//! them; the catalog therefore lists 41 of the 43 published aliases.
//!
//! Beyond the gateway aliases, this catalog also carries local models served
//! directly by a local `vllm-mlx` instance (e.g. `ornith-1.0-35b`), grouped in a
//! dedicated section of [`AILIANCE_MODELS`]; these are not gateway aliases.

use coder_protocol::config_types::ReasoningSummary;
use coder_protocol::openai_models::ConfigShellToolType;
use coder_protocol::openai_models::InputModality;
use coder_protocol::openai_models::ModelInfo;
use coder_protocol::openai_models::ModelVisibility;
use coder_protocol::openai_models::ReasoningEffort;
use coder_protocol::openai_models::ReasoningEffortPreset;
use coder_protocol::openai_models::TruncationPolicyConfig;
use coder_protocol::openai_models::WebSearchToolType;
use coder_protocol::protocol::MultiAgentVersion;

use crate::model_info::BASE_INSTRUCTIONS;

/// Capability family of an Ailiance alias.
///
/// The family derives the reasoning levels and accepted input modalities for a
/// model, so the per-alias table stays compact.
#[derive(Debug, Clone, Copy)]
enum Family {
    /// Code-specialized models (Qwen-Coder, Devstral, ...).
    Coder,
    /// General-purpose chat/instruct models (Mistral, Qwen, Llama, ...).
    General,
    /// Reasoning models that expose explicit effort levels (DeepSeek-R1, ...).
    Reasoning,
    /// Multimodal models accepting image input (Pixtral, ...).
    Vision,
    /// Electronics/EDA domain fine-tunes (Qwen3-4B based).
    DomainEda,
    /// Apertus-70B domain fine-tunes (hardware/security/math, ...).
    DomainApertus,
}

impl Family {
    /// Returns the reasoning effort presets surfaced for this family.
    fn reasoning_levels(self) -> Vec<ReasoningEffortPreset> {
        match self {
            Family::Reasoning => vec![
                ReasoningEffortPreset {
                    effort: ReasoningEffort::Low,
                    description: "Fast responses with lighter reasoning".to_string(),
                },
                ReasoningEffortPreset {
                    effort: ReasoningEffort::Medium,
                    description: "Balances speed and reasoning depth".to_string(),
                },
                ReasoningEffortPreset {
                    effort: ReasoningEffort::High,
                    description: "Greater reasoning depth for complex problems".to_string(),
                },
            ],
            _ => Vec::new(),
        }
    }

    /// Returns the default reasoning effort applied when none is chosen.
    fn default_reasoning_level(self) -> Option<ReasoningEffort> {
        match self {
            Family::Reasoning => Some(ReasoningEffort::Medium),
            _ => None,
        }
    }

    /// Returns the input modalities accepted by this family.
    fn input_modalities(self) -> Vec<InputModality> {
        match self {
            Family::Vision => vec![InputModality::Text, InputModality::Image],
            _ => vec![InputModality::Text],
        }
    }
}

/// Curated specification for one gateway alias.
struct AilianceSpec {
    /// Alias as published by `GET /v1/models` (also the [`ModelInfo::slug`]).
    slug: &'static str,
    /// Human-readable name shown in the model picker.
    display_name: &'static str,
    /// Short description (base model / quantization).
    description: &'static str,
    /// Effective context window in tokens (from `x-ailiance-context-window`,
    /// or derived from the base model when the gateway omits the header).
    context_window: i64,
    /// Capability family driving reasoning, modalities, and tooling.
    family: Family,
    /// Picker sort order (lower is higher).
    priority: i32,
}

/// Source of truth — the 41 retained Ailiance aliases.
const AILIANCE_MODELS: &[AilianceSpec] = &[
    // --- Coder ---
    AilianceSpec {
        slug: "ailiance-coder-next",
        display_name: "Ailiance Coder Next",
        description: "Qwen3-Coder-Next (MLX 8bit).",
        context_window: 32_768,
        family: Family::Coder,
        priority: 0,
    },
    AilianceSpec {
        slug: "ailiance-coder-pro",
        display_name: "Ailiance Coder Pro",
        description: "Qwen3-Coder-30B-A3B-Instruct (MLX 4bit).",
        context_window: 262_144,
        family: Family::Coder,
        priority: 1,
    },
    AilianceSpec {
        slug: "ailiance-coder",
        display_name: "Ailiance Coder",
        description: "Qwen2.5-Coder-3B with mascarade LoRA.",
        context_window: 32_768,
        family: Family::Coder,
        priority: 2,
    },
    AilianceSpec {
        slug: "ailiance-qwen-coder",
        display_name: "Ailiance Qwen Coder",
        description: "Qwen3-Coder.",
        context_window: 131_072,
        family: Family::Coder,
        priority: 3,
    },
    AilianceSpec {
        slug: "ailiance-devstral-base",
        display_name: "Ailiance Devstral",
        description: "Devstral-Small-2-24B-Instruct (MLX 4bit).",
        context_window: 131_072,
        family: Family::Coder,
        priority: 4,
    },
    AilianceSpec {
        slug: "ailiance-cpp",
        display_name: "Ailiance C++",
        description: "Devstral-Small-2-24B tuned for C++.",
        context_window: 32_768,
        family: Family::Coder,
        priority: 5,
    },
    AilianceSpec {
        slug: "ailiance-python",
        display_name: "Ailiance Python",
        description: "Devstral / Qwen3-Coder tuned for Python.",
        context_window: 32_768,
        family: Family::Coder,
        priority: 6,
    },
    AilianceSpec {
        slug: "ailiance-rust-emb",
        display_name: "Ailiance Rust/Embedded",
        description: "Devstral-Small-2-24B tuned for Rust and embedded (not an embeddings model).",
        context_window: 32_768,
        family: Family::Coder,
        priority: 7,
    },
    // --- General / flagship ---
    AilianceSpec {
        slug: "ailiance",
        display_name: "Ailiance (auto-router)",
        description: "Server-side auto-router to the best available model.",
        context_window: 262_144,
        family: Family::General,
        priority: 10,
    },
    AilianceSpec {
        slug: "ailiance-flagship",
        display_name: "Ailiance Flagship",
        description: "Qwen3-235B-A22B-Instruct-2507 (MLX 4bit).",
        context_window: 262_144,
        family: Family::General,
        priority: 11,
    },
    AilianceSpec {
        slug: "ailiance-qwen-235b",
        display_name: "Ailiance Qwen 235B",
        description: "Qwen3-235B-A22B-Instruct-2507 (MLX 4bit).",
        context_window: 262_144,
        family: Family::General,
        priority: 12,
    },
    AilianceSpec {
        slug: "ailiance-qwen36",
        display_name: "Ailiance Qwen3.6",
        description: "Qwen3.6-35B-A3B (MLX BF16).",
        context_window: 262_144,
        family: Family::General,
        priority: 13,
    },
    AilianceSpec {
        slug: "ailiance-qwen36-27b",
        display_name: "Ailiance Qwen3.6 27B",
        description: "Qwen3.6-27B (MLX BF16).",
        context_window: 32_768,
        family: Family::General,
        priority: 14,
    },
    AilianceSpec {
        slug: "ailiance-mistral",
        display_name: "Ailiance Mistral",
        description: "Mistral-Medium-3.5-128B (MLX Q8).",
        context_window: 256_000,
        family: Family::General,
        priority: 15,
    },
    AilianceSpec {
        slug: "ailiance-mistral-medium",
        display_name: "Ailiance Mistral Medium",
        description: "Mistral-Medium-3.5-128B (MLX Q8).",
        context_window: 256_000,
        family: Family::General,
        priority: 16,
    },
    AilianceSpec {
        slug: "ailiance-mistral-small",
        display_name: "Ailiance Mistral Small",
        description: "Mistral-Small-3.1-24B-Instruct (MLX 4bit).",
        context_window: 131_072,
        family: Family::General,
        priority: 17,
    },
    AilianceSpec {
        slug: "ailiance-llama",
        display_name: "Ailiance Llama",
        description: "Llama-3.3-70B-Instruct (MLX 4bit).",
        context_window: 131_072,
        family: Family::General,
        priority: 18,
    },
    AilianceSpec {
        slug: "ailiance-granite",
        display_name: "Ailiance Granite",
        description: "Granite-4.1-30B (MLX 4bit).",
        context_window: 131_072,
        family: Family::General,
        priority: 19,
    },
    AilianceSpec {
        slug: "ailiance-eurollm",
        display_name: "Ailiance EuroLLM",
        description: "EuroLLM-22B-Instruct-2512.",
        context_window: 131_072,
        family: Family::General,
        priority: 20,
    },
    AilianceSpec {
        slug: "ailiance-ministral",
        display_name: "Ailiance Ministral",
        description: "Ministral-3-14B-Instruct-2512 (MLX 4bit).",
        context_window: 32_768,
        family: Family::General,
        priority: 21,
    },
    AilianceSpec {
        slug: "ailiance-gemma4-mascarade",
        display_name: "Ailiance Gemma 4",
        description: "Gemma-4-E4B-IT with mascarade LoRA.",
        context_window: 32_768,
        family: Family::General,
        priority: 22,
    },
    // --- Reasoning ---
    AilianceSpec {
        slug: "ailiance-reasoning-r1",
        display_name: "Ailiance Reasoning R1",
        description: "DeepSeek-R1-Distill-Qwen-32B (MLX 4bit).",
        context_window: 131_072,
        family: Family::Reasoning,
        priority: 30,
    },
    AilianceSpec {
        slug: "ailiance-ministral-reasoning",
        display_name: "Ailiance Ministral Reasoning",
        description: "Ministral-3-14B-Reasoning-2512 (MLX 4bit).",
        context_window: 32_768,
        family: Family::Reasoning,
        priority: 31,
    },
    // --- Vision ---
    AilianceSpec {
        slug: "ailiance-pixtral",
        display_name: "Ailiance Pixtral",
        description: "Pixtral-12B vision-language model (MLX 4bit).",
        context_window: 32_768,
        family: Family::Vision,
        priority: 40,
    },
    // --- Domain: electronics/EDA (Qwen3-4B based, 262144) ---
    AilianceSpec {
        slug: "ailiance-kicad",
        display_name: "Ailiance KiCad",
        description: "Qwen3-4B tuned for KiCad DSL.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 50,
    },
    AilianceSpec {
        slug: "ailiance-spice",
        display_name: "Ailiance SPICE",
        description: "Qwen3-4B tuned for SPICE simulation.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 51,
    },
    AilianceSpec {
        slug: "ailiance-stm32",
        display_name: "Ailiance STM32",
        description: "Qwen3-4B tuned for STM32 embedded.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 52,
    },
    AilianceSpec {
        slug: "ailiance-emc",
        display_name: "Ailiance EMC",
        description: "Qwen3-4B tuned for EMC/DSP/power.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 53,
    },
    AilianceSpec {
        slug: "ailiance-dsp",
        display_name: "Ailiance DSP",
        description: "Qwen3-4B tuned for DSP.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 54,
    },
    AilianceSpec {
        slug: "ailiance-power",
        display_name: "Ailiance Power",
        description: "Qwen3-4B tuned for power electronics.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 55,
    },
    AilianceSpec {
        slug: "ailiance-iot",
        display_name: "Ailiance IoT",
        description: "Qwen3-4B tuned for IoT.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 56,
    },
    AilianceSpec {
        slug: "ailiance-embedded",
        display_name: "Ailiance Embedded",
        description: "Qwen3-4B tuned for embedded systems.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 57,
    },
    AilianceSpec {
        slug: "ailiance-freecad",
        display_name: "Ailiance FreeCAD",
        description: "Qwen3-4B tuned for FreeCAD.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 58,
    },
    AilianceSpec {
        slug: "ailiance-platformio",
        display_name: "Ailiance PlatformIO",
        description: "Qwen3-4B tuned for PlatformIO.",
        context_window: 262_144,
        family: Family::DomainEda,
        priority: 59,
    },
    AilianceSpec {
        slug: "ailiance-components-review",
        display_name: "Ailiance Components Review",
        description: "Qwen3-4B for electronic components review.",
        context_window: 32_768,
        family: Family::DomainEda,
        priority: 60,
    },
    // --- Domain: Apertus-70B based (32768) ---
    AilianceSpec {
        slug: "ailiance-apertus-electronics-hw",
        display_name: "Ailiance Apertus Electronics HW",
        description: "Apertus-70B tuned for electronics hardware.",
        context_window: 32_768,
        family: Family::DomainApertus,
        priority: 70,
    },
    AilianceSpec {
        slug: "ailiance-apertus-embedded",
        display_name: "Ailiance Apertus Embedded",
        description: "Apertus-70B tuned for embedded.",
        context_window: 32_768,
        family: Family::DomainApertus,
        priority: 71,
    },
    AilianceSpec {
        slug: "ailiance-apertus-emc-dsp-power",
        display_name: "Ailiance Apertus EMC/DSP/Power",
        description: "Apertus-70B tuned for EMC/DSP/power.",
        context_window: 32_768,
        family: Family::DomainApertus,
        priority: 72,
    },
    AilianceSpec {
        slug: "ailiance-apertus-math",
        display_name: "Ailiance Apertus Math",
        description: "Apertus-70B tuned for mathematics.",
        context_window: 32_768,
        family: Family::DomainApertus,
        priority: 73,
    },
    AilianceSpec {
        slug: "ailiance-apertus-security-fenrir",
        display_name: "Ailiance Apertus Security (Fenrir)",
        description: "Apertus-70B tuned for security.",
        context_window: 32_768,
        family: Family::DomainApertus,
        priority: 74,
    },
    AilianceSpec {
        slug: "ailiance-apertus-spice-sim",
        display_name: "Ailiance Apertus SPICE Sim",
        description: "Apertus-70B tuned for SPICE simulation.",
        context_window: 32_768,
        family: Family::DomainApertus,
        priority: 75,
    },
    // --- Local models (served directly by a local vllm-mlx, NOT gateway aliases) ---
    AilianceSpec {
        slug: "ornith-1.0-35b",
        display_name: "Ornith 1.0 35B",
        description: "Ornith-1.0-35B — Qwen3.5-MoE 8bit, multimodal + reasoning (local vllm-mlx).",
        context_window: 262_144,
        family: Family::Vision,
        priority: 0,
    },
];

/// Builds a full [`ModelInfo`] from a compact [`AilianceSpec`].
fn build(spec: &AilianceSpec) -> ModelInfo {
    ModelInfo {
        slug: spec.slug.to_string(),
        display_name: spec.display_name.to_string(),
        description: Some(spec.description.to_string()),
        default_reasoning_level: spec.family.default_reasoning_level(),
        supported_reasoning_levels: spec.family.reasoning_levels(),
        shell_type: ConfigShellToolType::ShellCommand,
        visibility: ModelVisibility::List,
        supported_in_api: true,
        priority: spec.priority,
        additional_speed_tiers: Vec::new(),
        service_tiers: Vec::new(),
        default_service_tier: None,
        availability_nux: None,
        upgrade: None,
        base_instructions: BASE_INSTRUCTIONS.to_string(),
        model_messages: None,
        supports_reasoning_summaries: false,
        default_reasoning_summary: ReasoningSummary::Auto,
        support_verbosity: false,
        default_verbosity: None,
        // The gateway's Responses adapter rejects freeform (`type: "custom"`)
        // tools, so no model advertises one; patches go through the shell tool.
        apply_patch_tool_type: None,
        web_search_tool_type: WebSearchToolType::Text,
        truncation_policy: TruncationPolicyConfig::tokens(10_000),
        supports_parallel_tool_calls: true,
        supports_image_detail_original: false,
        context_window: Some(spec.context_window),
        max_context_window: Some(spec.context_window),
        auto_compact_token_limit: None,
        effective_context_window_percent: 95,
        experimental_supported_tools: Vec::new(),
        input_modalities: spec.family.input_modalities(),
        used_fallback_model_metadata: false,
        supports_search_tool: false,
        auto_review_model_override: None,
        tool_mode: None,
        // The gateway rejects the multi-agent `namespace` tool (it errors the
        // stream), so collaboration tooling is disabled for all gateway models.
        multi_agent_version: Some(MultiAgentVersion::Disabled),
    }
}

/// Returns the built-in Ailiance catalog as [`ModelInfo`] entries.
pub(crate) fn ailiance_models() -> Vec<ModelInfo> {
    AILIANCE_MODELS.iter().map(build).collect()
}

#[cfg(test)]
#[path = "ailiance_models_tests.rs"]
mod tests;
