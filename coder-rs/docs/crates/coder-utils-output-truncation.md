# coder-utils-output-truncation

> Couche de troncature orientée « sortie d'outil » : applique une
> [`TruncationPolicy`] (budget en octets ou en tokens) à du texte brut ou à des
> listes de [`FunctionCallOutputContentItem`], en ajoutant un préambule de
> décompte de lignes et un marqueur de troncature lisible par le modèle.

| | |
|---|---|
| **Couche** | 4 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-output-truncation` est le point d'entrée unique pour tronquer les
sorties de l'exécution d'outils avant leur envoi au modèle de langage. Elle
résout deux problèmes distincts :

1. **Troncature de texte brut** (`formatted_truncate_text`, `truncate_text`) :
   applique la politique choisie (octets ou tokens) sur une `&str` et, si la
   troncature a lieu, préfixe le résultat par `Total output lines: N\n\n` pour
   conserver le contexte méta même quand le contenu est rogné.

2. **Troncature de listes d'items hétérogènes**
   (`formatted_truncate_text_content_items_with_policy`,
   `truncate_function_output_items_with_policy`) : opère sur des
   `Vec<FunctionCallOutputContentItem>` qui peuvent mélanger texte, images et
   contenus chiffrés. Les images et les `EncryptedContent` sont **toujours
   conservés** ; seul le texte est soumis au budget.

**Ce que la crate ne fait pas** :

- Aucun I/O fichier, réseau ou terminal.
- Aucun vrai tokenizer — l'heuristique `4 octets ≈ 1 token` vient de
  `coder-utils-string`.
- Aucune décision sur le budget à appliquer : c'est la couche appelante
  (`coder-core`, `coder-tools`, etc.) qui construit et passe la
  `TruncationPolicy`.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-protocol` — fournit `TruncationPolicy` (enum `Bytes(usize) |
    Tokens(usize)` avec méthodes `byte_budget()` / `token_budget()`) et
    `FunctionCallOutputContentItem` (enum `InputText | InputImage |
    EncryptedContent`).
  - `coder-utils-string` — fournit les algorithmes de troncature de bas niveau
    (`truncate_middle_chars`, `truncate_middle_with_token_budget`) et les
    estimateurs de tokens (`approx_token_count`, `approx_bytes_for_tokens`,
    `approx_tokens_from_byte_count`).
- **Dépendances externes notables** :
  - `pretty_assertions` (dev uniquement) — assertions de test lisibles.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-core`, `coder-core-skills`, `coder-external-agent-sessions`,
  `coder-hooks`, `coder-memories-extension`, `coder-memories-write`,
  `coder-models-manager`, `coder-tools` (8 crates).

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade publique unique : contient toutes les fonctions, réexporte `TruncationPolicy` et les estimateurs de tokens depuis les crates amont. |
| `truncate_tests` | privé (`#[cfg(test)]`) | Suite de tests unitaires (fichier `src/truncate_tests.rs`), inclus via `mod truncate_tests` gardé par `cfg(test)`. |

> La crate n'a **pas** de sous-modules privés de logique : tout le code de
> production tient dans `lib.rs` (~150 lignes).

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

Aucun type propre n'est défini dans cette crate. Les types utilisés sont tous
importés depuis `coder-protocol` et réexportés ou utilisés directement :

