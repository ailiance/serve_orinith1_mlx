# `coder-execpolicy`

> Crate `lib` — dossier `coder-rs/execpolicy`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (11)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/amend.rs` | — | `enum AmendError`, `fn blocking_append_allow_prefix_rule`, `fn blocking_append_network_rule` |
| `src/decision.rs` | — | `enum Decision`, `fn parse` |
| `src/error.rs` | — | `type Result`, `struct TextPosition`, `struct TextRange`, `struct ErrorLocation`, `enum Error`, `fn with_location`, `fn location` |
| `src/execpolicycheck.rs` | — | `struct ExecPolicyCheckCommand`, `fn run`, `fn format_matches_json`, `fn load_policies` |
| `src/executable_name.rs` | — | — |
| `src/lib.rs` | — | `mod rule`, `use amend`, `use decision`, `use error`, `use execpolicycheck`, `use parser`, `use policy`, `use rule` |
| `src/main.rs` | — | — |
| `src/parser.rs` | — | `struct PolicyParser`, `fn new`, `fn parse`, `fn build` |
| `src/policy.rs` | — | `struct MatchOptions`, `struct Policy`, `fn new`, `fn from_parts`, `fn empty`, `fn rules`, `fn network_rules`, `fn host_executables`, `fn get_allowed_prefixes`, `fn add_prefix_rule`, `fn add_network_rule`, `fn set_host_executable_paths`, `fn merge_overlay`, `fn compiled_network_domains`, `fn check`, `fn check_with_options`, `fn check_multiple`, `fn check_multiple_with_options`, `fn matches_for_command`, `fn matches_for_command_with_options`, `struct Evaluation`, `fn is_match` |
| `src/rule.rs` | — | `enum PatternToken`, `fn alternatives`, `struct PrefixPattern`, `fn matches_prefix`, `enum RuleMatch`, `fn decision`, `fn with_resolved_program`, `struct PrefixRule`, `enum NetworkRuleProtocol`, `fn parse`, `fn as_policy_string`, `struct NetworkRule`, `trait Rule`, `type RuleRef` |
| `tests/basic.rs` | _tests_ | — |
