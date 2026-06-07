# coder-utils-elapsed

> Formatage compact et lisible d'une durée (`std::time::Duration`) en chaîne
> humaine : millisecondes, secondes avec deux décimales, ou minutes et secondes.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne ni externe) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-elapsed` expose une unique fonction publique `format_duration` qui
convertit un `std::time::Duration` en une chaîne compacte selon trois paliers :

| Condition | Format | Exemple |
|-----------|--------|---------|
| `< 1 000 ms` | `{N}ms` | `250ms` |
| `1 000 ms ≤ t < 60 000 ms` | `{N.NN}s` | `1.50s` |
| `≥ 60 000 ms` | `{M}m {SS}s` (secondes 0-paddées) | `1m 15s` |

La fonction ne dépend **d'aucune crate externe ni interne** — stdlib uniquement.

**Frontières** : la crate ne gère pas les durées négatives (la conversion
`as_millis() as i64` peut déborder pour des `Duration` dépassant ~290 ans —
cas non documenté), ne formate pas les heures, et ne localise pas les unités.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** : **aucune** (stdlib uniquement).
- **Crates dépendantes** (qui l'utilisent) : `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | `format_duration` (pub) et `format_elapsed_millis` (privée), plus `mod tests` avec 4 tests de paliers. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

_Aucun type défini._

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `format_duration(duration: Duration) -> String` | **pub** | racine | Convertit `Duration` en millisecondes (`as_millis() as i64`) puis délègue à `format_elapsed_millis`. |
| `format_elapsed_millis(millis: i64) -> String` | privé | racine | Logique de formatage par paliers (`< 1000`, `< 60_000`, `≥ 60_000`). |

### 4.3 Constantes / statiques

_Aucune — les seuils `1_000` et `60_000` sont des littéraux inline._

### 4.4 API publique exportée (`pub use`)

_Aucun réexport._

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_elapsed (lib.rs)"]
        FD["format_duration(Duration) pub"]
        FEM["format_elapsed_millis(i64) privé"]
        TESTS["mod tests (cfg(test))"]
        FD --> FEM
    end

    STD["std::time::Duration"] --> FD
    CONSUMER["coder-tui"] --> FD
```

## 6. Diagramme de flux (format_elapsed_millis)

```mermaid
flowchart TD
    A["format_elapsed_millis(millis: i64)"] --> B{"millis < 1000 ?"}
    B -->|oui| R1["format!(\"{millis}ms\")"]
    B -->|non| C{"millis < 60000 ?"}
    C -->|oui| R2["format!(\"{:.2}s\", millis / 1000.0)"]
    C -->|non| D["minutes = millis / 60000\nseconds = (millis % 60000) / 1000"]
    D --> R3["format!(\"{minutes}m {seconds:02}s\")"]
```

## 7. Diagramme de séquence (affichage TUI d'une durée de tâche)

```mermaid
sequenceDiagram
    participant TUI as "coder-tui (rendu)"
    participant FD as "format_duration"
    participant FEM as "format_elapsed_millis"

    TUI->>FD: format_duration(elapsed)
    FD->>FD: duration.as_millis() as i64 → millis
    FD->>FEM: format_elapsed_millis(millis)
    FEM-->>FD: String formatée
    FD-->>TUI: String (ex. "1m 15s")
    TUI->>TUI: Afficher dans le widget de progression
```

## 8. Points d'attention

- **Cast `as_millis() as i64`** : `Duration::as_millis()` retourne `u128`. Le
  cast vers `i64` peut déborder (wrapping) pour des durées supérieures à ~292
  ans. En pratique, les durées Coder sont de l'ordre des minutes, ce risque est
  théorique mais non documenté dans le code.
- **Pas d'heures** : les durées ≥ 60 minutes sont formatées `60m 00s`,
  `120m 30s`, etc. — il n'y a pas de palier heures. Le test
  `test_format_duration_one_hour_has_space` documente ce comportement.
- **`59_999 ms` → `60.00s`** : la division flottante arrondit vers le haut,
  produisant `60.00s` au lieu de `59.99s`. Ce comportement de bord est testé
  et intentionnel.
- **Crate ultra-légère** : aucune dépendance, aucun type. Si la TUI avait besoin
  de personnaliser le format, une fonction de formatage avec options serait
  nécessaire (breaking change sur l'API actuelle).
