# coder-utils-approval-presets

> Bibliothèque utilitaire fournissant les presets d'approbation natifs de Coder : elle
> associe une politique d'approbation (`AskForApproval`) à un profil de permissions
> (`PermissionProfile`) dans une structure découplée de toute interface graphique.

| | |
|---|---|
| **Couche** | 4 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-approval-presets` définit les trois presets d'approbation intégrés de
l'application Coder et fournit un utilitaire de résolution de profil de permissions. Elle
regroupe la logique de configuration « approbation × permissions » en un seul endroit
réutilisable par plusieurs crates (TUI, serveur MCP, etc.) sans introduire de dépendances
vers l'interface utilisateur.

Chaque preset est un agrégat immuable (`&'static str` pour les libellés) qui précise :
- **l'identifiant stable** du preset (utilisé pour la persistance de configuration),
- **le libellé et la description** destinés aux IU,
- **la politique d'approbation** (`AskForApproval`),
- **le profil de permissions actif** (`ActivePermissionProfile` + `PermissionProfile`).

La fonction auxiliaire `builtin_permission_profile_for_active_permission_profile` résout
le `PermissionProfile` concret à partir d'un `ActivePermissionProfile` (identifié par son
`id` string) sans parcourir la liste complète des presets.

**Frontières** : la crate ne fait aucune I/O, ne détient aucun état mutable global et ne
dépend d'aucune bibliothèque externe (hors `coder-protocol`). Elle n'inclut ni UI, ni
logique d'exécution, ni persistance.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : `coder-protocol` (types
  `AskForApproval`, `ActivePermissionProfile`, `PermissionProfile` et constantes
  `BUILT_IN_PERMISSION_PROFILE_*`).
