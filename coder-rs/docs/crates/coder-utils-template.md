# coder-utils-template

> Moteur de gabarits de texte strict et minimal : interpolation de
> placeholders `{{ name }}`, échappement des délimiteurs littéraux, et
> validation exhaustive (placeholders manquants, valeurs en trop, doublons)
> pour la génération de prompts et d'actifs textuels.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-template` fournit un moteur de gabarits **intentionnellement
strict** : chaque erreur de correspondance entre le gabarit et les valeurs
fournies est signalée plutôt que silencieusement ignorée. Il est conçu pour
les prompts LLM et les actifs textuels où une substitution ratée produirait
une sortie incorrecte envoyée à un modèle.

Syntaxe supportée :

- `{{ name }}` — placeholder avec espaces optionnels.
- `{{{{` — séquence d'échappement pour `{{` littéral dans le texte.
- `}}}}` — séquence d'échappement pour `}}` littéral dans le texte.

Garanties à l'exécution :

- **Analyse** : échoue sur placeholder vide, imbriqué, non terminé, ou
  délimiteur fermant non apparié.
- **Rendu** : échoue si une valeur est manquante, en trop, ou fournie en
  double.
- **Réutilisation** : un `Template` parsé peut être rendu plusieurs fois avec
  des variables différentes.

**Ce que la crate ne fait PAS** : pas de I/O, pas de boucles, pas de
conditionnelles, pas de filtres, pas de sérialisation. La logique est
intentionnellement simple pour rester auditée et prévisible.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `pretty_assertions` (dev) — assertions de test lisibles.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-goal-extension`, `coder-login`, `coder-memories-extension`,
  `coder-memories-write`, `coder-models-manager`, `coder-prompts`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Définit l'intégralité de la crate : types d'erreur (`TemplateParseError`, `TemplateRenderError`, `TemplateError`), type interne `Segment`, type public `Template`, fonction libre `render`, et fonctions privées d'analyse et de construction. |
| `tests` | privé (`#[cfg(test)]`) | Tests unitaires couvrant parse, render, erreurs et cas limites. |

