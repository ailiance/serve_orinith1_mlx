# coder-test-binary-support

> Infrastructure de test pour les binaires de test du workspace : configure
> le dispatch argv[0] et installe les alias de session dans un répertoire
> temporaire isolé avant l'exécution des tests.

| | |
|---|---|
| **Couche** | 17 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false`) |

---

## 1. Rôle et responsabilité

`coder-test-binary-support` fournit un point d'entrée unique,
`configure_test_binary_dispatch`, destiné à être appelé depuis les fonctions
`ctor` (constructeurs statiques) des binaires de test. Il :

1. Inspecte `argv[0]` et `argv[1]` via une closure de classification fournie
   par l'appelant.
2. Selon le résultat de la classification (`DispatchArg0Only`, `Skip`,
   `InstallAliases`), décide s'il faut juste exécuter `arg0_dispatch()` tel
   quel, ne rien faire, ou installer les alias dans un répertoire temporaire
   propre au test.
3. En mode `InstallAliases`, crée un répertoire `AILIANCE_CODER_HOME`
   temporaire dédié, configure `arg0_dispatch()` dans ce contexte, puis
   restaure la valeur précédente de `AILIANCE_CODER_HOME`.
4. Retourne un `TestBinaryDispatchGuard` qui maintient le répertoire temporaire
   et le guard `arg0` en vie pour toute la durée de la suite de tests.

Ce que la crate ne fait **pas** : elle ne contient aucun test, aucune logique
applicative, et n'est jamais utilisée en dehors du contexte de test
(`test = false` dans `Cargo.toml`).

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-arg0` — `Arg0DispatchPaths`, `Arg0PathEntryGuard`, `arg0_dispatch()`.
- **Dépendances externes notables** :
  - `tempfile` — création du répertoire temporaire `AILIANCE_CODER_HOME` de test.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-arg0` (les binaires de test du workspace qui nécessitent le dispatch).

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier source. Contient la totalité de la logique. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct TestBinaryDispatchGuard` | **pub** | racine | Garde-vie du répertoire temporaire `AILIANCE_CODER_HOME` (`_coder_home: TempDir`), du guard arg0 (`arg0: Arg0PathEntryGuard`), et de la valeur précédente de `AILIANCE_CODER_HOME` (`_previous_coder_home: Option<OsString>`). Tous les champs sont privés. |
| `enum TestBinaryDispatchMode` | **pub** | racine | Résultat de la closure de classification. Variantes : `DispatchArg0Only`, `Skip`, `InstallAliases`. |
| `impl TestBinaryDispatchGuard` | **pub** | racine | Accesseur `paths() -> &Arg0DispatchPaths`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `configure_test_binary_dispatch<F>(coder_home_prefix: &str, classify: F) -> Option<TestBinaryDispatchGuard>` où `F: FnOnce(&str, Option<&str>) -> TestBinaryDispatchMode` | **pub** | racine | Point d'entrée principal. Extrait `argv[0]` (basename) et `argv[1]`, appelle `classify`, puis agit selon le mode. Retourne `None` pour `Skip`/`DispatchArg0Only` (ou si arg0_dispatch retourne `None` en mode non-InstallAliases). Panique si `tempdir` échoue ou si `arg0_dispatch()` retourne `None` en mode `InstallAliases`. |
| `TestBinaryDispatchGuard::paths(&self) -> &Arg0DispatchPaths` | **pub** | racine | Délègue à `self.arg0.paths()`. |

### 4.3 Constantes / statiques

Aucune constante propre dans cette crate.

### 4.4 API publique exportée (`pub use`)

Aucun réexport : les symboles publics sont définis directement dans `lib.rs`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_test_binary_support (lib.rs)"]
        CTBD["configure_test_binary_dispatch()"]
        GUARD["TestBinaryDispatchGuard\n_coder_home: TempDir\narg0: Arg0PathEntryGuard\n_previous_coder_home"]
        MODE["enum TestBinaryDispatchMode\nDispatchArg0Only | Skip | InstallAliases"]
        CTBD --> MODE
        CTBD --> GUARD
    end

    CTBD -->|"arg0_dispatch()"| ARG0["coder_arg0::arg0_dispatch()"]
    GUARD -->|"paths()"| PATHS["coder_arg0::Arg0DispatchPaths"]
    CTBD -->|"tempdir"| TMPFILE["tempfile::TempDir"]
