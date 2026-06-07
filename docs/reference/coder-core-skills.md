# `coder-core-skills`

> Crate `lib` — dossier `coder-rs/core-skills`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (16)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/config_rules.rs` | — | `enum SkillConfigRuleSelector`, `struct SkillConfigRule`, `struct SkillConfigRules`, `fn skill_config_rules_from_stack`, `fn resolve_disabled_skill_paths` |
| `src/injection.rs` | — | `struct SkillInjections`, `struct SkillInjection`, `fn build_skill_injections`, `fn collect_explicit_skill_mentions`, `struct ToolMentions`, `fn plain_names`, `fn paths`, `enum ToolMentionKind`, `fn tool_kind_for_path`, `fn app_id_from_path`, `fn plugin_config_name_from_path`, `fn extract_tool_mentions`, `fn extract_tool_mentions_with_sigil` |
| `src/injection_tests.rs` | _tests_ | — |
| `src/invocation_utils.rs` | — | `fn detect_implicit_skill_invocation_for_command` |
| `src/invocation_utils_tests.rs` | _tests_ | — |
| `src/lib.rs` | — | `mod config_rules`, `mod injection`, `mod loader`, `mod manager`, `mod model`, `mod remote`, `mod render`, `mod system`, `use invocation_utils`, `use manager`, `use mention_counts`, `use model`, `use render`, `use skill_instructions` |
| `src/loader.rs` | — | `struct SkillRoot`, `fn load_skills_from_roots` |
| `src/loader_tests.rs` | _tests_ | — |
| `src/manager.rs` | — | `struct SkillsLoadInput`, `fn new`, `struct SkillsManager`, `fn new_with_restriction_product`, `fn set_extra_roots`, `fn skills_for_config`, `fn skill_roots_for_config`, `fn skills_for_cwd`, `fn clear_cache`, `fn bundled_skills_enabled_from_stack` |
| `src/manager_tests.rs` | _tests_ | — |
| `src/mention_counts.rs` | — | `fn build_skill_name_counts` |
| `src/model.rs` | — | `struct SkillMetadata`, `fn matches_product_restriction_for_product`, `struct SkillPolicy`, `struct SkillInterface`, `struct SkillDependencies`, `struct SkillToolDependency`, `struct SkillError`, `struct SkillLoadOutcome`, `fn is_skill_enabled`, `fn is_skill_allowed_for_implicit_invocation`, `fn allowed_skills_for_implicit_invocation`, `fn skills_with_enabled`, `fn filter_skill_load_outcome_for_product` |
| `src/remote.rs` | — | `enum RemoteSkillScope`, `enum RemoteSkillProductSurface`, `struct RemoteSkillSummary`, `struct RemoteSkillDownloadResult`, `fn list_remote_skills`, `fn export_remote_skill` |
| `src/render.rs` | — | `const SKILL_DESCRIPTION_TRUNCATED_WARNING`, `const SKILL_DESCRIPTION_TRUNCATED_WARNING_WITH_PERCENT`, `const SKILL_DESCRIPTIONS_REMOVED_WARNING_PREFIX`, `const SKILLS_INTRO_WITH_ABSOLUTE_PATHS`, `const SKILLS_INTRO_WITH_ALIASES`, `const SKILLS_HOW_TO_USE_WITH_ABSOLUTE_PATHS`, `const SKILLS_HOW_TO_USE_WITH_ALIASES`, `fn render_available_skills_body`, `enum SkillMetadataBudget`, `struct SkillRenderReport`, `enum SkillRenderSideEffects`, `struct AvailableSkills`, `fn default_skill_metadata_budget`, `fn build_available_skills` |
| `src/skill_instructions.rs` | — | `struct SkillInstructions` |
| `src/system.rs` | — | — |
