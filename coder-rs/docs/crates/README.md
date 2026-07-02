# Documentation des crates `coder-rs`

Documentation détaillée par crate du workspace `coder-rs`, organisée **par couche
de dépendances** (0 = feuilles sans dépendance interne → 27 = binaires de plus haut
niveau). Chaque crate dispose :

- d'une **doc détaillée** ici (`docs/crates/<crate>.md`) — rôle, position
  architecturale, inventaire complet (pub + privé), 3 diagrammes Mermaid ;
- d'un **README court** à la racine de son dossier (rôle + pointeur).

Gabarit : [`_TEMPLATE.md`](_TEMPLATE.md) · Plan d'ensemble :
[`../../../docs/plans/documentation-crates-coder-rs.md`](../../../docs/plans/documentation-crates-coder-rs.md)

## Avancement

| Vague | Couches | Crates | État |
|-------|---------|--------|------|
| **1 — Fondations** | 0–1 | 38 | ✅ terminée + vérifiée |
| **2 — Socle protocole** | 2–4 | 13 | ✅ terminée + vérifiée |
| **3 — Services intermédiaires** | 5–8 | 17 | ✅ terminée + vérifiée |
| **4 — Plateforme & extensions** | 9–14 | 17 | ✅ terminée + vérifiée |
| **5 — Extensions/serveurs/sandbox** | 15–19 | 21 | ✅ terminée + vérifiée |
| **6 — Sommet & binaires** | 20–27 | 10 | ✅ terminée + vérifiée |

> ✅ **Couverture complète : les 116 crates du workspace sont documentées et vérifiées (couches 0 → 27).**

---

## Couche 0 — Feuilles (aucune dépendance interne)

| Crate | Doc |
|-------|-----|
| coder-ansi-escape | [coder-ansi-escape.md](coder-ansi-escape.md) |
| coder-async-utils | [coder-async-utils.md](coder-async-utils.md) |
| coder-aws-auth | [coder-aws-auth.md](coder-aws-auth.md) |
| coder-backend-openapi-models | [coder-backend-openapi-models.md](coder-backend-openapi-models.md) |
| coder-bwrap | [coder-bwrap.md](coder-bwrap.md) |
| coder-collaboration-mode-templates | [coder-collaboration-mode-templates.md](coder-collaboration-mode-templates.md) |
| coder-execpolicy-legacy | [coder-execpolicy-legacy.md](coder-execpolicy-legacy.md) |
| coder-experimental-api-macros | [coder-experimental-api-macros.md](coder-experimental-api-macros.md) |
| coder-file-search | [coder-file-search.md](coder-file-search.md) |
| coder-file-watcher | [coder-file-watcher.md](coder-file-watcher.md) |
| coder-keyring-store | [coder-keyring-store.md](coder-keyring-store.md) |
| coder-process-hardening | [coder-process-hardening.md](coder-process-hardening.md) |
| coder-realtime-webrtc | [coder-realtime-webrtc.md](coder-realtime-webrtc.md) |
| coder-terminal-detection | [coder-terminal-detection.md](coder-terminal-detection.md) |
| coder-uds | [coder-uds.md](coder-uds.md) |
| coder-utils-absolute-path | [coder-utils-absolute-path.md](coder-utils-absolute-path.md) |
| coder-utils-cache | [coder-utils-cache.md](coder-utils-cache.md) |
| coder-utils-cargo-bin | [coder-utils-cargo-bin.md](coder-utils-cargo-bin.md) |
| coder-utils-elapsed | [coder-utils-elapsed.md](coder-utils-elapsed.md) |
| coder-utils-fuzzy-match | [coder-utils-fuzzy-match.md](coder-utils-fuzzy-match.md) |
| coder-utils-json-to-toml | [coder-utils-json-to-toml.md](coder-utils-json-to-toml.md) |
| coder-utils-pty | [coder-utils-pty.md](coder-utils-pty.md) |
| coder-utils-readiness | [coder-utils-readiness.md](coder-utils-readiness.md) |
| coder-utils-rustls-provider | [coder-utils-rustls-provider.md](coder-utils-rustls-provider.md) |
| coder-utils-sleep-inhibitor | [coder-utils-sleep-inhibitor.md](coder-utils-sleep-inhibitor.md) |
| coder-utils-stream-parser | [coder-utils-stream-parser.md](coder-utils-stream-parser.md) |
| coder-utils-string | [coder-utils-string.md](coder-utils-string.md) |
| coder-utils-template | [coder-utils-template.md](coder-utils-template.md) |
| coder-v8-poc | [coder-v8-poc.md](coder-v8-poc.md) |

## Couche 1

