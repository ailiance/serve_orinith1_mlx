# `coder-agent-identity`

> Crate `lib` — dossier `coder-rs/agent-identity`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

## Fichiers (1)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/lib.rs` | — | `struct AgentIdentityKey`, `struct AgentTaskAuthorizationTarget`, `struct AgentBillOfMaterials`, `struct GeneratedAgentKeyMaterial`, `struct AgentIdentityJwtClaims`, `fn authorization_header_for_agent_task`, `fn fetch_agent_identity_jwks`, `fn decode_agent_identity_jwt`, `fn sign_task_registration_payload`, `fn register_agent_task`, `fn decrypt_task_id_response`, `fn generate_agent_key_material`, `fn public_key_ssh_from_private_key_pkcs8_base64`, `fn verifying_key_from_private_key_pkcs8_base64`, `fn curve25519_secret_key_from_private_key_pkcs8_base64`, `fn agent_registration_url`, `fn agent_task_registration_url`, `fn agent_identity_biscuit_url`, `fn agent_identity_jwks_url`, `fn agent_identity_request_id`, `fn build_abom`, `fn encode_ssh_ed25519_public_key` |
