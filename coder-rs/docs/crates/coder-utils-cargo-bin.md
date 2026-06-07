# coder-utils-cargo-bin

> Utilitaire de résolution de chemins vers les binaires de test : abstrait la
> différence entre `cargo test` (variables `CARGO_BIN_EXE_*` absolues) et
> `bazel test` (rlocationpaths via runfiles), et fournit des helpers pour localiser
> des ressources de test et la racine du dépôt dans les deux environnements.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-cargo-bin` résout le problème de portabilité des chemins dans les
tests d'intégration : un test doit trouver le binaire qu'il teste et ses fichiers
de ressources, quelle que soit l'infrastructure de build utilisée (Cargo ou Bazel).

Elle offre :
- **`cargo_bin(name)`** — résolution du chemin absolu d'un binaire construit :
  cherche d'abord les variables `CARGO_BIN_EXE_<name>` / `CARGO_BIN_EXE_<name_>`
  (noms avec tirets aussi convertis en underscores), puis se rabat sur
  `assert_cmd::Command::cargo_bin`.
- **`find_resource!`** — macro résolvant le chemin d'un fichier de ressource de
  test, en mode Cargo (`CARGO_MANIFEST_DIR`) ou Bazel (runfiles).
- **`resolve_bazel_runfile` / `resolve_cargo_runfile`** — helpers de résolution
  de ressources pour chaque environnement.
- **`repo_root()`** — localisation de la racine du dépôt via un fichier marqueur
  `repo_root.marker`.
- **`runfiles_available()`** — détection de l'environnement Bazel.

**Frontières** : la crate est **exclusivement destinée au code de test** (commentaire
explicite dans la source). Elle n'est pas conçue pour être utilisée dans des binaires
de production.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `assert_cmd` (workspace) — fallback de résolution de binaires Cargo.
  - `runfiles` (workspace) — accès aux runfiles Bazel (`Runfiles::create`,
    macro `rlocation!`).
  - `thiserror` (workspace) — dérivé `Error` pour `CargoBinError`.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-app-server`, `coder-app-server-protocol`, `coder-apply-patch`,
  `coder-cli`, `coder-client`, `coder-core`, `coder-exec`, `coder-rmcp-client`,
  `coder-stdio-to-uds`, `coder-tools`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Module unique : toutes les fonctions, le type d'erreur, la macro `find_resource!` et le réexport de `runfiles`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum CargoBinError` | **pub** | racine | Erreurs de résolution de binaire. Variantes : `CurrentExe { source }`, `CurrentDir { source }`, `ResolvedPathDoesNotExist { key, path }`, `NotFound { name, env_keys, fallback }`. Dérivé `Debug`, `thiserror::Error`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `cargo_bin(name: &str) -> Result<PathBuf, CargoBinError>` | **pub** | racine | Retourne le chemin absolu du binaire `name` : cherche `CARGO_BIN_EXE_<name>` puis `CARGO_BIN_EXE_<name_>`, résout via runfiles si Bazel, sinon absolu direct ; se rabat sur `assert_cmd::Command::cargo_bin`. |
| `cargo_bin_env_keys(name: &str) -> Vec<String>` | privé | racine | Construit la liste des noms de variables à chercher : `CARGO_BIN_EXE_<name>` + version avec tirets→underscores si différente. |
| `runfiles_available() -> bool` | **pub** | racine | Retourne `true` si la variable d'environnement `RUNFILES_MANIFEST_ONLY` est définie (contexte Bazel). |
| `resolve_bin_from_env(key: &str, value: OsString) -> Result<PathBuf, CargoBinError>` | privé | racine | Résout un chemin de binaire depuis une valeur d'env var : via `rlocation!` si Bazel, chemin absolu direct sinon. |
| `resolve_bazel_runfile(bazel_package: Option<&str>, resource: &Path) -> std::io::Result<PathBuf>` | **pub** | racine | Résout une ressource dans les runfiles Bazel sous le chemin `_main/<package>/<resource>`, normalisé. |
| `resolve_cargo_runfile(resource: &Path) -> std::io::Result<PathBuf>` | **pub** | racine | Résout une ressource relative à `CARGO_MANIFEST_DIR` (compile-time). |
| `repo_root() -> io::Result<PathBuf>` | **pub** | racine | Localise la racine du dépôt en cherchant `repo_root.marker` via runfiles ou `CARGO_MANIFEST_DIR`, puis remonte 4 niveaux de parents. |
| `normalize_runfile_path(path: &Path) -> PathBuf` | privé | racine | Normalise un chemin de runfile en éliminant les composants `.` et en résolvant `..` (sans accès disque). |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `RUNFILES_MANIFEST_ONLY_ENV` | privé `const &str` | racine | `"RUNFILES_MANIFEST_ONLY"` — variable d'environnement que Bazel positionne pour désactiver les runfiles répertoire. Utilisée par `runfiles_available()`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `runfiles` | crate `runfiles` (réexportée telle quelle) |

