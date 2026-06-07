# coder-experimental-api-macros

> Crate proc-macro fournissant le dérivé `ExperimentalApi` : génère automatiquement
> l'implémentation du trait `experimental_api::ExperimentalApi` et la constante
> `EXPERIMENTAL_FIELDS` pour annoter les champs ou variantes « expérimentaux » d'un
> type, avec enregistrement statique via `inventory`.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | proc-macro |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false`) |

---

## 1. Rôle et responsabilité

`coder-experimental-api-macros` est une crate proc-macro pure. Elle expose un
unique dérivé `#[derive(ExperimentalApi)]` qui, placé sur un `struct` ou un `enum`,
génère le code Rust suivant à la compilation :

1. **`impl ExperimentalApi for T`** — méthode `experimental_reason(&self) ->
   Option<&'static str>` qui retourne la raison expérimentale dès qu'un champ/
   variante marqué `#[experimental("…")]` est « présent » (non-`None`, non-vide,
   non-`false`, selon le type).
2. **`T::EXPERIMENTAL_FIELDS`** — tableau statique de `ExperimentalField` listant
   les champs expérimentaux du type (nom sérialisé JSON + raison).
3. **`inventory::submit!`** — enregistrement de chaque `ExperimentalField` dans le
   registre global `inventory`, pour permettre l'introspection exhaustive à
   l'exécution.

**Attributs reconnus :**
- `#[experimental("raison")]` sur un champ/variante : marqueur direct.
- `#[experimental(nested)]` sur un champ : délégation récursive à
  `ExperimentalApi::experimental_reason` du champ.

**Frontières :**
- Ne supporte pas les `union` (erreur de compilation).
- Ne génère **pas** de sérialisation ni de logique métier.
- Suppose que la crate appelante expose `crate::experimental_api::ExperimentalApi`,
  `crate::experimental_api::ExperimentalField`, et `inventory` dans son espace de
  noms (chemin codé en dur dans le code généré).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `proc-macro2 = "1"` — représentation de TokenStream manipulable hors du
    contexte `proc_macro`.
  - `quote = "1"` — interpolation quasi-quotée de code Rust généré.
  - `syn = { version = "2", features = ["full", "extra-traits"] }` — parsing complet
    de l'AST Rust en entrée du dérivé.