| Crate | Doc |
|-------|-----|
| coder-apply-patch | [coder-apply-patch.md](coder-apply-patch.md) |
| coder-client | [coder-client.md](coder-client.md) |
| coder-execpolicy | [coder-execpolicy.md](coder-execpolicy.md) |
| coder-responses-api-proxy | [coder-responses-api-proxy.md](coder-responses-api-proxy.md) |
| coder-skills | [coder-skills.md](coder-skills.md) |
| coder-stdio-to-uds | [coder-stdio-to-uds.md](coder-stdio-to-uds.md) |
| coder-utils-home-dir | [coder-utils-home-dir.md](coder-utils-home-dir.md) |
| coder-utils-image | [coder-utils-image.md](coder-utils-image.md) |
| coder-utils-path | [coder-utils-path.md](coder-utils-path.md) |

## Couche 2

| Crate | Doc |
|-------|-----|
| coder-install-context | [coder-install-context.md](coder-install-context.md) |
| coder-network-proxy | [coder-network-proxy.md](coder-network-proxy.md) |

## Couche 3

| Crate | Doc |
|-------|-----|
| coder-protocol | [coder-protocol.md](coder-protocol.md) |

## Couche 4

| Crate | Doc |
|-------|-----|
| coder-agent-identity | [coder-agent-identity.md](coder-agent-identity.md) |
| coder-api | [coder-api.md](coder-api.md) |
| coder-code-mode | [coder-code-mode.md](coder-code-mode.md) |
| coder-context-fragments | [coder-context-fragments.md](coder-context-fragments.md) |
| coder-file-system | [coder-file-system.md](coder-file-system.md) |
| coder-sandboxing | [coder-sandboxing.md](coder-sandboxing.md) |
| coder-shell-command | [coder-shell-command.md](coder-shell-command.md) |
| coder-shell-escalation | [coder-shell-escalation.md](coder-shell-escalation.md) |
| coder-utils-approval-presets | [coder-utils-approval-presets.md](coder-utils-approval-presets.md) |
| coder-utils-output-truncation | [coder-utils-output-truncation.md](coder-utils-output-truncation.md) |

## Couche 5

| Crate | Doc |
|-------|-----|
| coder-app-server-protocol | [coder-app-server-protocol.md](coder-app-server-protocol.md) |
| coder-git-utils | [coder-git-utils.md](coder-git-utils.md) |
| coder-memories-read | [coder-memories-read.md](coder-memories-read.md) |
| coder-response-debug-context | [coder-response-debug-context.md](coder-response-debug-context.md) |
| coder-rollout-trace | [coder-rollout-trace.md](coder-rollout-trace.md) |
| coder-utils-cli | [coder-utils-cli.md](coder-utils-cli.md) |

## Couche 6

| Crate | Doc |
|-------|-----|
| coder-connectors | [coder-connectors.md](coder-connectors.md) |
| coder-external-agent-sessions | [coder-external-agent-sessions.md](coder-external-agent-sessions.md) |
| coder-model-provider-info | [coder-model-provider-info.md](coder-model-provider-info.md) |
| coder-otel | [coder-otel.md](coder-otel.md) |
| coder-prompts | [coder-prompts.md](coder-prompts.md) |
| coder-secrets | [coder-secrets.md](coder-secrets.md) |
| coder-state | [coder-state.md](coder-state.md) |

## Couche 7

| Crate | Doc |
|-------|-----|
| coder-agent-graph-store | [coder-agent-graph-store.md](coder-agent-graph-store.md) |
| coder-features | [coder-features.md](coder-features.md) |

## Couche 8

| Crate | Doc |
|-------|-----|
| coder-config | [coder-config.md](coder-config.md) |
| coder-tools | [coder-tools.md](coder-tools.md) |

## Couche 9

| Crate | Doc |
|-------|-----|
| coder-extension-api | [coder-extension-api.md](coder-extension-api.md) |
| coder-hooks | [coder-hooks.md](coder-hooks.md) |
| coder-login | [coder-login.md](coder-login.md) |
| coder-rmcp-client | [coder-rmcp-client.md](coder-rmcp-client.md) |

## Couche 10

| Crate | Doc |
|-------|-----|
| coder-external-agent-migration | [coder-external-agent-migration.md](coder-external-agent-migration.md) |
| coder-feedback | [coder-feedback.md](coder-feedback.md) |
| coder-models-manager | [coder-models-manager.md](coder-models-manager.md) |
| coder-rollout | [coder-rollout.md](coder-rollout.md) |

## Couche 11

| Crate | Doc |
|-------|-----|
| coder-model-provider | [coder-model-provider.md](coder-model-provider.md) |
| coder-thread-store | [coder-thread-store.md](coder-thread-store.md) |

## Couche 12

| Crate | Doc |
|-------|-----|
| coder-backend-client | [coder-backend-client.md](coder-backend-client.md) |
| coder-core-skills | [coder-core-skills.md](coder-core-skills.md) |
| coder-mcp | [coder-mcp.md](coder-mcp.md) |

