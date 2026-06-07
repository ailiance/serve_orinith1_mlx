# Thread Store

`coder-thread-store` est la couche de persistance neutre vis-à-vis du stockage
pour les threads Coder. Elle définit le trait `ThreadStore`, le handle de
session active `LiveThread`, et fournit deux implémentations concrètes :
`LocalThreadStore` (JSONL + SQLite) et `InMemoryThreadStore` (tests).

Pour la documentation détaillée (architecture, inventaire complet des symboles,
diagrammes Mermaid, points d'attention), voir :

**[docs/crates/coder-thread-store.md](../docs/crates/coder-thread-store.md)**
