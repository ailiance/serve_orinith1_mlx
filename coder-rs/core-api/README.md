# coder-core-api

Façade d'agrégation de l'API publique de gestion de threads : réexporte en un
point d'entrée unique tous les symboles nécessaires pour instancier et piloter
un `ThreadManager` Coder.

## Rôle

Cette crate ne contient **aucune logique propre**. Son unique fichier source est
intégralement constitué de `pub use` qui agrègent les symboles publics de douze
crates internes sous un seul espace de noms.

Elle sert de **point de contrôle architectural** : les consommateurs (exemples,
outils tiers) déclarent une seule dépendance au lieu de douze, et les
réorganisations internes n'impactent pas leurs imports.

## Symboles exportés (sélection)

| Symbole | Crate source |
|---------|-------------|
| `ThreadManager`, `CoderThread`, `NewThread` | `coder-core` |
| `Config`, `Permissions`, `Constrained` | `coder-core` |
| `AuthManager` | `coder-login` |
| `EnvironmentManager` | `coder-exec-server` |
| `Op`, `EventMsg`, `UserInput` | `coder-protocol` |
| `AbsolutePathBuf` | `coder-utils-absolute-path` |
| `Features`, `Feature` | `coder-features` |
| `AnalyticsEventsClient` | `coder-analytics` |

Liste complète : [`docs/crates/coder-core-api.md`](../docs/crates/coder-core-api.md).

## Convention

> Toute nouvelle surface Coder destinée aux consommateurs externes doit être
> ajoutée ici plutôt qu'en dépendance directe dans les crates consommatrices.

## Documentation détaillée

Voir [`docs/crates/coder-core-api.md`](../docs/crates/coder-core-api.md).
