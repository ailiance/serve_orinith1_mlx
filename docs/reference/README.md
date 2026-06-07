# Référence — rôle des crates et fichiers

> Documentation de référence du projet (fork `ailiance_coder`, ex-Codex).
> **Mode Reference** (Diátaxis). Générée par `scripts/gen_reference_docs.py`.
> Pour l'API modèle, voir [model-api.md](model-api.md) ; pour le renommage des
> crates, voir [crate-rename-map.md](crate-rename-map.md) ; pour l'architecture
> d'ensemble, voir [../architecture-analyse.md](../architecture-analyse.md).

**122 crates · 2122 fichiers `.rs` · 7520 interfaces publiques recensées.**

Chaque crate dispose d'une page `docs/reference/<crate>.md` listant, par fichier,
son rôle (doc `//!`) et ses interfaces publiques.

## Pivots (cœur & points d'entrée)

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-api`](coder-api.md) | `coder-api` | 40 | 177 |
| [`coder-app-server-protocol`](coder-app-server-protocol.md) | `app-server-protocol` | 46 | 712 |
| [`coder-cli`](coder-cli.md) | `cli` | 44 | 52 |
| [`coder-client`](coder-client.md) | `coder-client` | 13 | 48 |
| [`coder-core`](coder-core.md) | `core` | 440 | 625 |
| [`coder-core-api`](coder-core-api.md) | `core-api` | 1 | 13 |
| [`coder-core-plugins`](coder-core-plugins.md) | `core-plugins` | 36 | 226 |
| [`coder-core-skills`](coder-core-skills.md) | `core-skills` | 16 | 80 |
| [`coder-exec`](coder-exec.md) | `exec` | 27 | 55 |
| [`coder-exec-server`](coder-exec-server.md) | `exec-server` | 51 | 193 |
| [`coder-protocol`](coder-protocol.md) | `protocol` | 30 | 666 |
| [`coder-tui`](coder-tui.md) | `tui` | 335 | 451 |
| [`coder-utils-cli`](coder-utils-cli.md) | `utils/cli` | 7 | 19 |
| [`core_test_support`](core_test_support.md) | `core/tests/common` | 11 | 254 |

## Serveur d'application & intégrations

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`app_test_support`](app_test_support.md) | `app-server/tests/common` | 9 | 168 |
| [`coder-app-server`](coder-app-server.md) | `app-server` | 154 | 25 |
| [`coder-app-server-client`](coder-app-server-client.md) | `app-server-client` | 2 | 47 |
| [`coder-app-server-daemon`](coder-app-server-daemon.md) | `app-server-daemon` | 11 | 22 |
| [`coder-app-server-test-client`](coder-app-server-test-client.md) | `app-server-test-client` | 2 | 2 |
| [`coder-app-server-transport`](coder-app-server-transport.md) | `app-server-transport` | 20 | 55 |
| [`coder-code-mode`](coder-code-mode.md) | `code-mode` | 10 | 57 |
| [`coder-connectors`](coder-connectors.md) | `connectors` | 6 | 27 |
| [`coder-mcp`](coder-mcp.md) | `coder-mcp` | 13 | 103 |
| [`coder-mcp-server`](coder-mcp-server.md) | `mcp-server` | 15 | 13 |
| [`coder-rmcp-client`](coder-rmcp-client.md) | `rmcp-client` | 23 | 55 |
| [`coder-stdio-to-uds`](coder-stdio-to-uds.md) | `stdio-to-uds` | 3 | 1 |
| [`coder-uds`](coder-uds.md) | `uds` | 2 | 7 |
| [`mcp_test_support`](mcp_test_support.md) | `mcp-server/tests/common` | 4 | 18 |

## Fournisseurs de modèles

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-backend-client`](coder-backend-client.md) | `backend-client` | 3 | 42 |
| [`coder-backend-openapi-models`](coder-backend-openapi-models.md) | `coder-backend-openapi-models` | 20 | 41 |
| [`coder-chatgpt`](coder-chatgpt.md) | `chatgpt` | 10 | 21 |
| [`coder-lmstudio`](coder-lmstudio.md) | `lmstudio` | 2 | 8 |
| [`coder-model-provider`](coder-model-provider.md) | `model-provider` | 9 | 17 |
| [`coder-model-provider-info`](coder-model-provider-info.md) | `model-provider-info` | 2 | 33 |
| [`coder-models-manager`](coder-models-manager.md) | `models-manager` | 12 | 25 |
| [`coder-ollama`](coder-ollama.md) | `ollama` | 5 | 17 |
| [`coder-responses-api-proxy`](coder-responses-api-proxy.md) | `responses-api-proxy` | 4 | 3 |

