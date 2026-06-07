# coder-context-fragments

> Définit les primitives de **fragments de contexte** injectables dans la
> conversation LLM : un trait central (`ContextualUserFragment`), un mécanisme
> de reconnaissance par marqueurs (`FragmentRegistration`), et deux
> implémentations concrètes pour le contexte additionnel utilisateur/développeur.

| | |
|---|---|
| **Couche** | 4 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-context-fragments` fournit le **modèle de fragment de contexte** utilisé
par l'ensemble de la chaîne de traitement de la conversation. Un fragment est un
morceau de texte structuré (avec ou sans balises XML) injecté dans les messages
envoyés au modèle de langage sous la forme d'un `ResponseItem` ou d'un
`ResponseInputItem`.

La crate s'articule autour de trois responsabilités :

1. **Contrat d'un fragment** (`ContextualUserFragment`) : définit comment un
   fragment se déclare (rôle, marqueurs de début/fin, corps), comment il se
   sérialise en `ResponseItem` / `ResponseInputItem`, et comment il peut être
   reconnu dans un texte existant.
2. **Reconnaissance sans instanciation** (`FragmentRegistration` +
   `FragmentRegistrationProxy`) : permet au code de filtrage de détecter des
   fragments injectés sans avoir à instancier le type concret.
3. **Fragments concrets** (`AdditionalContextUserFragment`,
   `AdditionalContextDeveloperFragment`) : encapsulent une paire `(clé, valeur)`
   de contexte additionnel, tronquent la valeur à un budget de 1 000 tokens, et
   la sérialisent selon la convention XML `<external_clé>…</external_clé>` (rôle
   `"user"`) ou `<clé>…</clé>` (rôle `"developer"`).

**Frontières** : la crate ne gère **pas** l'envoi effectif des messages au LLM,
la lecture de fichiers ou de ressources système, ni le routage de conversation.
Elle ne contient aucune I/O et aucun état global mutable.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-protocol` — fournit les types `ContentItem`, `ResponseInputItem` et
    `ResponseItem` utilisés pour construire les messages LLM.
  - `coder-utils-string` — fournit `truncate_middle_with_token_budget` pour
    limiter la taille de la valeur de contexte.
- **Dépendances externes notables** : aucune (uniquement le standard Rust et les
  deux crates internes ci-dessus).