> La macro `find_resource!` est exportée via `#[macro_export]` et disponible
> sous `coder_utils_cargo_bin::find_resource!`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder-utils-cargo-bin (lib.rs)"]
        CB["cargo_bin(name)"]
        KEYS["cargo_bin_env_keys(name)"]
        RESOLVE["resolve_bin_from_env(key, val)"]
        RA["runfiles_available()"]
        RBR["resolve_bazel_runfile(pkg, res)"]
        RCR["resolve_cargo_runfile(res)"]
        RR["repo_root()"]
        NORM["normalize_runfile_path(path)"]
        MACRO["macro find_resource!(resource)"]

        CB --> KEYS
        CB --> RESOLVE
        RESOLVE --> RA
        RESOLVE --> NORM
        RBR --> NORM
        RR --> RA
        RR --> RCR
        MACRO --> RA
        MACRO --> RBR
    end

    ASSERTCMD["assert_cmd\n(cargo_bin fallback)"] -.->|"fallback"| CB
    RUNFILES["runfiles\n(Runfiles::create, rlocation!)"] -.->|"résolution Bazel"| RESOLVE
    RUNFILES -.-> RBR
    RUNFILES -.-> RR

    CONSUMERS["11 crates consommatrices\n(tests uniquement)"] -->|"cargo_bin / find_resource!"| CB
```

## 6. Diagramme de flux (`cargo_bin` — résolution complète)

```mermaid
flowchart TD
    A["cargo_bin(name)"] --> B["cargo_bin_env_keys(name)\n-> vec CARGO_BIN_EXE_name, CARGO_BIN_EXE_name_"]
    B --> C{"env var trouvée ?"}
    C -->|oui| D["resolve_bin_from_env(key, value)"]
    C -->|non| E["assert_cmd::Command::cargo_bin(name)"]

    D --> F{"runfiles_available() ?"}
    F -->|oui Bazel| G["Runfiles::create()"]
    G --> H["rlocation!(runfiles, raw_path)"]
    H --> I{"resolved existe ?"}
    I -->|oui| J["Ok(resolved)"]
    I -->|non| K["Err(ResolvedPathDoesNotExist)"]
    F -->|non Cargo| L{"raw.is_absolute() && raw.exists() ?"}
    L -->|oui| M["Ok(raw)"]
    L -->|non| K

    E --> N{"Ok(cmd) ?"}
    N -->|oui| O{"path.is_absolute() ?"}
    O -->|non| P["current_dir().join(path)"]
    O -->|oui| Q{"path.exists() ?"}
    P --> Q
    Q -->|oui| R["Ok(path)"]
    Q -->|non| S["Err(ResolvedPathDoesNotExist)"]
    N -->|Err| T["Err(NotFound)"]
```

## 7. Diagramme de séquence (`find_resource!` en contexte Bazel)

```mermaid
sequenceDiagram
    participant Test as Code de test
    participant Macro as "find_resource!(path)"
    participant RA as runfiles_available
    participant RBR as resolve_bazel_runfile
    participant RF as runfiles::Runfiles
    participant Disk as Système de fichiers

    Test->>Macro: find_resource!("fixtures/input.json")
    Macro->>RA: runfiles_available()
    RA-->>Macro: true (RUNFILES_MANIFEST_ONLY défini)
    Macro->>RBR: resolve_bazel_runfile(option_env!("BAZEL_PACKAGE"), path)
    RBR->>RF: Runfiles::create()
    RF-->>RBR: Ok(runfiles)
    RBR->>RBR: construire runfile_path = "_main/pkg/fixtures/input.json"
    RBR->>RBR: normalize_runfile_path(runfile_path)
    RBR->>RF: rlocation!(runfiles, normalized_path)
    RF-->>RBR: Some(absolute_path)
    RBR->>Disk: resolved.exists() ?
    Disk-->>RBR: true
    RBR-->>Macro: Ok(absolute_path)
    Macro-->>Test: Ok(PathBuf)
```

## 8. Points d'attention

- **`#[allow(deprecated)]`** sur `cargo_bin` : `assert_cmd::Command::cargo_bin`
  est marqué deprecated dans les versions récentes d'`assert_cmd` (recommande
  `cargo_bin_with_args`). L'attribut est présent pour supprimer l'avertissement
  sans migrer immédiatement.
- **Remontée de 4 niveaux dans `repo_root()`** : le chemin du marqueur
  `repo_root.marker` est supposé se trouver 4 niveaux sous la racine du dépôt
  (ex. `coder-rs/utils/cargo-bin/repo_root.marker`). Ce hardcodage est fragile
  si la structure du dépôt change.
- **`BAZEL_PACKAGE`** doit être injecté à la compilation via `option_env!` :
  si la variable n'est pas définie (build Cargo classique), `resolve_bazel_runfile`
  retourne `Err(NotFound)` — ce qui est le comportement attendu car `find_resource!`
  ne l'appelle que si `runfiles_available()` est `true`.
- **`AILIANCE_CODER_REPO_ROOT_MARKER`** est aussi un `option_env!` à la
  compilation, injecté par Bazel. Absence → `io::Error::new(NotFound, …)`.
- **`normalize_runfile_path`** : ne fait pas de résolution symlink ni d'accès
  disque — c'est une normalisation syntaxique pure. Chemins absolus avec `..`
  en tête de chemin ne sont pas réduits (seul `Normal(..)` pop le dernier segment).
- **Réexport de `runfiles`** : la crate réexporte la crate `runfiles` entière
  via `pub use runfiles;`. Les crates consommatrices peuvent ainsi utiliser
  `coder_utils_cargo_bin::runfiles::rlocation!` sans déclarer `runfiles` en
  dépendance directe.
- **Usage exclusivement test** : malgré l'absence de `#[cfg(test)]`, la crate
  n'est listée qu'en `[dev-dependencies]` des crates consommatrices. Le réexport
  de `runfiles` et la macro `find_resource!` ne doivent jamais se retrouver dans
  du code de production.
