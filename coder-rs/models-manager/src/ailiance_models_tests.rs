use super::*;
use crate::ModelsManagerConfig;
use crate::bundled_models_response;
use crate::manager::construct_model_info_from_candidates;
use coder_protocol::openai_models::InputModality;
use coder_protocol::protocol::MultiAgentVersion;
use pretty_assertions::assert_eq;

/// The 41 retained Ailiance gateway aliases and their expected context windows
/// (the 43 published minus the two `502` aliases `ailiance-apertus` and
/// `ailiance-schgen-kicad`). See
/// `docs/plans/exploitation-modeles-gateway-ailiance.md`, Annexe §A.
const EXPECTED: &[(&str, i64)] = &[
    ("ailiance", 262_144),
    ("ailiance-coder", 32_768),
    ("ailiance-coder-next", 32_768),
    ("ailiance-coder-pro", 262_144),
    ("ailiance-qwen-coder", 131_072),
    ("ailiance-devstral-base", 131_072),
    ("ailiance-cpp", 32_768),
    ("ailiance-python", 32_768),
    ("ailiance-rust-emb", 32_768),
    ("ailiance-flagship", 262_144),
    ("ailiance-qwen-235b", 262_144),
    ("ailiance-qwen36", 262_144),
    ("ailiance-qwen36-27b", 32_768),
    ("ailiance-mistral", 256_000),
    ("ailiance-mistral-medium", 256_000),
    ("ailiance-mistral-small", 131_072),
    ("ailiance-llama", 131_072),
    ("ailiance-granite", 131_072),
    ("ailiance-eurollm", 131_072),
    ("ailiance-ministral", 32_768),
    ("ailiance-gemma4-mascarade", 32_768),
    ("ailiance-reasoning-r1", 131_072),
    ("ailiance-ministral-reasoning", 32_768),
    ("ailiance-pixtral", 32_768),
    ("ailiance-kicad", 262_144),
    ("ailiance-spice", 262_144),
    ("ailiance-stm32", 262_144),
    ("ailiance-emc", 262_144),
    ("ailiance-dsp", 262_144),
    ("ailiance-power", 262_144),
    ("ailiance-iot", 262_144),
    ("ailiance-embedded", 262_144),
    ("ailiance-freecad", 262_144),
    ("ailiance-platformio", 262_144),
    ("ailiance-components-review", 32_768),
    ("ailiance-apertus-electronics-hw", 32_768),
    ("ailiance-apertus-embedded", 32_768),
    ("ailiance-apertus-emc-dsp-power", 32_768),
    ("ailiance-apertus-math", 32_768),
    ("ailiance-apertus-security-fenrir", 32_768),
    ("ailiance-apertus-spice-sim", 32_768),
];

/// Local models served directly by a local `vllm-mlx` (not gateway aliases).
const LOCAL: &[(&str, i64)] = &[("ornith-1.0-35b", 262_144)];

#[test]
fn every_ailiance_alias_resolves_without_fallback() {
    let catalog = bundled_models_response()
        .expect("bundled catalog parses")
        .models;
    let cfg = ModelsManagerConfig::default();
    for (slug, expected_ctx) in EXPECTED.iter().chain(LOCAL) {
        let info = construct_model_info_from_candidates(slug, &catalog, &cfg);
        assert!(
            !info.used_fallback_model_metadata,
            "{slug} fell back to generic metadata"
        );
        assert_eq!(
            info.context_window,
            Some(*expected_ctx),
            "wrong context window for {slug}"
        );
    }
}

#[test]
fn catalog_covers_41_aliases_and_excludes_502s() {
    let models = ailiance_models();
    assert_eq!(
        models.len(),
        EXPECTED.len() + LOCAL.len(),
        "the catalog must list exactly the 41 retained aliases plus the local models"
    );
    let slugs: Vec<&str> = models.iter().map(|m| m.slug.as_str()).collect();
    assert!(
        !slugs.contains(&"ailiance-apertus"),
        "ailiance-apertus (502) must be excluded"
    );
    assert!(
        !slugs.contains(&"ailiance-schgen-kicad"),
        "ailiance-schgen-kicad (502) must be excluded"
    );
}

#[test]
fn no_model_advertises_freeform_apply_patch() {
    // The gateway's Responses adapter rejects `type: "custom"` (freeform) tools:
    // it emits `response.created` then closes the stream without `response.completed`.
    // So no Ailiance model may set `apply_patch_tool_type` (which would emit the
    // freeform apply_patch tool); patches are applied via the shell tool instead.
    for model in ailiance_models() {
        assert!(
            model.apply_patch_tool_type.is_none(),
            "{} must not advertise a freeform apply_patch tool (gateway rejects custom tools)",
            model.slug
        );
    }
}

#[test]
fn no_model_enables_multi_agent() {
    // The gateway rejects the multi-agent `namespace` tool (it errors the stream),
    // so every model must disable multi-agent collaboration tooling.
    for model in ailiance_models() {
        assert_eq!(
            model.multi_agent_version,
            Some(MultiAgentVersion::Disabled),
            "{} must disable multi-agent (gateway rejects the namespace tool)",
            model.slug
        );
    }
}

#[test]
fn reasoning_and_vision_families_carry_capabilities() {
    let models = ailiance_models();

    let r1 = models
        .iter()
        .find(|m| m.slug == "ailiance-reasoning-r1")
        .expect("reasoning-r1 present");
    assert!(
        !r1.supported_reasoning_levels.is_empty(),
        "reasoning models must expose reasoning levels"
    );

    let pixtral = models
        .iter()
        .find(|m| m.slug == "ailiance-pixtral")
        .expect("pixtral present");
    assert!(
        pixtral.input_modalities.contains(&InputModality::Image),
        "vision models must accept image input"
    );

    let coder = models
        .iter()
        .find(|m| m.slug == "ailiance-coder-next")
        .expect("coder-next present");
    assert!(
        coder.supported_reasoning_levels.is_empty(),
        "plain coder models must not advertise reasoning levels"
    );
}
