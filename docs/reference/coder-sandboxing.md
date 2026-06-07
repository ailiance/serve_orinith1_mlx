# `coder-sandboxing`

> Crate `lib` — dossier `coder-rs/sandboxing`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (11)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/bwrap.rs` | — | `fn system_bwrap_warning`, `fn find_system_bwrap_in_path` |
| `src/bwrap_tests.rs` | _tests_ | — |
| `src/landlock.rs` | — | `const AILIANCE_CODER_LINUX_SANDBOX_ARG0`, `fn allow_network_for_proxy`, `fn create_linux_sandbox_command_args_for_permission_profile` |
| `src/landlock_tests.rs` | _tests_ | — |
| `src/lib.rs` | — | `mod landlock`, `mod policy_transforms`, `mod seatbelt`, `use bwrap`, `use manager`, `fn system_bwrap_warning` |
| `src/manager.rs` | — | `enum SandboxType`, `fn as_metric_tag`, `enum SandboxablePreference`, `fn get_platform_sandbox`, `fn with_managed_mitm_ca_readable_root`, `struct SandboxCommand`, `struct SandboxExecRequest`, `struct SandboxTransformRequest`, `enum SandboxTransformError`, `struct SandboxManager`, `fn new`, `fn select_initial`, `fn transform`, `fn compatibility_sandbox_policy_for_permission_profile` |
| `src/manager_tests.rs` | _tests_ | — |
| `src/policy_transforms.rs` | — | `fn normalize_additional_permissions`, `fn merge_permission_profiles`, `fn intersect_permission_profiles`, `fn effective_file_system_sandbox_policy`, `fn effective_network_sandbox_policy`, `fn effective_permission_profile`, `fn should_require_platform_sandbox` |
| `src/policy_transforms_tests.rs` | _tests_ | — |
| `src/seatbelt.rs` | — | `const MACOS_PATH_TO_SEATBELT_EXECUTABLE`, `struct CreateSeatbeltCommandArgsParams`, `fn create_seatbelt_command_args` |
| `src/seatbelt_tests.rs` | _tests_ | — |