| Symbole | Provenance | Réexporté ? | Rôle dans la crate |
|---------|-----------|-------------|---------------------|
| `TruncationPolicy` | `coder_protocol::protocol` | **oui** (`pub use`) | Politique de troncature passée à toutes les fonctions publiques. |
| `FunctionCallOutputContentItem` | `coder_protocol::models` | non (utilisé par valeur) | Item d'une sortie d'outil : `InputText`, `InputImage`, `EncryptedContent`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `formatted_truncate_text(content: &str, policy: TruncationPolicy) -> String` | **pub** | racine | Tronque `content` selon `policy` ; si troncature, préfixe par `"Total output lines: N\n\n"`. Retourne `content.to_string()` sans modification si sous le budget. |
| `truncate_text(content: &str, policy: TruncationPolicy) -> String` | **pub** | racine | Dispatch brut : `Bytes(n)` → `truncate_middle_chars(content, n)` ; `Tokens(n)` → `truncate_middle_with_token_budget(content, n).0`. Pas de préambule. |
| `formatted_truncate_text_content_items_with_policy(items: &[FunctionCallOutputContentItem], policy: TruncationPolicy) -> (Vec<FunctionCallOutputContentItem>, Option<usize>)` | **pub** | racine | Fusionne tous les `InputText` en une seule chaîne, tronque le tout via `formatted_truncate_text`, puis reconstitue un vecteur avec le texte tronqué en tête suivi des images et `EncryptedContent` préservés. Retourne `(items.to_vec(), None)` si le budget n'est pas dépassé, sinon `(items_tronqués, Some(approx_token_count(&combined)))`. |
| `truncate_function_output_items_with_policy(items: &[FunctionCallOutputContentItem], policy: TruncationPolicy) -> Vec<FunctionCallOutputContentItem>` | **pub** | racine | Traite les items **un par un** dans l'ordre, décrémentant un budget résiduel. Chaque `InputText` est inclus entier si le coût ≤ budget restant, tronqué à ce qui reste sinon. Les `InputImage` et `EncryptedContent` passent toujours. Ajoute en fin un message `"[omitted N text items ...]"` si des items texte ont été entièrement sautés. |
| `approx_tokens_from_byte_count_i64(bytes: i64) -> i64` | **pub** | racine | Adaptateur signé : retourne `0` si `bytes ≤ 0`, sinon délègue à `approx_tokens_from_byte_count(usize)` et convertit en `i64` (sature à `i64::MAX`). Utilisé par les appelants qui manipulent des compteurs d'octets signés (ex. colonnes de BDD). |

### 4.3 Constantes / statiques

Aucune constante ni variable statique définie dans cette crate. Les constantes
de bas niveau (ex. `APPROX_BYTES_PER_TOKEN = 4`) vivent dans
`coder-utils-string`.

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `TruncationPolicy` | `coder_protocol::protocol::TruncationPolicy` |
| `approx_bytes_for_tokens` | `coder_utils_string::approx_bytes_for_tokens` |
| `approx_token_count` | `coder_utils_string::approx_token_count` |
| `approx_tokens_from_byte_count` | `coder_utils_string::approx_tokens_from_byte_count` |

> Les fonctions définies dans `lib.rs` (`formatted_truncate_text`,
> `truncate_text`, `formatted_truncate_text_content_items_with_policy`,
> `truncate_function_output_items_with_policy`,
> `approx_tokens_from_byte_count_i64`) sont **pub** sans `pub use`.
>
> `truncate_middle_chars` et `truncate_middle_with_token_budget` (de
> `coder-utils-string`) sont importées en **privé** (`use`, sans `pub use`) et
> utilisées uniquement dans `truncate_text`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_output_truncation (lib.rs)"]
        FTT["formatted_truncate_text(content, policy)"]
        TT["truncate_text(content, policy)"]
        FTTCI["formatted_truncate_text_content_items_with_policy(items, policy)"]
        TFOIWP["truncate_function_output_items_with_policy(items, policy)"]
        ATBC64["approx_tokens_from_byte_count_i64(bytes: i64)"]
        REEXPORT["pub use : TruncationPolicy<br/>approx_bytes_for_tokens<br/>approx_token_count<br/>approx_tokens_from_byte_count"]

        FTT --> TT
        FTTCI --> FTT
        TFOIWP --> TT
        ATBC64 --> APPROX_RX["approx_tokens_from_byte_count (réexport)"]
    end

    subgraph protocol["coder-protocol"]
        TP["TruncationPolicy<br/>Bytes(usize) | Tokens(usize)<br/>.byte_budget() / .token_budget()"]
        FCCI["FunctionCallOutputContentItem<br/>InputText | InputImage | EncryptedContent"]
    end

    subgraph strutil["coder-utils-string"]
        TMC["truncate_middle_chars"]
        TMTB["truncate_middle_with_token_budget"]
        ATC["approx_token_count"]
        ABT["approx_bytes_for_tokens"]
        ATBC["approx_tokens_from_byte_count"]
    end

    TT -->|"Bytes(n)"| TMC
    TT -->|"Tokens(n)"| TMTB
    FTTCI --> ATC
    TFOIWP --> ATC
    REEXPORT --> ATC
    REEXPORT --> ABT
    REEXPORT --> ATBC
    REEXPORT --> TP

    crate -.->|dépend de| protocol
    crate -.->|dépend de| strutil
