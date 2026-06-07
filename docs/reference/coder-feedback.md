# `coder-feedback`

> Crate `lib` — dossier `coder-rs/feedback`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (2)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/feedback_diagnostics.rs` | — | `const FEEDBACK_DIAGNOSTICS_ATTACHMENT_FILENAME`, `struct FeedbackDiagnostics`, `struct FeedbackDiagnostic`, `fn new`, `fn collect_from_env`, `fn is_empty`, `fn diagnostics`, `fn attachment_text` |
| `src/lib.rs` | — | `use feedback_diagnostics`, `const DOCTOR_REPORT_ATTACHMENT_FILENAME`, `const WINDOWS_SANDBOX_LOG_ATTACHMENT_FILENAME`, `struct FeedbackRequestTags`, `fn emit_feedback_request_tags`, `fn emit_feedback_request_tags_with_auth_env`, `struct CoderFeedback`, `fn new`, `fn make_writer`, `fn logger_layer`, `fn metadata_layer`, `fn snapshot`, `struct FeedbackMakeWriter`, `struct FeedbackWriter`, `struct FeedbackSnapshot`, `struct FeedbackAttachmentPath`, `struct FeedbackAttachment`, `struct FeedbackUploadOptions`, `fn feedback_diagnostics`, `fn with_feedback_diagnostics`, `fn feedback_diagnostics_attachment_text`, `fn save_to_temp_file`, `fn upload_feedback` |