> La crate est intentionnellement un seul fichier sans sous-modules.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum TemplateParseError` | **pub** | racine | Erreurs de parse : `EmptyPlaceholder { start }`, `NestedPlaceholder { start }`, `UnmatchedClosingDelimiter { start }`, `UnterminatedPlaceholder { start }`. Implémente `Display` et `Error`. Dérive `Debug`, `Clone`, `PartialEq`, `Eq`. |
| `impl fmt::Display for TemplateParseError` | **pub** | racine | Formate chaque variante avec le numéro d'octet `start`. |
| `impl Error for TemplateParseError` | **pub** | racine | Implémentation vide (pas de source). |
| `enum TemplateRenderError` | **pub** | racine | Erreurs de rendu : `DuplicateValue { name }`, `ExtraValue { name }`, `MissingValue { name }`. Implémente `Display` et `Error`. Dérive `Debug`, `Clone`, `PartialEq`, `Eq`. |
| `impl fmt::Display for TemplateRenderError` | **pub** | racine | Formate chaque variante avec le nom de la variable. |
| `impl Error for TemplateRenderError` | **pub** | racine | Implémentation vide (pas de source). |
| `enum TemplateError` | **pub** | racine | Erreur unifiée : `Parse(TemplateParseError)`, `Render(TemplateRenderError)`. Implémente `Display` et `Error`. Dérive `Debug`, `Clone`, `PartialEq`, `Eq`. |
| `impl fmt::Display for TemplateError` | **pub** | racine | Délègue à la variante interne. |
| `impl Error for TemplateError` | **pub** | racine | `source()` retourne la variante interne comme `&dyn Error`. |
| `impl From<TemplateParseError> for TemplateError` | **pub** | racine | Conversion `Self::Parse(value)`. |
| `impl From<TemplateRenderError> for TemplateError` | **pub** | racine | Conversion `Self::Render(value)`. |
| `enum Segment` | privé | racine | Représentation intermédiaire après parsing : `Literal(String)` ou `Placeholder(String)`. Dérive `Debug`, `Clone`, `PartialEq`, `Eq`. |
| `struct Template` | **pub** | racine | Gabarit parsé et réutilisable : `placeholders: BTreeSet<String>` (dédupliqués, triés), `segments: Vec<Segment>` (séquence d'éléments littéraux et placeholders). Dérive `Debug`, `Clone`, `PartialEq`, `Eq`. |
| `impl Template` | **pub** | racine | `parse`, `placeholders`, `render` (voir §4.2). |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `Template::parse(source: &str) -> Result<Self, TemplateParseError>` | **pub** | racine | Analyse le gabarit caractère par caractère. Reconnaît `{{{{`, `}}}}`, `{{...}}` et `}}` isolé. Construit `placeholders` (BTreeSet, dédupliqués) et `segments` (Vec alternant littéraux et placeholders). |
| `Template::placeholders(&self) -> impl ExactSizeIterator<Item = &str>` | **pub** | racine | Itère sur les noms de placeholder triés (ordre BTreeSet). |
| `Template::render<I, K, V>(&self, variables: I) -> Result<String, TemplateRenderError>` | **pub** | racine | Construit la map de variables, vérifie l'absence de valeurs manquantes et en trop, puis concatène les segments. Générique sur tout itérable `(K, V)` avec `K: AsRef<str>`, `V: AsRef<str>`. |
| `render<I, K, V>(template: &str, variables: I) -> Result<String, TemplateError>` | **pub** | racine | Raccourci one-shot : `Template::parse(template)?.render(variables).map_err(Into::into)`. |
| `push_literal(segments: &mut Vec<Segment>, literal: &str)` | privé | racine | Ajoute `literal` au dernier segment littéral existant (fusion), ou crée un nouveau `Segment::Literal`. No-op si `literal` est vide. |
| `parse_placeholder(source: &str, start: usize) -> Result<(String, usize), TemplateParseError>` | privé | racine | Extrait le nom du placeholder (trimé) à partir de `start` (position de `{{`). Retourne `(nom, curseur_après_}}`). Échoue sur placeholder vide, imbriqué ou non terminé. |
| `build_variable_map<I, K, V>(variables: I) -> Result<BTreeMap<String, String>, TemplateRenderError>` | privé | racine | Construit une `BTreeMap` à partir de l'itérable ; retourne `DuplicateValue` si un nom apparaît deux fois. |

### 4.3 Constantes / statiques

Aucune constante ni statique.

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` : tous les symboles publics sont définis directement à la
racine de la crate.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_template (lib.rs)"]
        subgraph errors["Types d'erreur"]
            TPE["TemplateParseError\n(EmptyPlaceholder, NestedPlaceholder,\nUnmatchedClosingDelimiter,\nUnterminatedPlaceholder)"]
            TRE["TemplateRenderError\n(DuplicateValue, ExtraValue, MissingValue)"]
            TE["TemplateError\n(Parse | Render)"]
        end
        subgraph core["Noyau"]
            SEG["Segment (privé)\n(Literal | Placeholder)"]
            TPL["struct Template\n(placeholders: BTreeSet\nsegments: Vec Segment)"]
        end
        subgraph fns["Fonctions"]
            PARSE["Template::parse"]
            RENDER["Template::render"]
            RFREE["render (libre)"]
            PUSHL["push_literal (privé)"]
            PARSEPH["parse_placeholder (privé)"]
            BUILDVM["build_variable_map (privé)"]
        end
        TE --> TPE
        TE --> TRE
        PARSE --> SEG
        PARSE --> PARSEPH
        PARSE --> PUSHL
        RENDER --> BUILDVM
        RENDER --> TRE
        RFREE --> PARSE
        RFREE --> RENDER
        RFREE --> TE
        TPL --> SEG
    end

    BUILDVM -->|"BTreeMap"| STD["std::collections::BTreeMap"]
    TPL -->|"BTreeSet"| STD2["std::collections::BTreeSet"]
```

## 6. Diagramme de flux (Template::parse)

```mermaid
flowchart TD
    A["Template::parse(source)"] --> B["cursor = 0, literal_start = 0"]
    B --> LOOP{"cursor < source.len() ?"}
    LOOP -->|non| END["push_literal(source[literal_start..])\n→ Ok(Template)"]
    LOOP -->|oui| C{"rest commence par ?"}
    C -->|"{{{{  (4 chars)"| D["push_literal(accumulé)\npush_literal('{{')\ncursor += 4\nliteral_start = cursor"]
    D --> LOOP
    C -->|"}}}}  (4 chars)"| E["push_literal(accumulé)\npush_literal('}}')\ncursor += 4\nliteral_start = cursor"]
    E --> LOOP
    C -->|"{{  (2 chars)"| F["push_literal(accumulé)\nparse_placeholder(source, cursor)"]
    F --> G{"Ok(nom, next) ?"}
    G -->|"Err"| ERR1["retourne Err(TemplateParseError)"]
    G -->|"Ok"| H["placeholders.insert(nom)\nsegments.push(Placeholder)\ncursor = next\nliteral_start = cursor"]
    H --> LOOP
    C -->|"}}  (2 chars)"| ERR2["retourne Err(UnmatchedClosingDelimiter)"]
    C -->|"autre"| I["cursor += ch.len_utf8()"]
    I --> LOOP
```

## 7. Diagramme de séquence (cycle complet parse → render)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (ex. coder-prompts)"
    participant TPL as "Template::parse"
    participant SEG as "Vec Segment"
    participant REND as "Template::render"
    participant MAP as "build_variable_map"

    Caller->>TPL: Template::parse("Hello, {{ name }}!")
    TPL->>SEG: push Literal("Hello, ")
    TPL->>SEG: push Placeholder("name")
    TPL->>SEG: push Literal("!")
    TPL-->>Caller: Ok(Template { placeholders: {name}, segments: [...] })

    Caller->>REND: template.render([("name", "Coder")])
    REND->>MAP: build_variable_map([("name", "Coder")])
    MAP-->>REND: Ok(BTreeMap { "name" -> "Coder" })
    REND->>REND: vérifie placeholders manquants (aucun)
    REND->>REND: vérifie valeurs en trop (aucune)
    loop pour chaque segment
        alt Literal("Hello, ")
            REND->>REND: rendered.push_str("Hello, ")
        else Placeholder("name")
            REND->>MAP: variables.get("name") -> "Coder"
            REND->>REND: rendered.push_str("Coder")
        else Literal("!")
            REND->>REND: rendered.push_str("!")
        end
    end
    REND-->>Caller: Ok("Hello, Coder!")
```

## 8. Points d'attention

- **Strictesse intentionnelle sur les valeurs en trop** : contrairement à la
  plupart des moteurs de gabarits qui ignorent silencieusement les variables
  non utilisées, cette crate retourne `ExtraValue`. C'est un choix explicite
  pour éviter les erreurs de typo de clé dans les prompts (ex. `"naem"` au
  lieu de `"name"`).

- **BTreeSet et BTreeMap** : les placeholders et la map de variables utilisent
  des structures ordonnées (`BTree*`) plutôt que `Hash*`. Cela garantit un
  ordre déterministe dans les messages d'erreur et les itérations, important
  pour la reproductibilité des tests.

- **Fusion des littéraux adjacents dans `push_literal`** : si deux segments
  littéraux consécutifs apparaissent (ex. escape `{{{{` suivi d'un texte), ils
  sont fusionnés dans un seul `Segment::Literal`. Réduit l'allocation et
  simplifie le rendu.

- **Cursor en octets, non en `char`** : `Template::parse` avance `cursor` en
  octets (`ch.len_utf8()`) et `start` dans les erreurs est un **offset en
  octets**. Les appelants qui affichent ces positions doivent en tenir compte
  pour les sources multi-octets (non-ASCII).

- **Pas de validation du nom de placeholder** : `parse_placeholder` accepte
  n'importe quel contenu non vide entre `{{` et `}}` (espaces trimmés). Des
  noms contenant des espaces internes, des chiffres seuls, ou des caractères
  spéciaux sont syntaxiquement valides. La cohérence est vérifiée au moment du
  rendu, pas du parse.

- **Pas de doctests** (`doctest = false`) : la couverture vient des `mod tests`
  dans `lib.rs`. Le README existant contient des exemples de code, mais ils
  ne sont pas compilés par `cargo test --doc`.

- **README existant obsolète** : le README dans `utils/template/README.md`
  référence `codex_utils_template` (nom de crate incorrect — c'est
  `coder_utils_template`). Ce n'est pas un point d'attention pour la
  documentation, mais pour la mise à jour éventuelle du README.
