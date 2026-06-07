# coder-utils-json-to-toml

> Conversion récursive d'une valeur `serde_json::Value` en `toml::Value`
> sémantiquement équivalente, en une seule fonction pure sans état.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne workspace) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-json-to-toml` expose une unique fonction `json_to_toml` qui
effectue une conversion structurelle récursive :

| JSON | TOML |
|------|------|
| `Null` | `String("")` — TOML n'a pas de null |
| `Bool` | `Boolean` |
| `Number` (entier i64) | `Integer` |
| `Number` (flottant f64) | `Float` |
| `Number` (hors gamme) | `String` (représentation décimale) |
| `String` | `String` |
| `Array` | `Array` (récursif) |
| `Object` | `Table` (récursif) |

**Frontières** : la crate ne fait aucune I/O, ne gère pas la
sérialisation/désérialisation depuis des fichiers, et ne valide pas les
contraintes TOML (ex. tableaux hétérogènes — techniquement invalides en TOML
strict mais produits si l'entrée JSON l'est).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `serde_json` — type source `serde_json::Value`.
  - `toml` — type cible `toml::Value` et `toml::value::Table`.
  - `pretty_assertions` (dev).
- **Crates dépendantes** (qui l'utilisent) :
  `coder-app-server`, `coder-mcp-server`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Contient `json_to_toml` (pub) et `mod tests` avec 5 cas de test. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

_Aucun type propre — utilise `serde_json::Value` et `toml::Value`._

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `json_to_toml(v: JsonValue) -> TomlValue` | **pub** | racine | Convertit récursivement un `serde_json::Value` en `toml::Value`. Consomme la valeur (ownership). |

### 4.3 Constantes / statiques

_Aucune._

### 4.4 API publique exportée (`pub use`)

_Aucun réexport — `json_to_toml` est définie directement à la racine._

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_json_to_toml (lib.rs)"]
        J2T["json_to_toml(JsonValue) -> TomlValue\n(récursif)"]
        TESTS["mod tests (cfg(test))"]
    end

    SJ["serde_json::Value"] --> J2T
    TV["toml::Value + toml::value::Table"] --> J2T

    subgraph consumers["Crates dépendantes"]
        AS["coder-app-server"]
        MCP["coder-mcp-server"]
    end
    consumers --> J2T
```

## 6. Diagramme de flux (json_to_toml — correspondance des variantes)

```mermaid
flowchart TD
    A["json_to_toml(v: JsonValue)"] --> MATCH{"match v"}
    MATCH -->|"Null"| R1["TomlValue::String(String::new())"]
    MATCH -->|"Bool(b)"| R2["TomlValue::Boolean(b)"]
    MATCH -->|"Number(n)"| N{"n.as_i64() ?"}
    N -->|"Some(i)"| R3["TomlValue::Integer(i)"]
    N -->|"None → n.as_f64() ?"| F{"Some(f) ?"}
    F -->|"Some(f)"| R4["TomlValue::Float(f)"]
    F -->|"None"| R5["TomlValue::String(n.to_string())"]
    MATCH -->|"String(s)"| R6["TomlValue::String(s)"]
    MATCH -->|"Array(arr)"| R7["TomlValue::Array(\narr.into_iter().map(json_to_toml).collect())"]
    MATCH -->|"Object(map)"| R8["TomlValue::Table(\nmap.into_iter().map((k,v)→(k, json_to_toml(v))).collect())"]
```

## 7. Diagramme de séquence (conversion d'un objet JSON imbriqué)

```mermaid
sequenceDiagram
    participant Caller as "Appelant (ex. coder-app-server)"
    participant J2T as "json_to_toml"

    Caller->>J2T: json_to_toml(Object {"outer": {"inner": 2}})
    J2T->>J2T: match Object → iter sur entries
    J2T->>J2T: json_to_toml(Object {"inner": 2})
    J2T->>J2T: match Object → iter sur entries
    J2T->>J2T: json_to_toml(Number(2)) → Integer(2)
    J2T-->>J2T: Table {"inner": Integer(2)}
    J2T-->>J2T: Table {"outer": Table {"inner": Integer(2)}}
    J2T-->>Caller: TomlValue::Table(...)
```

## 8. Points d'attention

- **`Null` → `String("")`** : TOML ne supporte pas la valeur nulle. Ce choix
  de mappage (chaîne vide) est arbitraire mais silencieux — aucune erreur n'est
  propagée. Les consommateurs doivent en être conscients s'ils reçoivent des
  données JSON avec des `null`.
- **Tableaux hétérogènes** : TOML 1.0 interdit les tableaux dont les éléments
  n'ont pas le même type. La fonction ne valide pas cela — si l'entrée JSON est
  `[1, "a", true]`, le `TomlValue::Array` produit sera techniquement invalide
  pour un sérialiseur TOML strict.
- **Nombres hors gamme** : les nombres JSON non représentables en `i64` ni `f64`
  (très rares en pratique, ex. entiers > 2⁶³) sont repliés en `String`. Ce cas
  de fallback est silencieux.
- **Pas de `[lints]` workspace dans le Cargo.toml** — la crate déclare bien
  `[lints] workspace = true` mais sans `[lib] name`, ce qui utilise le nom de
  package par défaut (snake_case automatique).
