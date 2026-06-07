# coder-utils-rustls-provider

> Initialisation process-wide idempotente du fournisseur cryptographique rustls
> (`ring`) via `std::sync::Once`, évitant les conflits quand `ring` et
> `aws-lc-rs` coexistent dans le graphe de dépendances.

- **Couche** : 0 (feuille) · **Type** : lib
- **Dépend de** (interne) : aucune
- **Utilisée par** : `coder-api`, `coder-app-server-client`, `coder-app-server-transport`, `coder-client`, `coder-exec-server`, `coder-network-proxy`

📖 Documentation détaillée : [../../docs/crates/coder-utils-rustls-provider.md](../../docs/crates/coder-utils-rustls-provider.md)
