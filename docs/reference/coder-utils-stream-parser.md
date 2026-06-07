# `coder-utils-stream-parser`

> Crate `lib` — dossier `coder-rs/utils/stream-parser`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (8)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/assistant_text.rs` | — | `struct AssistantTextChunk`, `fn is_empty`, `struct AssistantTextStreamParser`, `fn new`, `fn push_str`, `fn finish` |
| `src/citation.rs` | — | `struct CitationStreamParser`, `fn new`, `fn strip_citations` |
| `src/inline_hidden_tag.rs` | — | `struct ExtractedInlineTag`, `struct InlineTagSpec`, `struct InlineHiddenTagParser`, `fn new` |
| `src/lib.rs` | — | `use assistant_text`, `use citation`, `use inline_hidden_tag`, `use proposed_plan`, `use stream_text`, `use utf8_stream` |
| `src/proposed_plan.rs` | — | `enum ProposedPlanSegment`, `struct ProposedPlanParser`, `fn new`, `fn strip_proposed_plan_blocks`, `fn extract_proposed_plan_text` |
| `src/stream_text.rs` | — | `struct StreamTextChunk`, `fn is_empty`, `trait StreamTextParser` |
| `src/tagged_line_parser.rs` | Line-based tag block parsing for streamed text. The parser buffers each line until it can disprove that the line is a tag, which is required for tags that must appear alone on a line. | — |
| `src/utf8_stream.rs` | — | `enum Utf8StreamParserError`, `struct Utf8StreamParser`, `fn new`, `fn push_bytes`, `fn finish`, `fn into_inner`, `fn into_inner_lossy` |
