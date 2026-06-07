# coder-cloud-config

Chargement, mise en cache et rafraîchissement de la configuration hébergée dans
le cloud (politiques d'entreprise) pour Coder.

## Rôle

Récupère les bundles de configuration cloud (fragments TOML gérés par
l'entreprise) depuis l'API backend, les valide, les met en cache sur disque
(HMAC-signé, TTL 30 min, scopé à l'identité utilisateur) et les expose à
`coder-config` via un `CloudConfigBundleLoader`.

## API publique

```rust
// Usage standard (AuthManager existant)
let loader = cloud_config_bundle_loader(auth_manager, chatgpt_base_url, coder_home);

// Usage depuis le stockage (crée un AuthManager)
let loader = cloud_config_bundle_loader_for_storage(
    coder_home,
    enable_coder_api_key_env,
    credentials_store_mode,
    chatgpt_base_url,
).await;
```

Le `CloudConfigBundleLoader` retourné est passé à `coder-config` pour être
résolu au démarrage de l'application.

## Comportement

- **Cache-first** : au démarrage, utilise le cache disque si valide et identitaire.
- **Retries** : 5 tentatives max avec backoff exponentiel sur les erreurs réseau.
- **Auth recovery** : tente automatiquement un refresh token en cas de 401.
- **Refresh en arrière-plan** : toutes les 5 min, met à jour le cache sans
  bloquer la session en cours.
- **Éligibilité** : uniquement pour les plans Business, Enterprise et Edu sur
  le backend Coder.

## Documentation détaillée

Voir [`docs/crates/coder-cloud-config.md`](../docs/crates/coder-cloud-config.md).
