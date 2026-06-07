# coder-v8-poc

> Preuve de concept (POC) réservée aux futures expériences d'intégration du
> moteur JavaScript V8 dans Coder. Expose trois fonctions d'introspection de la
> bibliothèque V8 liée.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne workspace) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-v8-poc` est un **bac à sable d'expérimentation** V8, sans usage en
production identifié. Elle fournit :

- Une fonction renvoyant l'étiquette Bazel de la crate (traçabilité build).
- Une fonction renvoyant la version de V8 embarquée.
- Une fonction vérifiant si le sandbox V8 est activé dans la bibliothèque liée,
  contrôlée par la feature `sandbox`.

Les tests intégrés valident l'initialisation de la plateforme V8, l'évaluation
d'expressions JavaScript, et le parsing de messages CRDTP (protocole Chrome
DevTools).

**Frontières** : la crate ne définit pas de runtime JS, pas d'interop Coder,
pas d'API publique au-delà des trois fonctions d'introspection. Elle est
**sans dépendant** dans le workspace — aucune autre crate ne l'utilise.

**Statut** : POC — présence probable pour valider la compilabilité et
l'intégration de `rusty_v8`/`deno_core` avant un éventuel usage en production.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `v8` (`rusty_v8`) — bindings Rust pour le moteur V8 de Google ; inclut
    `v8::crdtp` pour le protocole Chrome DevTools.
  - Feature `sandbox` → `v8/v8_enable_sandbox` (sandbox V8 en mémoire).
  - `pretty_assertions` (dev).
- **Crates dépendantes** : **aucune** — POC sans consommateur.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Trois fonctions publiques + `mod tests` avec initialisation V8 (`Once`), helper `evaluate_expression`, et 5 tests d'intégration. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

_Aucun type propre défini._

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `bazel_target() -> &'static str` | **pub** (`#[must_use]`) | racine | Retourne la chaîne `"//coder-rs/v8-poc:v8-poc"`. |
| `embedded_v8_version() -> &'static str` | **pub** (`#[must_use]`) | racine | Appelle `v8::V8::get_version()` et retourne la version de V8 embarquée. |
| `linked_v8_has_sandbox() -> bool` | **pub** (`#[must_use]`) | racine | Appelle `v8__V8__IsSandboxEnabled()` via `unsafe extern "C"`. |
| `initialize_v8()` | privé (`cfg(test)`) | `tests` | Initialise V8 une fois (`Once`) : plateforme par défaut + `V8::initialize()`. |
| `evaluate_expression(expression: &str) -> String` | privé (`cfg(test)`) | `tests` | Crée un Isolate V8, compile et exécute une expression JS, retourne le résultat en String. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `INIT: Once` | privé `static` (`cfg(test)`) | `tests::initialize_v8` | Garantit l'initialisation unique de la plateforme V8 entre tests. |

### 4.4 API publique exportée (`pub use`)

_Aucun réexport._

### 4.5 Features

| Feature | Effet |
|---------|-------|
| `sandbox` | Active `v8/v8_enable_sandbox` — lie V8 avec le sandbox mémoire. |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_v8_poc (lib.rs)"]
        BT["bazel_target() pub"]
        VER["embedded_v8_version() pub"]
        SBX["linked_v8_has_sandbox() pub\nunsafe extern C"]
        TESTS["mod tests (cfg(test))"]
        INIT["initialize_v8() Once"]
        EVAL["evaluate_expression()"]
        TESTS --> INIT
        TESTS --> EVAL
        EVAL --> INIT
    end

    V8LIB["crate v8 (rusty_v8)"] --> VER
    V8LIB --> TESTS
    V8SYM["v8__V8__IsSandboxEnabled (C symbol)"] --> SBX
    V8LIB --> V8SYM

    FEAT["feature sandbox"] -->|"v8/v8_enable_sandbox"| V8LIB
```

## 6. Diagramme de flux (évaluation d'une expression JS dans les tests)

```mermaid
flowchart TD
    A["evaluate_expression(expr)"] --> B["initialize_v8() (Once)"]
    B --> C["v8::Isolate::new(Default)"]
    C --> D["v8::scope!(HandleScope)"]
    D --> E["v8::Context::new(scope)"]
    E --> F["v8::ContextScope::new(scope, context)"]
    F --> G["v8::String::new(scope, expr)"]
    G --> H["v8::Script::compile(scope, source, None)"]
    H --> I["script.run(scope)"]
    I --> J["result.to_rust_string_lossy(scope)"]
    J --> K["String retournée"]
```

## 7. Diagramme de séquence (linked_v8_has_sandbox)

```mermaid
sequenceDiagram
    participant Caller as "Appelant (test ou runtime)"
    participant Fn as "linked_v8_has_sandbox()"
    participant FFI as "v8__V8__IsSandboxEnabled (C)"
    participant V8 as "Bibliothèque V8 liée"

    Caller->>Fn: linked_v8_has_sandbox()
    Fn->>FFI: unsafe v8__V8__IsSandboxEnabled()
    FFI->>V8: Vérifie le flag de compilation V8
    V8-->>FFI: true/false
    FFI-->>Fn: bool
    Fn-->>Caller: bool
    note over Caller,V8: "Résultat cohérent avec cfg!(feature = \"sandbox\")"
```

## 8. Points d'attention

- **POC sans dépendant** : aucune crate du workspace ne dépend de
  `coder-v8-poc`. Son rôle est purement exploratoire. Si des expériences V8 ne
  sont plus prévues, cette crate est candidate à la suppression.
- **`unsafe extern "C"`** dans `linked_v8_has_sandbox` : le symbole
  `v8__V8__IsSandboxEnabled` est exposé par `rusty_v8` pour ses propres tests de
  vérification du sandbox. Son utilisation ici est fragile — un changement
  d'upstream pourrait casser la résolution de lien silencieusement.
- **Initialisation V8 globale** : `v8::V8::initialize()` ne peut être appelée
  qu'une fois par processus. Le `Once` dans `initialize_v8()` protège contre les
  appels multiples entre tests, mais tous les tests de cette crate partagent le
  même processus V8 — l'ordre d'exécution peut affecter les tests si V8 modifie
  un état global.
- **Feature `sandbox`** : la feature n'est pas activée par défaut. Le test
  `sandbox_feature_matches_linked_v8` vérifie la cohérence entre le feature flag
  Cargo et le résultat de `linked_v8_has_sandbox()`.
- **`expect` dans les tests** : plusieurs `.expect(...)` dans `evaluate_expression`
  et les tests — acceptable dans un contexte de test/POC, mais à noter si la crate
  venait à être promue en production.
