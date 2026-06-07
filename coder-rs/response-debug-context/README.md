# coder-response-debug-context

Extraction du contexte de débogage depuis les erreurs HTTP de l'API : identifiants
de requête, Cloudflare Ray, erreurs d'autorisation, et normalisation des messages
d'erreur pour la télémétrie OTel.

**Couche 5** — dépend de `coder-api`.

## API

```rust
// Contexte de débogage depuis une erreur de transport
let ctx = extract_response_debug_context(&transport_error);
// ctx.request_id  → x-request-id ou x-oai-request-id
// ctx.cf_ray      → cf-ray
// ctx.auth_error  → x-openai-authorization-error
// ctx.auth_error_code → x-error-json (base64 + JSON → error.code)

// Depuis une ApiError
let ctx = extract_response_debug_context_from_api_error(&api_error);

// Messages courts pour la télémétrie (sans corps HTTP)
let msg = telemetry_api_error_message(&api_error);  // ex: "http 401"
let msg = telemetry_transport_error_message(&transport); // ex: "timeout"
```

## Sécurité

Les messages de télémétrie **omettent délibérément** les corps HTTP pour éviter
toute fuite de données sensibles dans les spans OTel.

Documentation détaillée : [`../docs/crates/coder-response-debug-context.md`](../docs/crates/coder-response-debug-context.md)
