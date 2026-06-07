## coder-features

Registre centralisé des feature flags de l'application. Déclare chaque
fonctionnalité avec sa clé TOML canonique, son cycle de vie (`UnderDevelopment`,
`Experimental`, `Stable`, `Deprecated`, `Removed`) et son état par défaut.
Résout l'ensemble effectif à partir des sources de configuration (base, profil,
legacy toggles, overrides runtime) et gère la sérialisation TOML incluant les
features à configuration riche (`MultiAgentV2`, `NetworkProxy`, `AppsMcpPathOverride`).

Documentation détaillée : [docs/crates/coder-features.md](../docs/crates/coder-features.md)
