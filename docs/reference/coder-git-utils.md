# `coder-git-utils`

> Crate `lib` — dossier `coder-rs/git-utils`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (8)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/apply.rs` | Helpers for applying unified diffs using the system `git` binary. The entry point is [`apply_git_patch`], which writes a diff to a temporary file, shells out to `git apply` with the right flags, and then parses the command’s output into structured details. Callers can opt into dry-run mode via [`ApplyGitRequest::preflight`] and inspect the resulting paths to learn what would change before applying for real. | `struct ApplyGitRequest`, `struct ApplyGitResult`, `fn apply_git_patch`, `fn extract_paths_from_patch`, `fn stage_paths`, `fn parse_git_apply_output` |
| `src/baseline.rs` | — | `enum GitBaselineChangeStatus`, `fn label`, `struct GitBaselineChange`, `struct GitBaselineDiff`, `fn has_changes`, `fn reset_git_repository`, `fn ensure_git_baseline_repository`, `fn diff_since_latest_init` |
| `src/branch.rs` | — | `fn merge_base_with_head` |
| `src/errors.rs` | — | `enum GitToolingError` |
| `src/info.rs` | — | `fn get_git_repo_root`, `fn get_git_repo_root_with_fs`, `struct GitInfo`, `struct GitDiffToRemote`, `fn collect_git_info`, `fn get_git_remote_urls`, `fn get_git_remote_urls_assume_git_repo`, `fn get_head_commit_hash`, `fn canonicalize_git_remote_url`, `fn get_has_changes`, `struct CommitLogEntry`, `fn recent_commits`, `fn git_diff_to_remote`, `fn default_branch_name`, `fn resolve_root_git_project_for_trust`, `fn local_git_branches`, `fn current_branch_name` |
| `src/lib.rs` | — | `use apply`, `use baseline`, `use branch`, `use coder_protocol`, `use errors`, `use info`, `use platform` |
| `src/operations.rs` | — | — |
| `src/platform.rs` | — | `fn create_symlink` |
