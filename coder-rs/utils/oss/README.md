# coder-utils-oss

Utilitaires partagés pour les fournisseurs de modèles OSS locaux (LM Studio,
Ollama). Expose deux fonctions :

- `get_default_model_for_oss_provider(provider_id)` — retourne le modèle par
  défaut du fournisseur.
- `ensure_oss_provider_ready(provider_id, config)` — vérifie que le service
  est joignable et que les modèles requis sont disponibles (délègue à
  `coder-lmstudio` ou `coder-ollama`).

Documentation détaillée : [`docs/crates/coder-utils-oss.md`](../../docs/crates/coder-utils-oss.md)
