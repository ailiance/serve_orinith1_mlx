# `coder-network-proxy`

> Crate `lib` — dossier `coder-rs/network-proxy`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (17)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/certs.rs` | — | `const CUSTOM_CA_ENV_KEYS`, `fn is_managed_mitm_ca_trust_bundle_path` |
| `src/config.rs` | — | `struct NetworkProxyConfig`, `enum NetworkDomainPermission`, `struct NetworkDomainPermissionEntry`, `struct NetworkDomainPermissions`, `enum NetworkUnixSocketPermission`, `struct NetworkUnixSocketPermissions`, `struct NetworkProxySettings`, `fn allowed_domains`, `fn denied_domains`, `fn allow_unix_sockets`, `fn set_allowed_domains`, `fn set_denied_domains`, `fn upsert_domain_permission`, `fn set_allow_unix_sockets`, `enum NetworkMode`, `fn allows_method`, `struct RuntimeConfig`, `fn resolve_runtime`, `fn host_and_port_from_network_addr` |
| `src/connect_policy.rs` | — | — |
| `src/http_proxy.rs` | — | `fn run_http_proxy`, `fn run_http_proxy_with_std_listener` |
| `src/lib.rs` | — | `use certs`, `use config`, `use mitm_hook`, `use network_policy`, `use policy`, `use proxy`, `use runtime`, `use state` |
| `src/mitm.rs` | — | `struct MitmState` |
| `src/mitm_hook.rs` | — | `struct MitmHookConfig`, `struct MitmHookMatchConfig`, `struct MitmHookActionsConfig`, `struct InjectedHeaderConfig`, `struct MitmHookBodyConfig`, `struct MitmHook`, `struct MitmHookMatcher`, `struct QueryConstraint`, `struct HeaderConstraint`, `struct MitmHookActions`, `struct ResolvedInjectedHeader`, `enum SecretSource`, `struct MitmHookBodyMatcher`, `enum PathMatcher`, `enum ValueMatcher`, `struct CompiledGlobMatcher`, `type MitmHooksByHost`, `enum HookEvaluation` |
| `src/mitm_tests.rs` | _tests_ | — |
| `src/network_policy.rs` | — | `enum NetworkProtocol`, `fn as_policy_protocol`, `enum NetworkPolicyDecision`, `fn as_str`, `enum NetworkDecisionSource`, `struct NetworkPolicyRequest`, `struct NetworkPolicyRequestArgs`, `fn new`, `enum NetworkDecision`, `fn deny`, `fn ask`, `fn deny_with_source`, `fn ask_with_source`, `trait NetworkPolicyDecider`, `fn field` |
| `src/policy.rs` | — | `struct Host`, `fn parse`, `fn as_str`, `fn is_loopback_host`, `fn is_non_public_ip`, `fn normalize_host` |
| `src/proxy.rs` | — | `struct Args`, `struct NetworkProxyBuilder`, `fn state`, `fn http_addr`, `fn socks_addr`, `fn managed_by_codex`, `fn policy_decider`, `fn policy_decider_arc`, `fn blocked_request_observer`, `fn blocked_request_observer_arc`, `fn build`, `struct NetworkProxy`, `const PROXY_URL_ENV_KEYS`, `const ALL_PROXY_ENV_KEYS`, `const PROXY_ACTIVE_ENV_KEY`, `const ALLOW_LOCAL_BINDING_ENV_KEY`, `const PROXY_ENV_KEYS`, `const PROXY_GIT_SSH_COMMAND_ENV_KEY`, `const NO_PROXY_ENV_KEYS`, `const DEFAULT_NO_PROXY_VALUE`, `const AILIANCE_CODER_PROXY_GIT_SSH_COMMAND_MARKER`, `fn proxy_url_env_value`, `fn has_proxy_url_env_vars`, `fn builder`, `fn current_cfg` … (+12) |
| `src/reasons.rs` | — | — |
| `src/responses.rs` | — | `struct PolicyDecisionDetails`, `fn text_response`, `fn json_response`, `fn blocked_header_value`, `fn blocked_message`, `fn blocked_text_response`, `fn blocked_message_with_policy`, `fn blocked_text_response_with_policy` |
| `src/runtime.rs` | — | `struct NetworkProxyAuditMetadata`, `enum HostBlockReason`, `fn as_str`, `enum HostBlockDecision`, `struct BlockedRequest`, `struct BlockedRequestArgs`, `fn new`, `struct ConfigState`, `trait ConfigReloader`, `trait BlockedRequestObserver`, `struct NetworkProxyState`, `fn with_reloader`, `fn with_reloader_and_blocked_observer`, `fn with_reloader_and_audit_metadata`, `fn with_reloader_and_audit_metadata_and_blocked_observer`, `fn set_blocked_request_observer`, `fn audit_metadata`, `fn current_cfg`, `fn current_patterns`, `fn enabled`, `fn force_reload`, `fn replace_config_state`, `fn host_blocked`, `fn record_blocked`, `fn blocked_snapshot` … (+11) |
| `src/socks5.rs` | — | `fn run_socks5`, `fn run_socks5_with_std_listener` |
| `src/state.rs` | — | `use crate`, `struct NetworkProxyConstraints`, `struct PartialNetworkProxyConfig`, `struct PartialNetworkConfig`, `fn build_config_state`, `fn validate_policy_against_constraints`, `enum NetworkProxyConstraintError`, `fn into_anyhow` |
| `src/upstream.rs` | — | — |