## Couche 13

| Crate | Doc |
|-------|-----|
| coder-cloud-tasks-client | [coder-cloud-tasks-client.md](coder-cloud-tasks-client.md) |
| coder-core-plugins | [coder-core-plugins.md](coder-core-plugins.md) |

## Couche 14

| Crate | Doc |
|-------|-----|
| coder-cloud-tasks-mock-client | [coder-cloud-tasks-mock-client.md](coder-cloud-tasks-mock-client.md) |
| coder-core | [coder-core.md](coder-core.md) |

## Couche 15

| Crate | Doc |
|-------|-----|
| coder-app-server-test-client | [coder-app-server-test-client.md](coder-app-server-test-client.md) |
| coder-app-server-transport | [coder-app-server-transport.md](coder-app-server-transport.md) |
| coder-cloud-config | [coder-cloud-config.md](coder-cloud-config.md) |
| coder-goal-extension | [coder-goal-extension.md](coder-goal-extension.md) |
| coder-guardian | [coder-guardian.md](coder-guardian.md) |
| coder-image-generation-extension | [coder-image-generation-extension.md](coder-image-generation-extension.md) |
| coder-linux-sandbox | [coder-linux-sandbox.md](coder-linux-sandbox.md) |
| coder-lmstudio | [coder-lmstudio.md](coder-lmstudio.md) |
| coder-memories-extension | [coder-memories-extension.md](coder-memories-extension.md) |
| coder-memories-write | [coder-memories-write.md](coder-memories-write.md) |
| coder-ollama | [coder-ollama.md](coder-ollama.md) |
| coder-skills-extension | [coder-skills-extension.md](coder-skills-extension.md) |
| coder-utils-sandbox-summary | [coder-utils-sandbox-summary.md](coder-utils-sandbox-summary.md) |
| coder-web-search-extension | [coder-web-search-extension.md](coder-web-search-extension.md) |

## Couche 16

| Crate | Doc |
|-------|-----|
| coder-app-server-daemon | [coder-app-server-daemon.md](coder-app-server-daemon.md) |
| coder-arg0 | [coder-arg0.md](coder-arg0.md) |
| coder-utils-oss | [coder-utils-oss.md](coder-utils-oss.md) |

## Couche 17

| Crate | Doc |
|-------|-----|
| coder-test-binary-support | [coder-test-binary-support.md](coder-test-binary-support.md) |

## Couche 18

| Crate | Doc |
|-------|-----|
| coder-exec-server | [coder-exec-server.md](coder-exec-server.md) |

## Couche 19

| Crate | Doc |
|-------|-----|
| coder-mcp-server | [coder-mcp-server.md](coder-mcp-server.md) |
| coder-utils-plugins | [coder-utils-plugins.md](coder-utils-plugins.md) |

## Couche 20

| Crate | Doc |
|-------|-----|
| coder-plugin | [coder-plugin.md](coder-plugin.md) |

## Couche 21

| Crate | Doc |
|-------|-----|
| coder-analytics | [coder-analytics.md](coder-analytics.md) |

## Couche 22

| Crate | Doc |
|-------|-----|
| coder-app-server | [coder-app-server.md](coder-app-server.md) |
| coder-core-api | [coder-core-api.md](coder-core-api.md) |

## Couche 23

| Crate | Doc |
|-------|-----|
| coder-app-server-client | [coder-app-server-client.md](coder-app-server-client.md) |
| coder-thread-manager-sample | [coder-thread-manager-sample.md](coder-thread-manager-sample.md) |

## Couche 24

| Crate | Doc |
|-------|-----|
| coder-exec | [coder-exec.md](coder-exec.md) |

## Couche 25

| Crate | Doc |
|-------|-----|
| coder-cli | [coder-cli.md](coder-cli.md) |

## Couche 26

| Crate | Doc |
|-------|-----|
| coder-tui | [coder-tui.md](coder-tui.md) |

## Couche 27

| Crate | Doc |
|-------|-----|
| coder-cloud-tasks | [coder-cloud-tasks.md](coder-cloud-tasks.md) |

---

🎉 **Documentation du workspace `coder-rs` complète** — 116 crates, couches 0 → 27.
Voir le plan : [`../../../docs/plans/documentation-crates-coder-rs.md`](../../../docs/plans/documentation-crates-coder-rs.md)


# Le log de la TUI (le crash y est toujours)
tail -f ~/.ailiance_coder/log/coder-tui.log

# Retrouver un crash
grep -niE "panic|error|without active item" ~/.ailiance_coder/log/coder-tui.log

# Lancer avec traces max (les vars s'appliquent aussi à la TUI)
RUST_BACKTRACE=full RUST_LOG=debug ailiance_coder

# Santé config/provider/auth
ailiance_coder doctor