```

## 6. Diagramme de flux (`configure_test_binary_dispatch`)

```mermaid
flowchart TD
    A["configure_test_binary_dispatch(prefix, classify)"] --> B["extrait argv[0] basename + argv[1]"]
    B --> C["classify(exe_name, argv1)"]
    C --> D{"mode ?"}
    D -->|"DispatchArg0Only"| E["arg0_dispatch() — ignore résultat"]
    E --> F["retourne None"]
    D -->|"Skip"| G["retourne None"]
    D -->|"InstallAliases"| H["tempdir(prefix) → coder_home"]
    H --> I{"succès ?"}
    I -->|"non"| J["panic!"]
    I -->|"oui"| K["set_var(AILIANCE_CODER_HOME, coder_home.path())"]
    K --> L["arg0_dispatch()"]
    L --> M{"Some(arg0) ?"}
    M -->|"non"| N["panic!"]
    M -->|"oui"| O["restore AILIANCE_CODER_HOME"]
    O --> P["retourne Some(TestBinaryDispatchGuard)"]
```

## 7. Diagramme de séquence (usage dans un binaire de test)

```mermaid
sequenceDiagram
    participant CTOR as "ctor (constructeur statique)"
    participant CTBD as "configure_test_binary_dispatch"
    participant ARG0 as "coder_arg0::arg0_dispatch()"
    participant ENV as "Variables d'environnement"
    participant FS as "Système de fichiers"

    CTOR->>CTBD: configure_test_binary_dispatch("test-prefix-", classify)
    CTBD->>CTBD: extrait argv[0] basename, argv[1]
    CTBD->>CTOR: classify(exe_name, argv1) → InstallAliases
    CTBD->>FS: tempdir("test-prefix-") → TempDir
    CTBD->>ENV: set_var("AILIANCE_CODER_HOME", tempdir.path())
    CTBD->>ARG0: arg0_dispatch()
    ARG0->>FS: crée répertoire d'alias dans AILIANCE_CODER_HOME
    ARG0->>ENV: prepend tempdir/aliases à PATH
    ARG0-->>CTBD: Some(Arg0PathEntryGuard)
    CTBD->>ENV: restaure AILIANCE_CODER_HOME (précédente valeur ou remove_var)
    CTBD-->>CTOR: Some(TestBinaryDispatchGuard)
    note over CTOR: guard maintient TempDir + Arg0PathEntryGuard en vie
```

## 8. Points d'attention

- **`test = false`** : cette crate est déclarée avec `test = false` dans son
  `Cargo.toml`. Elle ne contient donc aucun test intégré et n'est pas
  exécutée par `cargo test` sur elle-même. Son rôle est exclusivement
  d'être compilée et liée dans les binaires de test des autres crates.
- **`unsafe { set_var }` et contexte mono-thread** : les appels à
  `set_var`/`remove_var` sur `AILIANCE_CODER_HOME` sont effectués dans un
  contexte supposé mono-thread (constructeur statique avant le démarrage des
  threads de test). C'est le même invariant que `coder-arg0`.
- **Panique intentionnelle** : en mode `InstallAliases`, un échec de
  `tempdir` ou de `arg0_dispatch` est traité avec `panic!` plutôt que
  `Result`. C'est volontaire — si l'infrastructure de test ne peut pas
  s'initialiser, les tests seraient de toute façon dans un état incohérent.
- **Restauration de `AILIANCE_CODER_HOME`** : après `arg0_dispatch()`, la
  valeur précédente est restaurée (ou la variable est supprimée si elle
  n'existait pas). Cela permet aux tests d'utiliser leur propre
  `AILIANCE_CODER_HOME` sans que l'isolation du test d'installation
  pollue les tests suivants.
- **`_previous_coder_home` dans le guard** : ce champ est conservé dans le
  guard (préfixé `_` donc non utilisé directement) uniquement pour documenter
  l'intention — la valeur a déjà été restaurée lors de la construction du
  guard, mais ce champ en trace la provenance.
