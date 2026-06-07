# coder-utils-fuzzy-match

> Correspondance floue insensible à la casse par sous-séquence, avec gestion
> correcte des expansions Unicode (ß→ss, İ→i̇) et un score de proximité
> récompensant les correspondances préfixe et contiguës.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-fuzzy-match` expose une unique fonction `fuzzy_match` qui détermine
si une aiguille (`needle`) est une sous-séquence d'un foin (`haystack`), tout en
retournant :

- les **indices de caractères** (dans le haystack original) correspondant à
  chaque caractère de l'aiguille — utilisables directement pour la mise en
  évidence (highlighting) dans une interface TUI ;
- un **score entier** où une valeur **plus faible** indique une meilleure
  correspondance (fenêtre de dispersion minimale, bonus de -100 pour un hit
  en position 0).

L'algorithme opère sur une copie en minuscules du haystack en maintenant une
table de correspondance vers les indices originaux, ce qui garantit la
correction Unicode même quand la minusculisation expanse un caractère en
plusieurs (ex. `İ` → `i` + combining dot).

**Frontières** : la crate ne gère **pas** la présentation (rendu TUI, couleurs),
ne trie pas les résultats, et ne fait aucune I/O. Elle est destinée à être
wrappée par un composant de filtrage interactif (ex. `coder-tui`).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** : **aucune** (stdlib uniquement).
- **Crates dépendantes** (qui l'utilisent) : `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Contient intégralement l'algorithme `fuzzy_match` et les tests unitaires (`mod tests`). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

_Aucun type défini dans cette crate._

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `fuzzy_match(haystack: &str, needle: &str) -> Option<(Vec<usize>, i32)>` | **pub** | racine | Teste si `needle` est une sous-séquence de `haystack` (insensible à la casse). Retourne `Some((indices, score))` si trouvée, `None` sinon. Aiguille vide → `Some(([], i32::MAX))`. |

### 4.3 Constantes / statiques

_Aucune constante ou statique définie._

### 4.4 API publique exportée (`pub use`)

_Aucun réexport — `fuzzy_match` est définie directement à la racine._

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_fuzzy_match (lib.rs)"]
        FM["fuzzy_match(haystack, needle)"]
        TESTS["mod tests (cfg(test))"]
    end

    FM -->|"stdlib uniquement"| STDLIB["std (chars, to_lowercase)"]
    TESTS -->|"appelle"| FM

    CONSUMER["coder-tui"] -->|"utilise"| FM
```

## 6. Diagramme de flux (algorithme fuzzy_match)

```mermaid
flowchart TD
    A["fuzzy_match(haystack, needle)"] --> B{"needle vide ?"}
    B -->|oui| Z1["Some(vec![], i32::MAX)"]
    B -->|non| C["Construire lowered_chars + lowered_to_orig_char_idx\n(expansion Unicode prise en compte)"]
    C --> D["Minusculiser needle → lowered_needle"]
    D --> E["Pour chaque char nc de lowered_needle\n→ chercher nc dans lowered_chars séquentiellement"]
    E --> F{"nc trouvé ?"}
    F -->|non| Z2["None (sous-séquence absente)"]
    F -->|oui| G["Pousser lowered_to_orig_char_idx[pos] dans result_orig_indices"]
    G --> H{"Tous les chars de needle traités ?"}
    H -->|non| E
    H -->|oui| I["Calculer window = last_pos - first_pos + 1 - len(needle)"]
    I --> J["score = max(window, 0)"]
    J --> K{"first_lower_pos == 0 ?"}
    K -->|oui| L["score -= 100 (bonus préfixe)"]
    K -->|non| M["score inchangé"]
    L --> N["sort_unstable + dedup sur result_orig_indices"]
    M --> N
    N --> Z3["Some((result_orig_indices, score))"]
```

## 7. Diagramme de séquence (filtrage TUI)

```mermaid
sequenceDiagram
    participant TUI as "coder-tui (composant filtre)"
    participant FM as "fuzzy_match"
    participant Items as "Liste d'items"

    TUI->>Items: Itérer sur les candidats
    loop pour chaque item
        TUI->>FM: fuzzy_match(item, query)
        alt Some((indices, score))
            FM-->>TUI: indices + score
            TUI->>TUI: Conserver item, trier par score croissant
        else None
            FM-->>TUI: None
            TUI->>TUI: Écarter item
        end
    end
    TUI->>TUI: Rendre les items retenus avec indices mis en évidence
```

## 8. Points d'attention

- **Correction Unicode** : la gestion des expansions de minusculisation (ex. `İ`
  turc → deux caractères) est assurée par la table `lowered_to_orig_char_idx`.
  Cependant, la casse allemande `ß` → `ss` n'est **pas** reconnue en aiguille
  (test `unicode_german_sharp_s_casefold` vérifie que `fuzzy_match("straße",
  "strasse")` retourne `None`), ce qui est un comportement documenté, non un bug.
- **Déduplication des indices** : après le parcours, les indices sont triés et
  dédupliqués (`sort_unstable` + `dedup`). Cela gère le cas où la minusculisation
  d'un caractère haystack produit plusieurs positions dans `lowered_chars` pointant
  toutes vers le même index original.
- **Score négatif possible** : le score peut atteindre -100 (correspondance
  préfixe parfaite contiguë). Les consommateurs doivent traiter des valeurs
  entières signées, pas uniquement positives.
- **`unwrap_or(0)`** dans le calcul de `first_lower_pos` : sans risque par
  construction car `result_orig_indices` n'est non-vide que si au moins un hit
  a été trouvé dans `lowered_to_orig_char_idx`.
- **Pas de dépendance externe** : la crate est trivialmente portable, sans
  régression de compilation cross-platform.
