# coder-secrets

Gestion locale de secrets chiffrés : stockage clé/valeur chiffré avec `age`
(scrypt), clé de chiffrement dans le trousseau OS, et utilitaire de caviardage
de secrets dans les chaînes de caractères.

**Couche 6** — dépend de `coder-git-utils`, `coder-keyring-store`.

## Modèle de données

- `SecretName` — newtype validé (`A-Z`, `0-9`, `_`)
- `SecretScope` — `Global` ou `Environment(id)`
- `SecretsBackend` — trait `set/get/delete/list`
- `SecretsManager` — façade `Arc<dyn SecretsBackend>`

## Utilisation

```rust
let manager = SecretsManager::new(coder_home, SecretsBackendKind::Local);

let scope = SecretScope::Global;
let name = SecretName::new("GITHUB_TOKEN")?;

manager.set(&scope, &name, "ghp_xxx")?;
let token = manager.get(&scope, &name)?; // Some("ghp_xxx")
manager.delete(&scope, &name)?;
```

## Sécurité

- Fichier `local.age` chiffré avec `age` scrypt
- Passphrase 32 octets générée via `OsRng`, stockée dans le trousseau OS
- Écriture atomique (fichier temporaire + renommage)
- `redact_secrets(s)` caviarde les clés OpenAI, AWS, Bearer et assignments

Documentation détaillée : [`../docs/crates/coder-secrets.md`](../docs/crates/coder-secrets.md)
