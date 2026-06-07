# `coder-execpolicy-legacy`

> Crate `lib` — dossier `coder-rs/execpolicy-legacy`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (26)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `build.rs` | — | — |
| `src/arg_matcher.rs` | — | `enum ArgMatcher`, `fn cardinality`, `fn arg_type`, `enum ArgMatcherCardinality`, `fn is_exact` |
| `src/arg_resolver.rs` | — | `struct PositionalArg`, `fn resolve_observed_args_with_patterns` |
| `src/arg_type.rs` | — | `enum ArgType`, `fn validate`, `fn might_write_file` |
| `src/error.rs` | — | `type Result`, `enum Error` |
| `src/exec_call.rs` | — | `struct ExecCall`, `fn new` |
| `src/execv_checker.rs` | — | `struct ExecvChecker`, `fn new`, `fn r`, `fn check` |
| `src/lib.rs` | — | `use arg_matcher`, `use arg_resolver`, `use arg_type`, `use error`, `use exec_call`, `use execv_checker`, `use opt`, `use policy`, `use policy_parser`, `use program`, `use sed_command`, `use valid_exec`, `fn get_default_policy` |
| `src/main.rs` | — | `struct Args`, `enum Command`, `struct ExecArg`, `enum Output` |
| `src/opt.rs` | — | `struct Opt`, `enum OptMeta`, `fn new`, `fn name` |
| `src/policy.rs` | — | `struct Policy`, `fn new`, `fn check`, `fn check_each_good_list_individually`, `fn check_each_bad_list_individually` |
| `src/policy_parser.rs` | — | `struct PolicyParser`, `fn new`, `fn parse`, `struct ForbiddenProgramRegex` |
| `src/program.rs` | — | `struct ProgramSpec`, `fn new`, `enum MatchedExec`, `enum Forbidden`, `fn check`, `fn verify_should_match_list`, `fn verify_should_not_match_list`, `struct PositiveExampleFailedCheck`, `struct NegativeExamplePassedCheck` |
| `src/sed_command.rs` | — | `fn parse_sed_command` |
| `src/valid_exec.rs` | — | `struct ValidExec`, `fn new`, `fn might_write_files`, `struct MatchedArg`, `struct MatchedOpt`, `fn name`, `struct MatchedFlag` |
| `tests/all.rs` | _tests_ | — |
| `tests/suite/bad.rs` | _tests_ | — |
| `tests/suite/cp.rs` | _tests_ | — |
| `tests/suite/good.rs` | _tests_ | — |
| `tests/suite/head.rs` | _tests_ | — |
| `tests/suite/literal.rs` | _tests_ | — |
| `tests/suite/ls.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
| `tests/suite/parse_sed_command.rs` | _tests_ | — |
| `tests/suite/pwd.rs` | _tests_ | — |
| `tests/suite/sed.rs` | _tests_ | — |