## Sécurité & exécution sandboxée

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-bwrap`](coder-bwrap.md) | `bwrap` | 2 | 0 |
| [`coder-execpolicy`](coder-execpolicy.md) | `execpolicy` | 11 | 64 |
| [`coder-execpolicy-legacy`](coder-execpolicy-legacy.md) | `execpolicy-legacy` | 26 | 65 |
| [`coder-keyring-store`](coder-keyring-store.md) | `keyring-store` | 1 | 12 |
| [`coder-linux-sandbox`](coder-linux-sandbox.md) | `linux-sandbox` | 16 | 3 |
| [`coder-network-proxy`](coder-network-proxy.md) | `network-proxy` | 17 | 162 |
| [`coder-process-hardening`](coder-process-hardening.md) | `process-hardening` | 1 | 2 |
| [`coder-sandboxing`](coder-sandboxing.md) | `sandboxing` | 11 | 35 |
| [`coder-secrets`](coder-secrets.md) | `secrets` | 3 | 25 |
| [`coder-shell-command`](coder-shell-command.md) | `shell-command` | 11 | 27 |
| [`coder-shell-escalation`](coder-shell-escalation.md) | `shell-escalation` | 10 | 44 |
| [`coder-windows-sandbox`](coder-windows-sandbox.md) | `windows-sandbox-rs` | 52 | 222 |

## État, mémoire & sessions

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-context-fragments`](coder-context-fragments.md) | `context-fragments` | 3 | 9 |
| [`coder-memories-extension`](coder-memories-extension.md) | `ext/memories` | 19 | 19 |
| [`coder-memories-read`](coder-memories-read.md) | `memories/read` | 5 | 10 |
| [`coder-memories-write`](coder-memories-write.md) | `memories/write` | 21 | 28 |
| [`coder-message-history`](coder-message-history.md) | `message-history` | 2 | 6 |
| [`coder-rollout`](coder-rollout.md) | `rollout` | 17 | 93 |
| [`coder-rollout-trace`](coder-rollout-trace.md) | `rollout-trace` | 33 | 136 |
| [`coder-state`](coder-state.md) | `state` | 25 | 189 |
| [`coder-thread-manager-sample`](coder-thread-manager-sample.md) | `thread-manager-sample` | 1 | 0 |
| [`coder-thread-store`](coder-thread-store.md) | `thread-store` | 18 | 71 |

## Agents, skills & extensions

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-agent-graph-store`](coder-agent-graph-store.md) | `agent-graph-store` | 5 | 10 |
| [`coder-agent-identity`](coder-agent-identity.md) | `agent-identity` | 1 | 22 |
| [`coder-collaboration-mode-templates`](coder-collaboration-mode-templates.md) | `collaboration-mode-templates` | 1 | 4 |
| [`coder-extension-api`](coder-extension-api.md) | `ext/extension-api` | 15 | 92 |
| [`coder-feedback`](coder-feedback.md) | `feedback` | 2 | 31 |
| [`coder-goal-extension`](coder-goal-extension.md) | `ext/goal` | 12 | 33 |
| [`coder-guardian`](coder-guardian.md) | `ext/guardian` | 1 | 6 |
| [`coder-hooks`](coder-hooks.md) | `hooks` | 26 | 82 |
| [`coder-image-generation-extension`](coder-image-generation-extension.md) | `ext/image-generation` | 5 | 2 |
| [`coder-plugin`](coder-plugin.md) | `plugin` | 3 | 29 |
| [`coder-prompts`](coder-prompts.md) | `prompts` | 13 | 28 |
| [`coder-skills`](coder-skills.md) | `skills` | 2 | 3 |
| [`coder-skills-extension`](coder-skills-extension.md) | `ext/skills` | 9 | 42 |
| [`coder-web-search-extension`](coder-web-search-extension.md) | `ext/web-search` | 6 | 2 |

## Cloud & tâches distantes

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-aws-auth`](coder-aws-auth.md) | `aws-auth` | 3 | 10 |
| [`coder-cloud-config`](coder-cloud-config.md) | `cloud-config` | 9 | 3 |
| [`coder-cloud-tasks`](coder-cloud-tasks.md) | `cloud-tasks` | 9 | 67 |
| [`coder-cloud-tasks-client`](coder-cloud-tasks-client.md) | `cloud-tasks-client` | 3 | 21 |
| [`coder-cloud-tasks-mock-client`](coder-cloud-tasks-mock-client.md) | `cloud-tasks-mock-client` | 2 | 2 |
| [`coder-external-agent-migration`](coder-external-agent-migration.md) | `external-agent-migration` | 1 | 10 |
| [`coder-external-agent-sessions`](coder-external-agent-sessions.md) | `external-agent-sessions` | 5 | 16 |

