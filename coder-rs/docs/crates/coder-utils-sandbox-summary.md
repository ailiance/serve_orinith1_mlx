# coder-utils-sandbox-summary

> Fonctions utilitaires de formatage textuel des politiques de sandbox et des
> profils de permissions : produit les chaînes lisibles affichées dans la TUI
> et les journaux de démarrage.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-sandbox-summary` convertit les types de politique de sandbox et
de profil de permissions du protocole Coder en chaînes courtes et lisibles
(ex. `"workspace-write [workdir, /tmp, $TMPDIR] (network access enabled)"`).
Elle expose également une fonction de résumé de configuration globale
(`create_config_summary_entries`) qui agrège modèle, fournisseur, politique
d'approbation et sandbox en une liste de paires clé/valeur.

Ce que la crate ne fait **pas** : elle ne prend aucune décision de politique,
ne lit aucun fichier de configuration, ne produit aucune sortie I/O. C'est
une crate purement transformatrice de données.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-core` — type `Config` (config effective).
  - `coder-model-provider-info` — `WireApi` (pour afficher les champs de
    raisonnement uniquement avec l'API Responses).
  - `coder-protocol` — `SandboxPolicy`, `NetworkAccess`, `PermissionProfile`.
  - `coder-utils-absolute-path` — `AbsolutePathBuf` (paramètre de
    `summarize_permission_profile`).
- **Dépendances externes notables** :
  - `pretty_assertions` (dev) — assertions de test lisibles.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-exec`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Réexporte les deux fonctions publiques des modules privés. |
| `config_summary` | privé (`mod config_summary`) | Construit la liste de paires clé/valeur du résumé de configuration. |
| `sandbox_summary` | privé (`mod sandbox_summary`) | Fonctions de formatage textuel pour `SandboxPolicy` et `PermissionProfile`. Tests unitaires. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

Aucun type propre défini dans cette crate (uniquement des fonctions libres).

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `create_config_summary_entries(config: &Config, model: &str) -> Vec<(&'static str, String)>` | **pub** | `config_summary` | Construit une liste de paires `(label, valeur)` décrivant la configuration effective : `workdir`, `model`, `provider`, `approval`, `sandbox`, et (si API Responses) `reasoning effort` + `reasoning summaries`. |
| `summarize_sandbox_policy(sandbox_policy: &SandboxPolicy) -> String` | **pub** | `sandbox_summary` | Formate une `SandboxPolicy` en chaîne lisible. Variantes : `"danger-full-access"`, `"read-only"`, `"external-sandbox"`, `"workspace-write [...]"`. Ajoute `" (network access enabled)"` si applicable. |
| `summarize_permission_profile(profile: &PermissionProfile, cwd: &AbsolutePathBuf, workspace_roots: &[AbsolutePathBuf]) -> String` | **pub** | `sandbox_summary` | Formate un `PermissionProfile` en chaîne lisible. Utilise `to_legacy_sandbox_policy` pour la conversion ; ajoute les `workspace_roots` supplémentaires (en excluant `cwd`) à la liste des répertoires accessibles en écriture ; tombe sur `"custom permissions"` en cas d'échec de conversion. |

### 4.3 Constantes / statiques

Aucune constante propre (les constantes utilisées viennent des crates dépendantes).

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `create_config_summary_entries` | `config_summary::create_config_summary_entries` |
| `summarize_permission_profile` | `sandbox_summary::summarize_permission_profile` |
| `summarize_sandbox_policy` | `sandbox_summary::summarize_sandbox_policy` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_sandbox_summary"]
        LIB["lib.rs\npub use facade"]
        subgraph modcfg["mod config_summary (privé)"]
            CFG["create_config_summary_entries"]
        end
        subgraph modsand["mod sandbox_summary (privé)"]
            SSP["summarize_sandbox_policy"]
            SPP["summarize_permission_profile"]
            TESTS["mod tests (cfg(test))"]
        end
        LIB --> CFG
        LIB --> SSP
        LIB --> SPP
        CFG --> SSP
        SPP --> SSP
    end

    CFG -->|"Config.model_provider.wire_api"| WIREAPI["coder_model_provider_info::WireApi"]
    CFG -->|"Config.permissions"| PROTOCOL["coder_protocol::SandboxPolicy"]
    SSP --> PROTOCOL
    SPP -->|"PermissionProfile::to_legacy_sandbox_policy"| PROTOCOL
    SPP -->|"AbsolutePathBuf"| ABSPATH["coder_utils_absolute_path"]
```

## 6. Diagramme de flux (`summarize_permission_profile`)

```mermaid
flowchart TD
    A["summarize_permission_profile(profile, cwd, workspace_roots)"] --> B["profile.to_legacy_sandbox_policy(cwd)"]
    B --> C{"Résultat ?"}
    C -->|"Ok(WorkspaceWrite { ... })"| D["summary = 'workspace-write'"]
    D --> E["writable_entries = ['workdir']"]
    E --> F{"exclude_slash_tmp ?"}
    F -->|non| G["ajoute '/tmp'"]
    F -->|oui| H
    G --> H{"exclude_tmpdir_env_var ?"}
    H -->|non| I["ajoute '$TMPDIR'"]
    H -->|oui| J
    I --> J["ajoute workspace_roots filtrant cwd"]
    J --> K["summary += ' [...]'"]
    K --> L{"network_access ?"}
    L -->|oui| M["summary += ' (network access enabled)'"]
    L -->|non| N["retourne summary"]
    M --> N
    C -->|"Ok(autre politique)"| O["summarize_sandbox_policy(policy)"]
    C -->|"Err(_)"| P{"network_sandbox_policy().is_enabled() ?"}
    P -->|oui| Q["'custom permissions (network access enabled)'"]
    P -->|non| R["'custom permissions'"]
```

## 7. Diagramme de séquence (`create_config_summary_entries`)

```mermaid
sequenceDiagram
    participant Caller as "Appelant (ex. coder-tui)"
    participant CFG as "create_config_summary_entries"
    participant SSP as "summarize_sandbox_policy"
    participant PROT as "coder_protocol::Config"

    Caller->>CFG: create_config_summary_entries(&config, model)
    CFG->>PROT: config.permissions.legacy_sandbox_policy(cwd)
    PROT-->>CFG: SandboxPolicy
    CFG->>SSP: summarize_sandbox_policy(&policy)
    SSP-->>CFG: String
    CFG->>CFG: construit vec[(workdir,…),(model,…),(provider,…),(approval,…),(sandbox,…)]
    alt config.model_provider.wire_api == Responses
        CFG->>CFG: ajoute (reasoning effort, …)
        CFG->>CFG: ajoute (reasoning summaries, …)
    end
    CFG-->>Caller: Vec<(&'static str, String)>
```

## 8. Points d'attention

- **`summarize_permission_profile` vs `summarize_sandbox_policy`** : les deux
  fonctions couvrent le même ensemble de politiques mais avec des sources
  d'entrée différentes (`PermissionProfile` expose les `workspace_roots`
  dynamiques au moment de l'exécution, là où `SandboxPolicy` est statique).
  La duplication partielle de la logique `WorkspaceWrite` est intentionnelle
  pour permettre un filtrage différent des racines (exclusion de `cwd`).
- **Conversion `to_legacy_sandbox_policy`** : si elle échoue (profil custom
  non convertible), la fonction retombe sur `"custom permissions"` sans
  paniquer. Les appelants ne doivent pas supposer que la chaîne retournée
  est parse-able.
- **Champs de raisonnement conditionnels** : `create_config_summary_entries`
  n'ajoute `reasoning effort` et `reasoning summaries` que si
  `wire_api == WireApi::Responses`. D'autres API wire ne supportent pas ces
  champs.
- **Labels `&'static str`** : les clés de la liste retournée par
  `create_config_summary_entries` sont des `&'static str` littéraux —
  pratique pour l'affichage en TUI sans allocation supplémentaire.
- **Tests** : `mod tests` dans `sandbox_summary` couvre les quatre variantes
  de politique et le cas `workspace_roots` avec racines filtrées. Aucun test
  pour `create_config_summary_entries`.
