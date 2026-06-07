# `coder-exec`

> Crate `lib` — dossier `coder-rs/exec`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (27)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/cli.rs` | — | `struct Cli`, `fn removed_full_auto_warning`, `struct ExecSharedCliOptions`, `fn into_inner`, `enum Command`, `struct ResumeArgs`, `struct ReviewArgs`, `enum Color` |
| `src/cli_tests.rs` | _tests_ | — |
| `src/event_processor.rs` | — | `enum CoderStatus` |
| `src/event_processor_with_human_output.rs` | — | — |
| `src/event_processor_with_human_output_tests.rs` | _tests_ | — |
| `src/event_processor_with_jsonl_output.rs` | — | `use crate`, `struct EventProcessorWithJsonOutput`, `struct CollectedThreadEvents`, `fn new`, `fn final_message`, `fn map_todo_items`, `fn thread_started_event`, `fn collect_warning`, `fn collect_thread_events` |
| `src/event_processor_with_jsonl_output_tests.rs` | _tests_ | — |
| `src/exec_events.rs` | — | `enum ThreadEvent`, `struct ThreadStartedEvent`, `struct TurnStartedEvent`, `struct TurnCompletedEvent`, `struct TurnFailedEvent`, `struct Usage`, `struct ItemStartedEvent`, `struct ItemCompletedEvent`, `struct ItemUpdatedEvent`, `struct ThreadErrorEvent`, `struct ThreadItem`, `enum ThreadItemDetails`, `struct AgentMessageItem`, `struct ReasoningItem`, `enum CommandExecutionStatus`, `struct CommandExecutionItem`, `struct FileUpdateChange`, `enum PatchApplyStatus`, `struct FileChangeItem`, `enum PatchChangeKind`, `enum McpToolCallStatus`, `enum CollabToolCallStatus`, `enum CollabTool`, `enum CollabAgentStatus`, `struct CollabAgentState` … (+8) |
| `src/lib.rs` | — | `use cli`, `use event_processor_with_jsonl_output`, `use exec_events`, `fn run_main` |
| `src/lib_tests.rs` | _tests_ | — |
| `src/main.rs` | Entry-point for the `coder-exec` binary. When this CLI is invoked normally, it parses the standard `coder-exec` CLI options and launches the non-interactive Coder agent. However, if it is invoked with arg0 as `coder-linux-sandbox`, we instead treat the invocation as a request to run the logic for the standalone `coder-linux-sandbox` executable (i.e., parse any -s args and then run a *sandboxed* command under Landlock + seccomp. This allows us to ship a completely separate set of functionality as part of the `coder-exec` binary. | — |
| `src/main_tests.rs` | _tests_ | — |
| `tests/all.rs` | _tests_ | — |
| `tests/event_processor_with_json_output.rs` | _tests_ | — |
| `tests/suite/add_dir.rs` | _tests_ | — |
| `tests/suite/apply_patch.rs` | _tests_ | — |
| `tests/suite/approval_policy.rs` | _tests_ | — |
| `tests/suite/auth_env.rs` | _tests_ | — |
| `tests/suite/ephemeral.rs` | _tests_ | — |
| `tests/suite/mcp_required_exit.rs` | _tests_ | — |
| `tests/suite/mod.rs` | _tests_ | — |
| `tests/suite/originator.rs` | _tests_ | — |
| `tests/suite/output_schema.rs` | _tests_ | — |
| `tests/suite/prompt_stdin.rs` | _tests_ | — |
| `tests/suite/resume.rs` | _tests_ | — |
| `tests/suite/sandbox.rs` | _tests_ | — |
| `tests/suite/server_error_exit.rs` | _tests_ | — |