- **Crates dépendantes** (qui l'utilisent) :
  `coder-core`, `coder-core-skills`, `coder-extension-api`, `coder-prompts`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade : déclare les deux modules privés, réexporte les 5 symboles publics. |
| `fragment` | privé (`mod fragment`) | Trait `ContextualUserFragment`, struct `FragmentRegistrationProxy<T>`, trait `FragmentRegistration`, et fonction utilitaire `matches_marked_text`. |
| `additional_context` | privé (`mod additional_context`) | Structs `AdditionalContextUserFragment` et `AdditionalContextDeveloperFragment` avec leurs impls de `ContextualUserFragment`, plus les fonctions privées de formatage du corps. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `trait ContextualUserFragment` | **pub** | `fragment` | Contrat principal d'un fragment injectable : rôle, marqueurs, corps, rendu, conversion en `ResponseItem` / `ResponseInputItem`. |
| `trait FragmentRegistration` | **pub** | `fragment` | Trait objet (`Sync`) permettant de reconnaître un fragment par son texte rendu sans instancier le type concret. Méthode unique : `matches_text`. |
| `struct FragmentRegistrationProxy<T>` | **pub** | `fragment` | Wrapper générique sur un type `T: ContextualUserFragment` implémentant `FragmentRegistration` ; contient un `PhantomData<fn() -> T>` pour être constructible en `const`. |
| `impl<T> FragmentRegistration for FragmentRegistrationProxy<T>` | **pub** (impl trait) | `fragment` | Délègue `matches_text` à `T::matches_text`. |
| `impl<T> Default for FragmentRegistrationProxy<T>` | **pub** (impl trait) | `fragment` | Appelle `Self::new()`. |
| `struct AdditionalContextUserFragment` | **pub** | `additional_context` | Fragment de contexte additionnel pour le rôle `"user"` ; champs privés `key: String` et `value: String`. Dérive `Debug`, `Clone`, `PartialEq`, `Eq`. |
| `impl AdditionalContextUserFragment` | **pub** (impl) | `additional_context` | Méthode de construction `new(key, value)`. |
| `impl ContextualUserFragment for AdditionalContextUserFragment` | **pub** (impl trait) | `additional_context` | Rôle `"user"`, marqueurs `("<external_", ">")`, corps formaté `clé>valeur_tronquée</external_clé`, détection personnalisée via `matches_text`. |
| `struct AdditionalContextDeveloperFragment` | **pub** | `additional_context` | Fragment de contexte additionnel pour le rôle `"developer"` ; champs privés `key: String` et `value: String`. Dérive `Debug`, `Clone`, `PartialEq`, `Eq`. |
| `impl AdditionalContextDeveloperFragment` | **pub** (impl) | `additional_context` | Méthode de construction `new(key, value)`. |
| `impl ContextualUserFragment for AdditionalContextDeveloperFragment` | **pub** (impl trait) | `additional_context` | Rôle `"developer"`, marqueurs vides `("", "")` (fragment non marqué), corps formaté `<clé>valeur_tronquée</clé>`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `FragmentRegistrationProxy::<T>::new() -> Self` | **pub** `const fn` | `fragment` | Construit un proxy par défaut (pas de données runtime). |
| `ContextualUserFragment::role(&self) -> &'static str` | **pub** (trait) | `fragment` | Retourne le rôle du message LLM (`"user"` ou `"developer"`). |
| `ContextualUserFragment::markers(&self) -> (&'static str, &'static str)` | **pub** (trait) | `fragment` | Retourne `(marqueur_début, marqueur_fin)` pour ce fragment-instance. |
| `ContextualUserFragment::body(&self) -> String` | **pub** (trait) | `fragment` | Retourne le corps textuel du fragment (sans marqueurs). |
| `ContextualUserFragment::type_markers() -> (&'static str, &'static str)` | **pub** (trait, `where Self: Sized`) | `fragment` | Variante de niveau type pour obtenir les marqueurs sans instance. |
| `ContextualUserFragment::matches_text(text: &str) -> bool` | **pub** (trait, `where Self: Sized`) | `fragment` | Détecte si `text` contient un fragment du type `Self` ; délègue à `matches_marked_text` par défaut. Surchargé par `AdditionalContextUserFragment`. |
| `ContextualUserFragment::render(&self) -> String` | **pub** (trait, méthode fournie) | `fragment` | Concatène `marqueur_début + body() + marqueur_fin` ; retourne seulement `body()` si marqueurs vides. |
| `ContextualUserFragment::into(self) -> ResponseItem` | **pub** (trait, méthode fournie, `where Self: Sized`) | `fragment` | Convertit le fragment en `ResponseItem::Message` avec `ContentItem::InputText`. |
| `ContextualUserFragment::into_boxed_response_item(self: Box<Self>) -> ResponseItem` | **pub** (trait, méthode fournie) | `fragment` | Même conversion depuis un `Box<dyn ContextualUserFragment>` (compatible objet-trait). |
| `ContextualUserFragment::into_response_input_item(self) -> ResponseInputItem` | **pub** (trait, méthode fournie, `where Self: Sized`) | `fragment` | Convertit le fragment en `ResponseInputItem::Message`. |
| `matches_marked_text(start_marker: &str, end_marker: &str, text: &str) -> bool` | `pub(crate)` | `fragment` | Vérifie qu'un texte (après trim) commence par `start_marker` et se termine par `end_marker`, en comparaison insensible à la casse ASCII. Retourne `false` si l'un des marqueurs est vide. |
| `AdditionalContextUserFragment::new(key: String, value: String) -> Self` | **pub** | `additional_context` | Constructeur. |
| `AdditionalContextUserFragment::role(&self) -> &'static str` | **pub** (impl trait) | `additional_context` | Retourne `"user"`. |
| `AdditionalContextUserFragment::markers(&self) -> (&'static str, &'static str)` | **pub** (impl trait) | `additional_context` | Délègue à `Self::type_markers()`. |
| `AdditionalContextUserFragment::type_markers() -> (&'static str, &'static str)` | **pub** (impl trait) | `additional_context` | Retourne `("<external_", ">")`. |
| `AdditionalContextUserFragment::matches_text(text: &str) -> bool` | **pub** (impl trait, surcharge) | `additional_context` | Vérifie la structure `<external_clé>…</external_clé>` en extrayant la clé dynamiquement. |
| `AdditionalContextUserFragment::body(&self) -> String` | **pub** (impl trait) | `additional_context` | Délègue à `additional_context_body`. |
| `AdditionalContextDeveloperFragment::new(key: String, value: String) -> Self` | **pub** | `additional_context` | Constructeur. |
| `AdditionalContextDeveloperFragment::role(&self) -> &'static str` | **pub** (impl trait) | `additional_context` | Retourne `"developer"`. |
| `AdditionalContextDeveloperFragment::markers(&self) -> (&'static str, &'static str)` | **pub** (impl trait) | `additional_context` | Délègue à `Self::type_markers()`. |
| `AdditionalContextDeveloperFragment::type_markers() -> (&'static str, &'static str)` | **pub** (impl trait) | `additional_context` | Retourne `("", "")` — fragment non marqué. |
| `AdditionalContextDeveloperFragment::body(&self) -> String` | **pub** (impl trait) | `additional_context` | Délègue à `additional_context_developer_body`. |
| `additional_context_body(key: &str, value: &str) -> String` | privé | `additional_context` | Tronque `value` à `MAX_ADDITIONAL_CONTEXT_VALUE_TOKENS` tokens, retourne `"clé>valeur_tronquée</external_clé"` (corps sans le préfixe `<external_`). |
| `additional_context_developer_body(key: &str, value: &str) -> String` | privé | `additional_context` | Tronque `value` à `MAX_ADDITIONAL_CONTEXT_VALUE_TOKENS` tokens, retourne `"<clé>valeur_tronquée</clé>"`. |
| `FragmentRegistration::matches_text(&self, text: &str) -> bool` | **pub** (trait) | `fragment` | Méthode unique du trait objet : teste si `text` correspond à un fragment enregistré. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `MAX_ADDITIONAL_CONTEXT_VALUE_TOKENS` | privé `const usize` | `additional_context` | `1_000` — budget maximal (tokens approximatifs) pour la valeur d'un fragment de contexte additionnel. |
| `ADDITIONAL_CONTEXT_START_MARKER_PREFIX` | privé `const &str` | `additional_context` | `"<external_"` — préfixe de la balise ouvrante XML des fragments utilisateur. |
| `ADDITIONAL_CONTEXT_END_MARKER_SUFFIX` | privé `const &str` | `additional_context` | `">"` — suffixe fermant la balise ouvrante (après la clé). |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `AdditionalContextDeveloperFragment` | `additional_context::AdditionalContextDeveloperFragment` |
| `AdditionalContextUserFragment` | `additional_context::AdditionalContextUserFragment` |
| `ContextualUserFragment` | `fragment::ContextualUserFragment` |
| `FragmentRegistration` | `fragment::FragmentRegistration` |
| `FragmentRegistrationProxy` | `fragment::FragmentRegistrationProxy` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_context_fragments (lib.rs)"]
        REEXPORT["Façade pub use (5 symboles)"]
    end

    subgraph modfrag["mod fragment (privé)"]
        TRAIT["trait ContextualUserFragment"]
        TRAITREG["trait FragmentRegistration"]
        PROXY["struct FragmentRegistrationProxy(T)"]
        MMT["pub(crate) matches_marked_text"]
        PROXY -->|"impl FragmentRegistration"| TRAITREG
        PROXY -->|"délègue matches_text à"| TRAIT
        TRAIT -->|"utilise"| MMT
    end

    subgraph modac["mod additional_context (privé)"]
        USER["struct AdditionalContextUserFragment"]
        DEV["struct AdditionalContextDeveloperFragment"]
        BODY_U["fn additional_context_body (privé)"]
        BODY_D["fn additional_context_developer_body (privé)"]
        USER -->|"impl ContextualUserFragment"| TRAIT
        DEV -->|"impl ContextualUserFragment"| TRAIT
        USER -->|"appelle"| BODY_U
        DEV -->|"appelle"| BODY_D
    end

    REEXPORT --> TRAIT
    REEXPORT --> TRAITREG
    REEXPORT --> PROXY
    REEXPORT --> USER
    REEXPORT --> DEV

    BODY_U -.->|"utilise"| TUWT["truncate_middle_with_token_budget<br/>(coder-utils-string)"]
    BODY_D -.->|"utilise"| TUWT
    TRAIT -.->|"produit"| RI["ResponseItem / ResponseInputItem<br/>(coder-protocol)"]
```

## 6. Diagramme de flux (construction et rendu d'un fragment)

```mermaid
flowchart LR
    A["Appelant crée un fragment<br/>AdditionalContextUserFragment::new(clé, valeur)"]
    --> B["Appel à into() ou into_response_input_item()"]
    B --> C["render() est appelé"]
    C --> D{"marqueurs vides ?"}
    D -->|"non (UserFragment)"| E["format!(start_marker + body() + end_marker)"]
    D -->|"oui (DeveloperFragment)"| F["body() seul retourné"]
    E --> G["body() → additional_context_body(clé, valeur)"]
    F --> H["body() → additional_context_developer_body(clé, valeur)"]
    G --> I["truncate_middle_with_token_budget(valeur, 1_000)"]
    H --> I
    I --> J["format: clé>valeur_tronquée</external_clé<br/>ou format: clé>valeur_tronquée</clé>"]
    J --> K["ResponseItem::Message { role, content: [InputText(texte_rendu)] }"]
```

## 7. Diagramme de séquence (reconnaissance d'un fragment injecté)

```mermaid
sequenceDiagram
    participant Filtre as "Code de filtrage (coder-core)"
    participant Reg as "FragmentRegistrationProxy(AdditionalContextUserFragment)"
    participant Trait as "AdditionalContextUserFragment::matches_text"
    participant Util as "matches_marked_text (pub(crate))"

    Filtre->>Reg: matches_text(texte_message)
    Reg->>Trait: T::matches_text(texte_message)
    alt "fragment UserFragment"
        Trait->>Trait: strip_prefix('<external_')
        Trait->>Trait: split_once('>')
        Trait->>Trait: ends_with('</external_clé>')
        Trait-->>Reg: true / false
    else "autre type de fragment"
        Trait->>Util: matches_marked_text(start, end, texte)
        Util->>Util: trim_start / get(..start.len()) eq_ignore_ascii_case
        Util->>Util: trim_end / get(len-end.len()..) eq_ignore_ascii_case
        Util-->>Trait: bool
        Trait-->>Reg: bool
    end
    Reg-->>Filtre: bool
```

## 8. Points d'attention

- **`ContextualUserFragment::into` masque `Into`** : la méthode `into(self) ->
  ResponseItem` porte le nom `into` mais n'implémente pas le trait standard
  `std::convert::Into<ResponseItem>`. Cela peut prêter à confusion à la lecture
  ; il faut l'appeler comme méthode de trait qualifiée
  (`ContextualUserFragment::into(fragment)`) et non via `.into()` idiomatique
  Rust (qui résoudrait `std::convert::Into`).
- **Fragment `DeveloperFragment` sans marqueurs** : `type_markers()` retourne
  `("", "")`, donc `matches_text` retourne toujours `false` (court-circuit dans
  `matches_marked_text`) et `render()` ne produit que `body()`. Ces fragments ne
  peuvent pas être reconnus après injection — ils sont transparents pour le
  filtrage.
- **Construction du corps `UserFragment` asymétrique** : `additional_context_body`
  retourne `"clé>valeur</external_clé"` (sans le préfixe `<external_`) car le
  marqueur de début `"<external_"` est concaténé séparément par `render()`. Si
  `render()` est contourné, le corps seul ne forme pas une balise XML valide.
- **Budget de tokens approximatif** : la troncature s'appuie sur
  `truncate_middle_with_token_budget` (heuristique `octets / 4`), héritant de
  la marge d'erreur documentée dans `coder-utils-string`.
- **Pas de tests dans la crate** (`test = false`, `doctest = false`) : la
  couverture est assurée par les crates dépendantes (tests d'intégration dans
  `coder-core`, `coder-prompts`, etc.).
- **`matches_text` de `UserFragment` extrait la clé dynamiquement** : la
  détection vérifie que la balise fermante correspond exactement à la clé
  extraite de la balise ouvrante (`</external_clé>`), ce qui rend la
  reconnaissance robuste même si plusieurs types de contexte additionnel sont
  injectés.
