# `coder-model-provider-info`

> Crate `lib` — dossier `coder-rs/model-provider-info`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Registry of model providers supported by Coder. Providers can be defined in two places:   1. Built-in defaults compiled into the binary so Coder works out-of-the-box.   2. User-defined entries inside `~/.ailiance_coder/config.toml` under the `model_providers`      key. These override or extend the defaults at runtime.

## Fichiers (2)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | Registry of model providers supported by Coder. Providers can be defined in two places:   1. Built-in defaults compiled into the binary so Coder works out-of-the-box.   2. User-defined entries inside `~/.ailiance_coder/config.toml` under the `model_providers`      key. These override or extend the defaults at runtime. | `const DEFAULT_WEBSOCKET_CONNECT_TIMEOUT_MS`, `const OPENAI_PROVIDER_ID`, `const AILIANCE_CODER_BASE_URL`, `const AMAZON_BEDROCK_PROVIDER_ID`, `const AMAZON_BEDROCK_GPT_5_5_MODEL_ID`, `const AMAZON_BEDROCK_GPT_5_4_MODEL_ID`, `const AMAZON_BEDROCK_DEFAULT_BASE_URL`, `const LEGACY_OLLAMA_CHAT_PROVIDER_ID`, `const OLLAMA_CHAT_PROVIDER_REMOVED_ERROR`, `enum WireApi`, `struct ModelProviderInfo`, `struct ModelProviderAwsAuthInfo`, `fn validate`, `fn to_api_provider`, `fn api_key`, `fn request_max_retries`, `fn stream_max_retries`, `fn stream_idle_timeout`, `fn websocket_connect_timeout`, `fn create_openai_provider`, `fn create_amazon_bedrock_provider`, `fn is_openai`, `fn is_amazon_bedrock`, `fn supports_remote_compaction`, `fn has_command_auth` … (+8) |
| `src/model_provider_info_tests.rs` | _tests_ | — |
