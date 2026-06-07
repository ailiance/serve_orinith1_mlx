# Table de correspondance des crates — rename `codex` → `coder`

> Livrable Phase 3 du plan [fork-ailiance-coder](../plans/fork-ailiance-coder.md).
> Généré à partir des membres du workspace `codex-rs/Cargo.toml`.
> Règle : remplacement du jeton `codex` par `coder` dans les noms de packages et de dossiers.

## Renommage du dossier racine

| Ancien | Nouveau |
|---|---|
| `codex-rs/` | `coder-rs/` |

## Crates (nom de package)

| Ancien nom | Nouveau nom | Dossier | Renommage dossier |
|---|---|---|---|
| `codex-agent-graph-store` | `coder-agent-graph-store` | `agent-graph-store` | (inchangé) |
| `codex-agent-identity` | `coder-agent-identity` | `agent-identity` | (inchangé) |
| `codex-analytics` | `coder-analytics` | `analytics` | (inchangé) |
| `codex-ansi-escape` | `coder-ansi-escape` | `ansi-escape` | (inchangé) |
| `codex-apply-patch` | `coder-apply-patch` | `apply-patch` | (inchangé) |
| `codex-app-server` | `coder-app-server` | `app-server` | (inchangé) |
| `codex-app-server-client` | `coder-app-server-client` | `app-server-client` | (inchangé) |
| `codex-app-server-daemon` | `coder-app-server-daemon` | `app-server-daemon` | (inchangé) |
| `codex-app-server-protocol` | `coder-app-server-protocol` | `app-server-protocol` | (inchangé) |
| `codex-app-server-test-client` | `coder-app-server-test-client` | `app-server-test-client` | (inchangé) |
| `app_test_support` | `app_test_support` | `app-server/tests/common` | (inchangé) |
| `codex-app-server-transport` | `coder-app-server-transport` | `app-server-transport` | (inchangé) |
| `codex-arg0` | `coder-arg0` | `arg0` | (inchangé) |
| `codex-async-utils` | `coder-async-utils` | `async-utils` | (inchangé) |
| `codex-aws-auth` | `coder-aws-auth` | `aws-auth` | (inchangé) |
| `codex-backend-client` | `coder-backend-client` | `backend-client` | (inchangé) |
| `codex-bwrap` | `coder-bwrap` | `bwrap` | (inchangé) |
| `codex-chatgpt` | `coder-chatgpt` | `chatgpt` | (inchangé) |
| `codex-cli` | `coder-cli` | `cli` | (inchangé) |
| `codex-cloud-config` | `coder-cloud-config` | `cloud-config` | (inchangé) |
| `codex-cloud-tasks` | `coder-cloud-tasks` | `cloud-tasks` | (inchangé) |
| `codex-cloud-tasks-client` | `coder-cloud-tasks-client` | `cloud-tasks-client` | (inchangé) |
| `codex-cloud-tasks-mock-client` | `coder-cloud-tasks-mock-client` | `cloud-tasks-mock-client` | (inchangé) |
| `codex-code-mode` | `coder-code-mode` | `code-mode` | (inchangé) |
| `codex-api` | `coder-api` | `codex-api` | `codex-api` → `coder-api` |
| `codex-backend-openapi-models` | `coder-backend-openapi-models` | `codex-backend-openapi-models` | `codex-backend-openapi-models` → `coder-backend-openapi-models` |
| `codex-client` | `coder-client` | `codex-client` | `codex-client` → `coder-client` |
| `codex-experimental-api-macros` | `coder-experimental-api-macros` | `codex-experimental-api-macros` | `codex-experimental-api-macros` → `coder-experimental-api-macros` |
| `codex-mcp` | `coder-mcp` | `codex-mcp` | `codex-mcp` → `coder-mcp` |
| `codex-collaboration-mode-templates` | `coder-collaboration-mode-templates` | `collaboration-mode-templates` | (inchangé) |
| `codex-config` | `coder-config` | `config` | (inchangé) |
| `codex-connectors` | `coder-connectors` | `connectors` | (inchangé) |
| `codex-context-fragments` | `coder-context-fragments` | `context-fragments` | (inchangé) |
| `codex-core-api` | `coder-core-api` | `core-api` | (inchangé) |
| `codex-core` | `coder-core` | `core` | (inchangé) |
| `codex-core-plugins` | `coder-core-plugins` | `core-plugins` | (inchangé) |
| `codex-core-skills` | `coder-core-skills` | `core-skills` | (inchangé) |
| `core_test_support` | `core_test_support` | `core/tests/common` | (inchangé) |
| `codex-exec` | `coder-exec` | `exec` | (inchangé) |
| `codex-execpolicy` | `coder-execpolicy` | `execpolicy` | (inchangé) |
| `codex-execpolicy-legacy` | `coder-execpolicy-legacy` | `execpolicy-legacy` | (inchangé) |
| `codex-exec-server` | `coder-exec-server` | `exec-server` | (inchangé) |
| `codex-external-agent-migration` | `coder-external-agent-migration` | `external-agent-migration` | (inchangé) |
| `codex-external-agent-sessions` | `coder-external-agent-sessions` | `external-agent-sessions` | (inchangé) |
| `codex-extension-api` | `coder-extension-api` | `ext/extension-api` | (inchangé) |
| `codex-goal-extension` | `coder-goal-extension` | `ext/goal` | (inchangé) |
| `codex-guardian` | `coder-guardian` | `ext/guardian` | (inchangé) |
| `codex-image-generation-extension` | `coder-image-generation-extension` | `ext/image-generation` | (inchangé) |
| `codex-memories-extension` | `coder-memories-extension` | `ext/memories` | (inchangé) |
| `codex-skills-extension` | `coder-skills-extension` | `ext/skills` | (inchangé) |
| `codex-web-search-extension` | `coder-web-search-extension` | `ext/web-search` | (inchangé) |
| `codex-features` | `coder-features` | `features` | (inchangé) |
| `codex-feedback` | `coder-feedback` | `feedback` | (inchangé) |
| `codex-file-search` | `coder-file-search` | `file-search` | (inchangé) |
| `codex-file-system` | `coder-file-system` | `file-system` | (inchangé) |
| `codex-file-watcher` | `coder-file-watcher` | `file-watcher` | (inchangé) |
| `codex-git-utils` | `coder-git-utils` | `git-utils` | (inchangé) |
| `codex-hooks` | `coder-hooks` | `hooks` | (inchangé) |
| `codex-install-context` | `coder-install-context` | `install-context` | (inchangé) |
| `codex-keyring-store` | `coder-keyring-store` | `keyring-store` | (inchangé) |
| `codex-linux-sandbox` | `coder-linux-sandbox` | `linux-sandbox` | (inchangé) |
| `codex-lmstudio` | `coder-lmstudio` | `lmstudio` | (inchangé) |
| `codex-login` | `coder-login` | `login` | (inchangé) |
| `codex-mcp-server` | `coder-mcp-server` | `mcp-server` | (inchangé) |
| `mcp_test_support` | `mcp_test_support` | `mcp-server/tests/common` | (inchangé) |
| `codex-memories-read` | `coder-memories-read` | `memories/read` | (inchangé) |
| `codex-memories-write` | `coder-memories-write` | `memories/write` | (inchangé) |
| `codex-message-history` | `coder-message-history` | `message-history` | (inchangé) |
| `codex-model-provider` | `coder-model-provider` | `model-provider` | (inchangé) |
| `codex-model-provider-info` | `coder-model-provider-info` | `model-provider-info` | (inchangé) |
| `codex-models-manager` | `coder-models-manager` | `models-manager` | (inchangé) |
| `codex-network-proxy` | `coder-network-proxy` | `network-proxy` | (inchangé) |
| `codex-ollama` | `coder-ollama` | `ollama` | (inchangé) |
| `codex-otel` | `coder-otel` | `otel` | (inchangé) |
| `codex-plugin` | `coder-plugin` | `plugin` | (inchangé) |
| `codex-process-hardening` | `coder-process-hardening` | `process-hardening` | (inchangé) |
| `codex-prompts` | `coder-prompts` | `prompts` | (inchangé) |
| `codex-protocol` | `coder-protocol` | `protocol` | (inchangé) |
| `codex-realtime-webrtc` | `coder-realtime-webrtc` | `realtime-webrtc` | (inchangé) |
| `codex-response-debug-context` | `coder-response-debug-context` | `response-debug-context` | (inchangé) |
| `codex-responses-api-proxy` | `coder-responses-api-proxy` | `responses-api-proxy` | (inchangé) |
| `codex-rmcp-client` | `coder-rmcp-client` | `rmcp-client` | (inchangé) |
| `codex-rollout` | `coder-rollout` | `rollout` | (inchangé) |
| `codex-rollout-trace` | `coder-rollout-trace` | `rollout-trace` | (inchangé) |
| `codex-sandboxing` | `coder-sandboxing` | `sandboxing` | (inchangé) |
| `codex-secrets` | `coder-secrets` | `secrets` | (inchangé) |
| `codex-shell-command` | `coder-shell-command` | `shell-command` | (inchangé) |
| `codex-shell-escalation` | `coder-shell-escalation` | `shell-escalation` | (inchangé) |
| `codex-skills` | `coder-skills` | `skills` | (inchangé) |
| `codex-state` | `coder-state` | `state` | (inchangé) |
| `codex-stdio-to-uds` | `coder-stdio-to-uds` | `stdio-to-uds` | (inchangé) |
| `codex-terminal-detection` | `coder-terminal-detection` | `terminal-detection` | (inchangé) |
| `codex-test-binary-support` | `coder-test-binary-support` | `test-binary-support` | (inchangé) |
| `codex-thread-manager-sample` | `coder-thread-manager-sample` | `thread-manager-sample` | (inchangé) |
| `codex-thread-store` | `coder-thread-store` | `thread-store` | (inchangé) |
| `codex-tools` | `coder-tools` | `tools` | (inchangé) |
| `codex-tui` | `coder-tui` | `tui` | (inchangé) |
| `codex-uds` | `coder-uds` | `uds` | (inchangé) |
| `codex-utils-absolute-path` | `coder-utils-absolute-path` | `utils/absolute-path` | (inchangé) |
| `codex-utils-approval-presets` | `coder-utils-approval-presets` | `utils/approval-presets` | (inchangé) |
| `codex-utils-cache` | `coder-utils-cache` | `utils/cache` | (inchangé) |
| `codex-utils-cargo-bin` | `coder-utils-cargo-bin` | `utils/cargo-bin` | (inchangé) |
| `codex-utils-cli` | `coder-utils-cli` | `utils/cli` | (inchangé) |
| `codex-utils-elapsed` | `coder-utils-elapsed` | `utils/elapsed` | (inchangé) |
| `codex-utils-fuzzy-match` | `coder-utils-fuzzy-match` | `utils/fuzzy-match` | (inchangé) |
| `codex-utils-home-dir` | `coder-utils-home-dir` | `utils/home-dir` | (inchangé) |
| `codex-utils-image` | `coder-utils-image` | `utils/image` | (inchangé) |
| `codex-utils-json-to-toml` | `coder-utils-json-to-toml` | `utils/json-to-toml` | (inchangé) |
| `codex-utils-oss` | `coder-utils-oss` | `utils/oss` | (inchangé) |
| `codex-utils-output-truncation` | `coder-utils-output-truncation` | `utils/output-truncation` | (inchangé) |
| `codex-utils-path` | `coder-utils-path` | `utils/path-utils` | (inchangé) |
| `codex-utils-plugins` | `coder-utils-plugins` | `utils/plugins` | (inchangé) |
| `codex-utils-pty` | `coder-utils-pty` | `utils/pty` | (inchangé) |
| `codex-utils-readiness` | `coder-utils-readiness` | `utils/readiness` | (inchangé) |
| `codex-utils-rustls-provider` | `coder-utils-rustls-provider` | `utils/rustls-provider` | (inchangé) |
| `codex-utils-sandbox-summary` | `coder-utils-sandbox-summary` | `utils/sandbox-summary` | (inchangé) |
| `codex-utils-sleep-inhibitor` | `coder-utils-sleep-inhibitor` | `utils/sleep-inhibitor` | (inchangé) |
| `codex-utils-stream-parser` | `coder-utils-stream-parser` | `utils/stream-parser` | (inchangé) |
| `codex-utils-string` | `coder-utils-string` | `utils/string` | (inchangé) |
| `codex-utils-template` | `coder-utils-template` | `utils/template` | (inchangé) |
| `codex-v8-poc` | `coder-v8-poc` | `v8-poc` | (inchangé) |
| `codex-windows-sandbox` | `coder-windows-sandbox` | `windows-sandbox-rs` | (inchangé) |
