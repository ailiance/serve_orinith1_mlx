# `coder-linux-sandbox`

> Crate `lib` — dossier `coder-rs/linux-sandbox`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Linux sandbox helper entry point. On Linux, `coder-linux-sandbox` applies: - in-process restrictions (`no_new_privs` + seccomp), and - bubblewrap for filesystem isolation.

## Fichiers (16)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `build.rs` | — | — |
| `src/bazel_bwrap.rs` | — | — |
| `src/bundled_bwrap.rs` | — | — |
| `src/bwrap.rs` | Bubblewrap-based filesystem sandboxing for Linux. This module mirrors the semantics used by the macOS Seatbelt sandbox: - the filesystem is read-only by default, - explicit writable roots are layered on top, and - sensitive subpaths such as `.git`, `.agents`, and `.coder` remain   read-only even when their parent root is writable. The overall Linux sandbox is composed of: - seccomp + `PR_SET_NO_NEW_PRIVS` applied in-process, and - bubblewrap used to construct the filesystem view before exec. | — |
| `src/exec_util.rs` | — | — |
| `src/landlock.rs` | In-process Linux sandbox primitives: `no_new_privs` and seccomp. Filesystem restrictions are enforced by bubblewrap in `linux_run_main`. Landlock helpers remain available here as legacy/backup utilities. | — |
| `src/launcher.rs` | — | — |
| `src/lib.rs` | Linux sandbox helper entry point. On Linux, `coder-linux-sandbox` applies: - in-process restrictions (`no_new_privs` + seccomp), and - bubblewrap for filesystem isolation. | `fn run_main` |
| `src/linux_run_main.rs` | — | `struct LandlockCommand`, `fn run_main` |
| `src/linux_run_main_tests.rs` | _tests_ | — |
| `src/main.rs` | — | — |
| `src/proxy_routing.rs` | — | — |
| `tests/all.rs` | _tests_ | — |
| `tests/suite/landlock.rs` | _tests_ | — |
| `tests/suite/managed_proxy.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
