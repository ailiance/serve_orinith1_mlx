# `coder-apply-patch`

> Crate `lib` — dossier `coder-rs/apply-patch`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (12)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/invocation.rs` | — | `enum MaybeApplyPatch`, `enum ExtractHeredocError`, `fn maybe_parse_apply_patch`, `fn maybe_parse_apply_patch_verified`, `fn verify_apply_patch_args` |
| `src/lib.rs` | — | `use parser`, `use streaming_parser`, `use invocation`, `use standalone_executable`, `const AILIANCE_CODER_CORE_APPLY_PATCH_ARG1`, `enum ApplyPatchError`, `struct IoError`, `struct ApplyPatchArgs`, `enum ApplyPatchFileChange`, `enum MaybeApplyPatchVerified`, `struct ApplyPatchAction`, `fn is_empty`, `fn changes`, `fn new_add_for_test`, `struct AppliedPatchDelta`, `fn is_exact`, `fn append`, `struct AppliedPatchChange`, `enum AppliedPatchFileChange`, `struct ApplyPatchFailure`, `fn delta`, `fn into_parts`, `fn apply_patch`, `fn apply_hunks`, `struct AffectedPaths` … (+4) |
| `src/main.rs` | — | `fn main` |
| `src/parser.rs` | This module is responsible for parsing & validating a patch into a list of "hunks". (It does not attempt to actually check that the patch can be applied to the filesystem.) The official Lark grammar for the apply-patch format is: start: begin_patch environment_id? hunk+ end_patch begin_patch: "*** Begin Patch" LF environment_id: "*** Environment ID: " filename LF end_patch: "*** End Patch" LF? hunk: add_hunk \| delete_hunk \| update_hunk add_hunk: "*** Add File: " filename LF add_line+ delete_hunk: "*** Delete File: " filename LF update_hunk: "*** Update File: " filename LF change_move? change? filename: /(.+)/ add_line: "+" /(.+)/ LF -> line change_move: "*** Move to: " filename LF change: (change_context \| change_line)+ eof_line? change_context: ("@@" \| "@@ " /(.+)/) LF change_line: ("+" \| "-" \| " ") /(.+)/ LF eof_line: "*** End of File" LF The parser below is a little more lenient than the explicit spec and allows for leading/trailing whitespace around patch markers. | `enum ParseError`, `enum Hunk`, `fn resolve_path`, `fn path`, `struct UpdateFileChunk`, `fn parse_patch` |
| `src/seek_sequence.rs` | — | — |
| `src/standalone_executable.rs` | — | `fn main`, `fn run_main` |
| `src/streaming_parser.rs` | — | `struct StreamingPatchParser`, `fn push_delta`, `fn finish` |
| `tests/all.rs` | _tests_ | — |
| `tests/suite/cli.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
| `tests/suite/scenarios.rs` | _tests_ | — |
| `tests/suite/tool.rs` | _tests_ | — |