## Auth, fichiers & Git

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-apply-patch`](coder-apply-patch.md) | `apply-patch` | 12 | 46 |
| [`coder-file-search`](coder-file-search.md) | `file-search` | 3 | 17 |
| [`coder-file-system`](coder-file-system.md) | `file-system` | 1 | 14 |
| [`coder-file-watcher`](coder-file-watcher.md) | `file-watcher` | 2 | 13 |
| [`coder-git-utils`](coder-git-utils.md) | `git-utils` | 8 | 41 |
| [`coder-login`](coder-login.md) | `login` | 25 | 156 |

## Observabilité & divers

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-analytics`](coder-analytics.md) | `analytics` | 8 | 78 |
| [`coder-features`](coder-features.md) | `features` | 4 | 48 |
| [`coder-install-context`](coder-install-context.md) | `install-context` | 1 | 10 |
| [`coder-otel`](coder-otel.md) | `otel` | 30 | 159 |
| [`coder-realtime-webrtc`](coder-realtime-webrtc.md) | `realtime-webrtc` | 2 | 10 |
| [`coder-response-debug-context`](coder-response-debug-context.md) | `response-debug-context` | 1 | 5 |
| [`coder-terminal-detection`](coder-terminal-detection.md) | `terminal-detection` | 2 | 6 |
| [`coder-v8-poc`](coder-v8-poc.md) | `v8-poc` | 1 | 3 |

## Utilitaires

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-ansi-escape`](coder-ansi-escape.md) | `ansi-escape` | 1 | 2 |
| [`coder-arg0`](coder-arg0.md) | `arg0` | 1 | 6 |
| [`coder-async-utils`](coder-async-utils.md) | `async-utils` | 1 | 2 |
| [`coder-experimental-api-macros`](coder-experimental-api-macros.md) | `coder-experimental-api-macros` | 1 | 1 |
| [`coder-test-binary-support`](coder-test-binary-support.md) | `test-binary-support` | 1 | 4 |
| [`coder-utils-absolute-path`](coder-utils-absolute-path.md) | `utils/absolute-path` | 2 | 23 |
| [`coder-utils-approval-presets`](coder-utils-approval-presets.md) | `utils/approval-presets` | 1 | 3 |
| [`coder-utils-cache`](coder-utils-cache.md) | `utils/cache` | 1 | 12 |
| [`coder-utils-cargo-bin`](coder-utils-cargo-bin.md) | `utils/cargo-bin` | 1 | 7 |
| [`coder-utils-elapsed`](coder-utils-elapsed.md) | `utils/elapsed` | 1 | 1 |
| [`coder-utils-fuzzy-match`](coder-utils-fuzzy-match.md) | `utils/fuzzy-match` | 1 | 1 |
| [`coder-utils-home-dir`](coder-utils-home-dir.md) | `utils/home-dir` | 1 | 1 |
| [`coder-utils-image`](coder-utils-image.md) | `utils/image` | 3 | 10 |
| [`coder-utils-json-to-toml`](coder-utils-json-to-toml.md) | `utils/json-to-toml` | 1 | 1 |
| [`coder-utils-oss`](coder-utils-oss.md) | `utils/oss` | 1 | 2 |
| [`coder-utils-output-truncation`](coder-utils-output-truncation.md) | `utils/output-truncation` | 2 | 7 |
| [`coder-utils-path`](coder-utils-path.md) | `utils/path-utils` | 3 | 8 |
| [`coder-utils-plugins`](coder-utils-plugins.md) | `utils/plugins` | 4 | 11 |
| [`coder-utils-pty`](coder-utils-pty.md) | `utils/pty` | 10 | 66 |
| [`coder-utils-readiness`](coder-utils-readiness.md) | `utils/readiness` | 1 | 5 |
| [`coder-utils-rustls-provider`](coder-utils-rustls-provider.md) | `utils/rustls-provider` | 1 | 1 |
| [`coder-utils-sandbox-summary`](coder-utils-sandbox-summary.md) | `utils/sandbox-summary` | 3 | 5 |
| [`coder-utils-sleep-inhibitor`](coder-utils-sleep-inhibitor.md) | `utils/sleep-inhibitor` | 6 | 16 |
| [`coder-utils-stream-parser`](coder-utils-stream-parser.md) | `utils/stream-parser` | 8 | 34 |
| [`coder-utils-string`](coder-utils-string.md) | `utils/string` | 4 | 12 |
| [`coder-utils-template`](coder-utils-template.md) | `utils/template` | 1 | 7 |

## Autres

| Crate | Dossier | Fichiers | Interfaces |
|---|---|---:|---:|
| [`coder-config`](coder-config.md) | `config` | 54 | 421 |
| [`coder-tools`](coder-tools.md) | `tools` | 31 | 130 |