```

## 6. Diagramme de flux (troncature d'une liste d'items hétérogènes)

```mermaid
flowchart TD
    A["formatted_truncate_text_content_items_with_policy(items, policy)"] --> B{"items contient au moins<br/>un InputText ?"}
    B -->|non| Z1["retourne (items.to_vec(), None)"]
    B -->|oui| C["Concatène tous les InputText<br/>séparés par '\n' → combined"]
    C --> D{"combined.len() ≤ policy.byte_budget() ?"}
    D -->|oui| Z2["retourne (items.to_vec(), None)"]
    D -->|non| E["formatted_truncate_text(&combined, policy)<br/>→ texte tronqué avec préambule 'Total output lines: N'"]
    E --> F["Construit out[0] = InputText { text: tronqué }"]
    F --> G["Ajoute InputImage et EncryptedContent depuis items<br/>(dans leur ordre d'apparition)"]
    G --> H["approx_token_count(&combined) → total_tokens"]
    H --> Z3["retourne (out, Some(total_tokens))"]
```

## 7. Diagramme de séquence (troncature item par item avec budget résiduel)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (ex. coder-tools)"
    participant API as "truncate_function_output_items_with_policy"
    participant Budget as "Budget résiduel (usize)"
    participant Trunc as "truncate_text"
    participant Out as "Vec résultat"

    Caller->>API: items=[T1, T2, Img, T3_long, T4, T5], policy=Tokens(limit)
    API->>Budget: remaining = policy.token_budget()

    loop pour chaque item
        alt item = InputText { text }
            API->>Budget: cost = approx_token_count(text)
            alt cost ≤ remaining
                API->>Out: push InputText { text.clone() }
                API->>Budget: remaining -= cost
            else cost > remaining ET remaining > 0
                API->>Trunc: truncate_text(text, Tokens(remaining))
                Trunc-->>API: snippet (peut être vide)
                alt snippet non vide
                    API->>Out: push InputText { text: snippet }
                else snippet vide
                    API->>API: omitted_text_items += 1
                end
                API->>Budget: remaining = 0
            else remaining == 0
                API->>API: omitted_text_items += 1
            end
        else item = InputImage ou EncryptedContent
            API->>Out: push item (toujours préservé)
        end
    end

    alt omitted_text_items > 0
        API->>Out: push InputText { "[omitted N text items ...]" }
    end

    API-->>Caller: Vec résultat
```

## 8. Points d'attention

- **Deux stratégies de troncature, deux comportements différents** :
  `formatted_truncate_text_content_items_with_policy` **fusionne** d'abord tous
  les `InputText` en une seule chaîne puis tronque globalement — pratique pour
  donner une vue cohérente au modèle, mais perd l'attribut de séparation entre
  items. `truncate_function_output_items_with_policy` traite les items **un par
  un** en décrémentant un budget résiduel — préserve la structure de la liste
  mais peut couper au milieu d'un item si le budget s'épuise à ce point précis.
  Les appelants doivent choisir consciemment laquelle utiliser selon le contexte.

- **Images et `EncryptedContent` hors budget** : dans les deux fonctions, les
  items non-texte ne consomment **jamais** de budget. Ils passent toujours dans
  la sortie. Cela signifie qu'une liste avec beaucoup d'images peut produire une
  sortie dont la taille réelle dépasse le budget de texte alloué.

- **`formatted_truncate_text` ajoute le préambule seulement si troncature** :
  si `content.len() <= policy.byte_budget()`, la chaîne est retournée
  *telle quelle* sans préambule `"Total output lines: N"`. Le décompte de
  lignes n'est donc présent que dans le cas tronqué — comportement à garder en
  tête côté parsing du modèle.

- **Heuristique de tokens grossière** : via `APPROX_BYTES_PER_TOKEN = 4` de
  `coder-utils-string`. Pas un vrai tokenizer. Les budgets réels peuvent être
  dépassés de l'ordre de 10-30 % selon la densité du texte (ASCII vs UTF-8
  multibyte, ponctuation).

- **`approx_tokens_from_byte_count_i64` : adaptateur i64 seulement** : cette
  fonction existe pour les appelants (typiquement des couches BDD ou calculs
  signés) qui manipulent des compteurs signés. Elle sature à 0 pour les valeurs
  négatives et à `i64::MAX` pour les dépassements — aucune panique possible.

- **Pas de doctests** (`doctest = false`) : la couverture est assurée par les
  11 tests unitaires dans `src/truncate_tests.rs`, couvrant les cas limites
  (budget < marqueur, UTF-8, items vides, items omis, `EncryptedContent`).

- **Réexport de `TruncationPolicy`** : les crates dépendantes n'ont pas besoin
  d'importer `coder-protocol` directement pour l'utiliser — elles peuvent passer
  par `coder_utils_output_truncation::TruncationPolicy`. Cela crée un couplage
  implicite entre la surface publique de cette crate et l'API de
  `coder-protocol`.