- **Dépendances externes notables** : aucune.
- **Crates dépendantes** (qui l'utilisent) : `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier de la crate : définit `ApprovalPreset`, expose `builtin_approval_presets()` et `builtin_permission_profile_for_active_permission_profile()`. Aucun sous-module. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ApprovalPreset` | **pub** | racine | Agrégat d'un preset : `id`, `label`, `description` (`&'static str`), `approval` (`AskForApproval`), `active_permission_profile` (`ActivePermissionProfile`), `permission_profile` (`PermissionProfile`). Dérive `Debug`, `Clone`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `builtin_approval_presets() -> Vec<ApprovalPreset>` | **pub** | racine | Retourne la liste ordonnée des trois presets natifs : `"read-only"`, `"auto"` (Default), `"full-access"`. |
| `builtin_permission_profile_for_active_permission_profile(active_permission_profile: &ActivePermissionProfile) -> Option<PermissionProfile>` | **pub** | racine | Résout le `PermissionProfile` concret correspondant à un `ActivePermissionProfile` natif. Retourne `None` si le profil étend un autre (`extends.is_some()`) ou si l'`id` ne correspond à aucun natif. |

### 4.3 Constantes / statiques

Aucune constante ni statique définie dans cette crate. Les constantes de profil
(`BUILT_IN_PERMISSION_PROFILE_READ_ONLY`, `BUILT_IN_PERMISSION_PROFILE_WORKSPACE`,
`BUILT_IN_PERMISSION_PROFILE_DANGER_FULL_ACCESS`) sont importées depuis `coder-protocol`.

### 4.4 API publique exportée (`pub use`)

Aucun réexport via `pub use` : les deux symboles publics (`ApprovalPreset`,
`builtin_approval_presets`, `builtin_permission_profile_for_active_permission_profile`)
sont définis directement dans `lib.rs`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_approval_presets (lib.rs)"]
        STRUCT["struct ApprovalPreset"]
        FN1["builtin_approval_presets()"]
        FN2["builtin_permission_profile_for_active_permission_profile()"]
        FN1 -->|"construit Vec de"| STRUCT
        FN2 -->|"résout depuis"| STRUCT
    end

    subgraph proto["coder-protocol (dépendance interne)"]
        AFA["enum AskForApproval"]
        APP["struct ActivePermissionProfile"]
        PP["enum PermissionProfile"]
        C1["const BUILT_IN_PERMISSION_PROFILE_READ_ONLY"]
        C2["const BUILT_IN_PERMISSION_PROFILE_WORKSPACE"]
        C3["const BUILT_IN_PERMISSION_PROFILE_DANGER_FULL_ACCESS"]
    end

    STRUCT -.->|"champ approval"| AFA
    STRUCT -.->|"champ active_permission_profile"| APP
    STRUCT -.->|"champ permission_profile"| PP
    FN1 -.->|"utilise"| C1
    FN1 -.->|"utilise"| C2
    FN1 -.->|"utilise"| C3
    FN2 -.->|"compare id à"| C1
    FN2 -.->|"compare id à"| C2
    FN2 -.->|"compare id à"| C3

    TUI["coder-tui"] -->|"consomme"| crate
```

## 6. Diagramme de flux (sélection du preset par identifiant)

```mermaid
flowchart TD
    A["Appel : builtin_approval_presets()"] --> B["Vec de 3 ApprovalPreset construits"]
    B --> P1["Preset 'read-only'<br/>AskForApproval::OnRequest<br/>PermissionProfile::read_only()"]
    B --> P2["Preset 'auto' (Default)<br/>AskForApproval::OnRequest<br/>PermissionProfile::workspace_write()"]
    B --> P3["Preset 'full-access'<br/>AskForApproval::Never<br/>PermissionProfile::Disabled"]

    AA["Appel : builtin_permission_profile_for_active_permission_profile(app)"] --> BB{"app.extends.is_some() ?"}
    BB -->|"oui"| ZN["retourne None<br/>(profil personnalisé, non natif)"]
    BB -->|"non"| CC{"app.id.as_str()"}
    CC -->|"':read-only'"| R1["Some(PermissionProfile::read_only())"]
    CC -->|"':workspace'"| R2["Some(PermissionProfile::workspace_write())"]
    CC -->|"':danger-full-access'"| R3["Some(PermissionProfile::Disabled)"]
    CC -->|"autre"| ZN2["retourne None"]
```

## 7. Diagramme de séquence (usage par coder-tui)

```mermaid
sequenceDiagram
    participant TUI as "coder-tui (chatwidget / app)"
    participant AP as "coder_utils_approval_presets"
    participant Proto as "coder-protocol"

    TUI->>AP: builtin_approval_presets()
    AP->>Proto: lecture constantes BUILT_IN_PERMISSION_PROFILE_*
    AP->>Proto: PermissionProfile::read_only(), workspace_write(), Disabled
    AP-->>TUI: Vec<ApprovalPreset> (3 éléments)

    TUI->>TUI: affiche liste dans le menu de permissions
    TUI->>TUI: utilisateur sélectionne un preset (ex. "Default")

    TUI->>AP: builtin_permission_profile_for_active_permission_profile(&active_profile)
    AP->>AP: vérifie active_profile.extends.is_some()
    AP->>AP: match active_profile.id.as_str() → ":workspace"
    AP-->>TUI: Some(PermissionProfile::workspace_write())

    TUI->>TUI: applique approval + permission_profile à la session
```

## 8. Points d'attention

- **Découplage UI intentionnel** : le commentaire doc dans `builtin_approval_presets`
  précise explicitement `"Keep this UI-agnostic so it can be reused by both TUI and MCP
  server."` — toute modification doit préserver cette propriété.
- **Pas de tests intégrés** : `test = false` et `doctest = false` dans `Cargo.toml`.
  La couverture fonctionnelle est assurée par les tests de `coder-tui`
  (`tui/src/chatwidget/tests/permissions.rs`), qui appellent directement
  `builtin_approval_presets()`.
- **Identifiants de presets stables** : les valeurs `"read-only"`, `"auto"`,
  `"full-access"` sont utilisées pour la persistance de configuration dans
  `coder-tui/app/config_persistence.rs`. Les modifier casserait la compatibilité
  des configurations sauvegardées.
- **Cas `extends` non géré** : `builtin_permission_profile_for_active_permission_profile`
  retourne `None` dès que `active_permission_profile.extends.is_some()`, sans tenter
  de résoudre la chaîne d'héritage. La résolution des profils personnalisés est à la
  charge de l'appelant.
- **Aucune dépendance externe** : la crate ne tire aucune bibliothèque tierce — sa
  légèreté est un invariant à préserver pour ne pas alourdir les crates qui l'utilisent.