- **Crates dépendantes** (qui l'utilisent) : `coder-app-server-protocol`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Point d'entrée unique : définit le proc-macro `derive_experimental_api` et toutes les fonctions d'aide privées. Pas de sous-modules. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

Aucun type défini dans la crate — c'est une proc-macro pure qui ne déclare que
des fonctions.

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `derive_experimental_api(input: TokenStream) -> TokenStream` | **pub** (`#[proc_macro_derive(ExperimentalApi, attributes(experimental))]`) | racine | Point d'entrée du dérivé : dispatche vers `derive_for_struct` ou `derive_for_enum` selon la forme du type ; émet une erreur de compilation pour les unions. |
| `derive_for_struct(input: &DeriveInput, data: &DataStruct) -> TokenStream` | privé | racine | Génère `EXPERIMENTAL_FIELDS`, `inventory::submit!` et `impl ExperimentalApi` pour un `struct` (champs nommés, tuple struct, ou unit). |
| `derive_for_enum(input: &DeriveInput, data: &DataEnum) -> TokenStream` | privé | racine | Génère `impl ExperimentalApi` pour un `enum` : chaque variante retourne `Some(raison)` ou `None`. |
| `experimental_reason(attrs: &[Attribute]) -> Option<LitStr>` | privé | racine | Extrait la raison expérimentale d'une liste d'attributs en cherchant `#[experimental("…")]`. |
| `experimental_reason_attr(attr: &Attribute) -> Option<LitStr>` | privé | racine | Vérifie qu'un `Attribute` est `#[experimental("…")]` et parse le `LitStr` argument. |
| `has_nested_experimental(field: &Field) -> bool` | privé | racine | Retourne `true` si le champ porte `#[experimental(nested)]`. |
| `experimental_nested_attr(attr: &Attribute) -> bool` | privé | racine | Vérifie qu'un attribut est `#[experimental(nested)]` (identifiant `nested`). |
| `field_serialized_name(field: &Field) -> Option<String>` | privé | racine | Retourne le nom sérialisé JSON d'un champ nommé (conversion snake_case → camelCase). |
| `snake_to_camel(s: &str) -> String` | privé | racine | Convertit une chaîne `snake_case` en `camelCase` (premier char de chaque segment après `_` mis en majuscule). |
| `experimental_presence_expr(field: &Field, tuple_struct: bool) -> Option<proc_macro2::TokenStream>` | privé | racine | Génère l'expression de présence pour un champ nommé (délègue à `presence_expr_for_access`). Retourne `None` pour les tuple structs. |
| `index_presence_expr(index: usize, ty: &Type) -> proc_macro2::TokenStream` | privé | racine | Génère l'expression de présence pour un champ de tuple struct indexé (délègue à `presence_expr_for_access`). |
| `presence_expr_for_access(access: proc_macro2::TokenStream, ty: &Type) -> proc_macro2::TokenStream` | privé | racine | Sélectionne l'expression de présence selon le type : `Option` → `.is_some()`, `Vec`/`HashMap`/`BTreeMap` → `!.is_empty()`, `bool` → valeur brute, sinon `true`. |
| `option_inner(ty: &Type) -> Option<&Type>` | privé | racine | Retourne le type intérieur si `ty` est `Option<T>`, `None` sinon. |
| `is_vec_like(ty: &Type) -> bool` | privé | racine | Retourne `true` si le dernier segment de chemin du type est `Vec`. |
| `is_map_like(ty: &Type) -> bool` | privé | racine | Retourne `true` si le dernier segment est `HashMap` ou `BTreeMap`. |
| `is_bool(ty: &Type) -> bool` | privé | racine | Retourne `true` si le dernier segment est `bool`. |
| `type_last_ident(ty: &Type) -> Option<Ident>` | privé | racine | Extrait l'identifiant du dernier segment de chemin d'un `Type::Path`. |

### 4.3 Constantes / statiques

Aucune constante ou statique définie dans cette crate.

### 4.4 API publique exportée (`pub use`)

Aucun réexport — la crate n'expose qu'un seul item public : le proc-macro
`ExperimentalApi`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder-experimental-api-macros (lib.rs)"]
        ENTRY["derive_experimental_api\n#[proc_macro_derive]"]
        STRUCT["derive_for_struct"]
        ENUM["derive_for_enum"]
        HELPERS["Helpers d'analyse\nexperimental_reason\nhas_nested_experimental\nfield_serialized_name\nsnake_to_camel"]
        PRESENCE["Helpers de présence\npresence_expr_for_access\noption_inner / is_vec_like\nis_map_like / is_bool\ntype_last_ident"]
        ENTRY --> STRUCT
        ENTRY --> ENUM
        STRUCT --> HELPERS
        STRUCT --> PRESENCE
        ENUM --> HELPERS
    end

    SYN["syn (parsing AST)"] -.-> ENTRY
    QUOTE["quote (génération code)"] -.-> STRUCT
    QUOTE -.-> ENUM
    PM2["proc-macro2 (TokenStream)"] -.-> STRUCT

    CALLSITE["coder-app-server-protocol\n(utilise #[derive(ExperimentalApi)])"] -->|"appel au dérivé"| ENTRY
    CALLSITE -->|"crate::experimental_api::ExperimentalApi"| GENCODE["code généré\nimpl ExperimentalApi\nEXPERIMENTAL_FIELDS\ninventory::submit!"]
```

## 6. Diagramme de flux (expansion du dérivé sur un struct)

```mermaid
flowchart TD
    A["#[derive(ExperimentalApi)] sur T"] --> B["parse_macro_input! -> DeriveInput"]
    B --> C{"Data::Struct ?"}
    C -->|oui| D["derive_for_struct"]
    C -->|"Data::Enum"| E["derive_for_enum"]
    C -->|"Data::Union"| F["syn::Error -> erreur de compilation"]

    D --> G{"Fields::Named ?"}
    G -->|oui| H["Pour chaque champ nommé"]
    G -->|"Fields::Unnamed"| I["Pour chaque champ indexé"]
    G -->|"Fields::Unit"| J["vecs vides"]

    H --> K{"#[experimental(raison)] ?"}
    K -->|oui| L["presence_expr_for_access\n-> check de présence"]
    K -->|"#[experimental(nested)]"| M["délégation récursive\nexperimental_reason"]
    K -->|aucun| N["ignoré"]

    L --> O["push check dans checks"]
    L --> P["push ExperimentalField"]
    L --> Q["push inventory::submit!"]

    J --> R["génère impl ExperimentalApi\nEXPERIMENTAL_FIELDS = liste\ninventory::submit! x N"]
    O --> R
    P --> R
    Q --> R
```

## 7. Diagramme de séquence (utilisation à la compilation et à l'exécution)

```mermaid
sequenceDiagram
    participant Dev as Développeur
    participant Rustc as rustc
    participant Macro as derive_experimental_api
    participant Runtime as coder-app-server-protocol

    Dev->>Rustc: cargo build (crate avec #[derive(ExperimentalApi)])
    Rustc->>Macro: TokenStream du type annoté
    Macro->>Macro: parse_macro_input! -> DeriveInput
    Macro->>Macro: derive_for_struct / derive_for_enum
    Macro->>Macro: analyser champs : experimental_reason / has_nested_experimental
    Macro->>Macro: générer checks de présence (presence_expr_for_access)
    Macro->>Macro: générer inventory::submit! par champ expérimental
    Macro-->>Rustc: TokenStream expandé (impl + FIELDS + submits)
    Rustc->>Runtime: compilation du code généré

    Runtime->>Runtime: appel experimental_reason(&self)
    Runtime->>Runtime: évaluation séquentielle des checks de présence
    Runtime-->>Runtime: Some("raison") ou None

    Runtime->>Runtime: inventory::iter::<ExperimentalField>()
    Runtime-->>Runtime: liste exhaustive de tous les champs expérimentaux enregistrés
```

## 8. Points d'attention

- **Couplage fort au chemin `crate::experimental_api`** : le code généré utilise
  en dur les chemins `crate::experimental_api::ExperimentalApi` et
  `crate::experimental_api::ExperimentalField`. Si la crate appelante ne définit
  pas exactement ces chemins, la compilation échoue. C'est un contrat implicite
  non documenté dans la signature du dérivé.
- **`inventory` supposé disponible** : le code émet `::inventory::submit!` ; la
  crate appelante doit avoir `inventory` dans ses dépendances. Absence →
  erreur de compilation.
- **Pas de support `union`** : les unions Rust (rares) déclenchent une erreur
  `syn::Error::new_spanned` transformée en erreur de compilation propre.
- **Nom sérialisé = camelCase automatique** : `field_serialized_name` applique
  `snake_to_camel` sans tenir compte d'éventuels attributs `#[serde(rename)]`.
  Si un champ a un nom sérialisé différent, la correspondance sera incorrecte.
- **Heuristique de présence** : `presence_expr_for_access` considère `bool`,
  `Option`, `Vec`, `HashMap`, `BTreeMap` par nom de type uniquement (dernier
  segment de chemin). Un alias de type ou un wrapper ne sera pas reconnu.
- **`tuple_struct: bool` inutilisé** : le paramètre `tuple_struct` dans
  `experimental_presence_expr` retourne toujours `None` quand `true`, rendant
  les champs de tuple struct avec `#[experimental]` systématiquement détectés
  comme « présents » (`true` fallback dans `presence_expr_for_access`). C'est
  le comportement voulu (tuple struct → valeur toujours présente).
- **Tests désactivés** (`test = false`) : aucun test unitaire dans la crate
  elle-même. La validation se fait par les tests de `coder-app-server-protocol`.
- **`DefaultHasher` non utilisé ici** : à ne pas confondre avec la crate
  `coder-skills` qui l'utilise pour ses empreintes.
