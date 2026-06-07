# coder-skills-extension

Extension qui intègre le système de skills dans le cycle de vie des threads et
des turns : découverte du catalogue, sélection des skills mentionnés par
l'utilisateur, injection du prompt principal et émission du fragment de
catalogue disponible.

**Documentation détaillée** : [`docs/crates/coder-skills-extension.md`](../../docs/crates/coder-skills-extension.md)

## Rôle

- Expose le trait `SkillProvider` et l'agrégateur `SkillProviders` pour brancher
  des sources hétérogènes de skills (host, executor, remote, custom).
- Implémente `ThreadLifecycleContributor`, `ConfigContributor` et
  `TurnInputContributor` pour injecter automatiquement le fragment de catalogue
  et les prompts principaux des skills invoqués.
- Émet des `WarningEvent` si un skill est inaccessible ou trop long.

## Utilisation

```rust
// Installation avec providers personnalisés
coder_skills_extension::install_with_providers(
    &mut registry,
    SkillProviders::new().with_host_provider(my_provider),
);

// Installation avec providers vides (pour tests)
coder_skills_extension::install(&mut registry);
```

## Dépendances internes

`coder-core` · `coder-core-skills` · `coder-extension-api` · `coder-protocol`
