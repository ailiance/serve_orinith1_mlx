# coder-utils-oss

> Utilitaires partagés pour les fournisseurs de modèles OSS (LM Studio,
> Ollama) : résolution du modèle par défaut et vérification de disponibilité
> du service.

| | |
|---|---|
| **Couche** | 16 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-oss` centralise deux responsabilités partagées entre la TUI et
le moteur d'exécution pour les fournisseurs de modèles open-source locaux :

1. **Résolution du modèle par défaut** : retourne la constante `DEFAULT_OSS_MODEL`
   du fournisseur cible (LM Studio ou Ollama) à partir d'un `provider_id` string.
2. **Vérification de disponibilité** (`ensure_oss_provider_ready`) : délègue
   aux crates spécialisées les vérifications requises (modèles téléchargés,
   service joignable, API Responses supportée pour Ollama).

Ce que la crate ne fait **pas** : elle ne gère pas de connexions réseau
directement, ne télécharge pas de modèles, et ne contient aucune logique
spécifique à un fournisseur au-delà du dispatch.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-core` — type `Config` (configuration effective, passée aux
    fonctions `ensure_oss_ready` des fournisseurs).
  - `coder-lmstudio` — `DEFAULT_OSS_MODEL`, `ensure_oss_ready()`,
    `LMSTUDIO_OSS_PROVIDER_ID` (via `coder-model-provider-info`).
  - `coder-model-provider-info` — constantes `LMSTUDIO_OSS_PROVIDER_ID` et
    `OLLAMA_OSS_PROVIDER_ID`.
  - `coder-ollama` — `DEFAULT_OSS_MODEL`, `ensure_oss_ready()`,
    `ensure_responses_supported()`.
- **Dépendances externes notables** : aucune dépendance externe directe
  (toutes les dépendances sont internes au workspace).
- **Crates dépendantes** (qui l'utilisent) :
  `coder-exec`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier source. Contient les deux fonctions publiques et les tests. |
| `mod tests` | privé (`cfg(test)`) | Tests unitaires des deux fonctions (3 cas : lmstudio, ollama, inconnu). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

Aucun type propre défini dans cette crate.

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `get_default_model_for_oss_provider(provider_id: &str) -> Option<&'static str>` | **pub** | racine | Retourne `Some(DEFAULT_OSS_MODEL)` pour `LMSTUDIO_OSS_PROVIDER_ID` ou `OLLAMA_OSS_PROVIDER_ID`, `None` pour tout autre identifiant. |
| `ensure_oss_provider_ready(provider_id: &str, config: &Config) -> Result<(), std::io::Error>` | **pub** `async` | racine | Appelle les vérifications de disponibilité du fournisseur cible. Pour Ollama, appelle d'abord `ensure_responses_supported` puis `ensure_oss_ready`. Pour un `provider_id` inconnu, retourne `Ok(())` sans erreur. |

### 4.3 Constantes / statiques

Aucune constante propre (utilise les constantes des crates dépendantes).

### 4.4 API publique exportée (`pub use`)

Aucun réexport : les symboles publics sont définis directement dans `lib.rs`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_oss (lib.rs)"]
        GDM["get_default_model_for_oss_provider()"]
        EOPR["ensure_oss_provider_ready() async"]
        TESTS["mod tests (cfg(test))"]
    end

    GDM -->|"LMSTUDIO_OSS_PROVIDER_ID"| MPI["coder_model_provider_info\nLMSTUDIO_OSS_PROVIDER_ID\nOLLAMA_OSS_PROVIDER_ID"]
    GDM -->|"DEFAULT_OSS_MODEL"| LMS["coder_lmstudio::DEFAULT_OSS_MODEL"]
    GDM -->|"DEFAULT_OSS_MODEL"| OLL["coder_ollama::DEFAULT_OSS_MODEL"]

    EOPR -->|"ensure_oss_ready(config)"| LMS2["coder_lmstudio::ensure_oss_ready()"]
    EOPR -->|"ensure_responses_supported"| OLL2["coder_ollama::ensure_responses_supported()"]
    EOPR -->|"ensure_oss_ready(config)"| OLL3["coder_ollama::ensure_oss_ready()"]
    EOPR -->|"Config"| CORE["coder_core::config::Config"]
```

## 6. Diagramme de flux (`ensure_oss_provider_ready`)

```mermaid
flowchart TD
    A["ensure_oss_provider_ready(provider_id, config)"] --> B{"provider_id ?"}
    B -->|"LMSTUDIO"| C["coder_lmstudio::ensure_oss_ready(config).await"]
    C --> D{"Ok ?"}
    D -->|"non"| E["Err(io::Error::other('OSS setup failed: …'))"]
    D -->|"oui"| F["Ok(())"]
    B -->|"OLLAMA"| G["coder_ollama::ensure_responses_supported(&config.model_provider).await"]
    G --> H{"Ok ?"}
    H -->|"non"| I["Err(io::Error)"]
    H -->|"oui"| J["coder_ollama::ensure_oss_ready(config).await"]
    J --> K{"Ok ?"}
    K -->|"non"| L["Err(io::Error::other('OSS setup failed: …'))"]
    K -->|"oui"| M["Ok(())"]
    B -->|"autre"| N["Ok(()) — ignoré"]
```

## 7. Diagramme de séquence (vérification Ollama)

```mermaid
sequenceDiagram
    participant Caller as "Appelant (ex. coder-tui)"
    participant EOPR as "ensure_oss_provider_ready"
    participant OLL as "coder_ollama"

    Caller->>EOPR: ensure_oss_provider_ready("ollama", config)
    EOPR->>OLL: ensure_responses_supported(&config.model_provider)
    alt API Responses non supportée
        OLL-->>EOPR: Err(io::Error)
        EOPR-->>Caller: Err(io::Error)
    else supportée
        OLL-->>EOPR: Ok(())
        EOPR->>OLL: ensure_oss_ready(config)
        alt modèle absent ou service inaccessible
            OLL-->>EOPR: Err(e)
            EOPR-->>Caller: Err(io::Error::other("OSS setup failed: e"))
        else prêt
            OLL-->>EOPR: Ok(())
            EOPR-->>Caller: Ok(())
        end
    end
```

## 8. Points d'attention

- **Fournisseur inconnu : silencieux** : `ensure_oss_provider_ready` retourne
  `Ok(())` sans aucune vérification pour un `provider_id` non reconnu.
  Les appelants ne doivent pas supposer qu'un `Ok` implique que le fournisseur
  est effectivement disponible — uniquement qu'aucune erreur connue n'a été
  détectée.
- **Encapsulation d'erreur hétérogène** : les erreurs `coder_lmstudio` et
  `coder_ollama` sont converties en `std::io::Error` via `io::Error::other`.
  Cela unifie le type de retour mais perd l'information de type d'erreur
  original. Les appelants ne peuvent que lire le message d'erreur.
- **Ordre des appels Ollama** : `ensure_responses_supported` est appelé
  *avant* `ensure_oss_ready`. Si l'API Responses n'est pas supportée, le
  téléchargement/vérification du modèle est court-circuité. C'est une
  décision de conception qui évite d'attendre un modèle pour un service
  incompatible.
- **Tests** : les trois tests unitaires vérifient uniquement
  `get_default_model_for_oss_provider` — `ensure_oss_provider_ready` n'est
  pas testée (nécessiterait des mocks pour les services LM Studio / Ollama).
- **Pas de fournisseur configurable dynamiquement** : l'ajout d'un nouveau
  fournisseur OSS nécessite de modifier ce fichier (ajout d'un bras `match`).
  Il n'existe pas de mécanisme d'enregistrement dynamique.
