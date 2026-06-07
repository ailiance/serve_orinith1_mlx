# coder-utils-absolute-path

> Type newtype `AbsolutePathBuf` garantissant qu'un chemin est absolu et normalisé
> (sans `.` ni `..`) sans exiger son existence sur le système de fichiers ; fournit
> également des helpers de canonicalisation respectueux des liens symboliques et un
> module de support pour les tests.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-absolute-path` expose un type opaque `AbsolutePathBuf` qui encode
dans le système de types la garantie qu'un chemin est **absolu et normalisé**.
Cette invariant est établi à la construction et préservé par toutes les opérations
(join, parent, ancestors, canonicalize). Le type s'intègre dans l'écosystème
Rust via `Serialize`/`Deserialize` (serde), `JsonSchema` (schemars) et `TS`
(ts-rs), ce qui le rend utilisable directement dans les structures de
configuration et les API TypeScript générées.

La crate fournit en complément :

- Deux variantes de **canonicalisation préservant les liens symboliques**
  (`canonicalize_preserving_symlinks`, `canonicalize_existing_preserving_symlinks`)
  pour ne pas réécrire les chemins logiques quand des symlinks intermédiaires
  sont présents.
- Un **garde de désérialisation** (`AbsolutePathBufGuard`) basé sur un
  `thread_local!` permettant de fournir un chemin de base lors de la
  désérialisation de chemins relatifs.
- Un **module `test_support`** avec des helpers (`test_path_buf`, traits `PathExt`
  / `PathBufExt`) pour construire des `AbsolutePathBuf` dans les tests sans
  boilerplate.
- Un module interne `absolutize` (adapté de `path-absolutize 3.1.1`, licence MIT)
  qui normalise les composants de chemin (`CurDir`, `ParentDir`) de façon
  infaillible lorsqu'une base est fournie explicitement.

**Ce que la crate ne fait PAS** :

- Elle ne vérifie pas l'existence du chemin sur le FS (sauf `canonicalize`,
  `canonicalize_existing_preserving_symlinks` et `from_absolute_path` qui
  lit `current_dir` pour les chemins relatifs).
- Elle ne gère pas les permissions, les métadonnées ni le contenu des fichiers.
- Elle n'expose aucun état mutable global (le `thread_local!` est strictement
  délimité par la durée de vie du garde).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `dirs` — résolution du répertoire home de l'utilisateur (expansion de `~`).
  - `dunce` — canonicalisation sans préfixes verbatim Windows (`\\?\`).
  - `schemars` — dérivation de `JsonSchema` sur `AbsolutePathBuf`.
  - `serde` (feature `derive`) — sérialisation/désérialisation.
  - `ts-rs` (features `serde-json-impl`, `no-serde-warnings`) — génération de
    types TypeScript.
  - `pretty_assertions`, `serde_json`, `tempfile` (dev) — tests.
- **Crates dépendantes** (qui l'utilisent) : pratiquement toutes les crates
  du workspace qui manipulent des chemins. Exemples représentatifs par couche :
  `coder-utils-home-dir` (couche 1), `coder-install-context` (couche 2),
  `coder-config`, `coder-core`, `coder-protocol`, `coder-tools`,
  `coder-file-system`, `coder-exec`, `coder-linux-sandbox`, `coder-tui`,
  `coder-cli`, `coder-app-server`, `coder-mcp-server`, `coder-otel`,
  `coder-sandboxing`, `coder-git-utils`, `coder-hooks`, `coder-memories-read`,
  `coder-memories-write`, `coder-plugin`, `coder-skills`, `coder-prompts`,
  `coder-apply-patch`, `coder-analytics`, `coder-arg0`, `coder-exec-server`,
  `coder-execpolicy`, `coder-network-proxy`, `coder-shell-command`,
  `coder-shell-escalation`, `coder-utils-path`, `coder-utils-plugins`,
  `coder-utils-sandbox-summary`, `coder-windows-sandbox`, et d'autres.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Définit `AbsolutePathBuf`, `AbsolutePathBufGuard`, les fonctions de canonicalisation, les implémentations de traits standard, et les tests d'intégration. |
| `absolutize` | privé (`mod absolutize`) | Algorithme de normalisation de chemin (suppression de `.` et `..`) adapté de `path-absolutize`. Fournit `absolutize` (fallible, lit `current_dir`) et `absolutize_from` (infaillible, base explicite). |
| `test_support` | **pub** (`pub mod test_support`) | Helpers de test : `test_path_buf` (chemin Unix portable), traits `PathExt` et `PathBufExt`. |
| `tests` (lib.rs) | privé (`#[cfg(test)]`) | Tests unitaires et d'intégration couvrant construction, normalisation, désérialisation, expansion `~`, symlinks, chemins Windows verbatim. |
| `absolutize::tests` | privé (`#[cfg(test)]`) | Tests unitaires de `absolutize_from` (Unix et Windows). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct AbsolutePathBuf(PathBuf)` | **pub** | racine | Newtype opaque sur `PathBuf` garantissant chemin absolu + normalisé. Dérive `Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema, TS`. |
| `impl AbsolutePathBuf` | **pub** | racine | Méthodes de construction et d'accès (voir §4.2). |
| `impl AsRef<Path> for AbsolutePathBuf` | **pub** | racine | Délègue à `&self.0`. |
| `impl Deref for AbsolutePathBuf` | **pub** | racine | `Target = Path` — accès transparent à toutes les méthodes de `Path`. |
| `impl From<AbsolutePathBuf> for PathBuf` | **pub** | racine | Conversion par `into_path_buf()`. |
| `impl TryFrom<&Path> for AbsolutePathBuf` | **pub** | racine | Via `from_absolute_path`. `Error = std::io::Error`. |
| `impl TryFrom<PathBuf> for AbsolutePathBuf` | **pub** | racine | Via `from_absolute_path`. `Error = std::io::Error`. |
| `impl TryFrom<&str> for AbsolutePathBuf` | **pub** | racine | Via `from_absolute_path`. `Error = std::io::Error`. |
| `impl TryFrom<String> for AbsolutePathBuf` | **pub** | racine | Via `from_absolute_path`. `Error = std::io::Error`. |
| `impl Deserialize<'de> for AbsolutePathBuf` | **pub** | racine | Désérialise un `PathBuf`, puis résout contre la base thread-locale si fournie via `AbsolutePathBufGuard`. Erreur si chemin relatif sans garde. |
| `struct AbsolutePathBufGuard` | **pub** | racine | Garde RAII qui installe un chemin de base dans le `thread_local!` `ABSOLUTE_PATH_BASE` et le retire à sa destruction. |
| `impl AbsolutePathBufGuard` | **pub** | racine | Constructeur `new`. |
| `impl Drop for AbsolutePathBufGuard` | **pub** | racine | Réinitialise `ABSOLUTE_PATH_BASE` à `None`. |
| `trait PathExt` | **pub** | `test_support` | Méthode `.abs()` sur `&Path` → `AbsolutePathBuf` (panic si non absolu, usage test uniquement). |
| `impl PathExt for Path` | **pub** | `test_support` | Implémentation via `from_absolute_path_checked` + `expect`. Annoté `#[expect(clippy::expect_used)]`. |
| `trait PathBufExt` | **pub** | `test_support` | Méthode `.abs()` sur `&PathBuf` → `AbsolutePathBuf`. |
| `impl PathBufExt for PathBuf` | **pub** | `test_support` | Délègue à `self.as_path().abs()`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `AbsolutePathBuf::maybe_expand_home_directory(path: &Path) -> PathBuf` | privé | racine | Remplace un préfixe `~` par le répertoire home (`dirs::home_dir()`). Gère `~`, `~/…` (Unix/Windows), `~\…` (Windows). Retourne `path.to_path_buf()` si aucune expansion applicable. |
| `AbsolutePathBuf::resolve_path_against_base<P, B>(path: P, base_path: B) -> Self` | **pub** | racine | Construit un `AbsolutePathBuf` infaillible en résolvant `path` contre `base_path`. Applique expansion `~` + normalisation plateforme + `absolutize_from`. |
| `AbsolutePathBuf::from_absolute_path<P>(path: P) -> std::io::Result<Self>` | **pub** | racine | Construit depuis un chemin supposé absolu. Applique expansion `~`, normalisation plateforme, puis `absolutize` (lit `current_dir` si relatif). |
| `AbsolutePathBuf::from_absolute_path_checked<P>(path: P) -> std::io::Result<Self>` | **pub** | racine | Comme `from_absolute_path` mais retourne `Err(InvalidInput)` si le chemin (après expansion `~`) n'est pas absolu. |
| `AbsolutePathBuf::current_dir() -> std::io::Result<Self>` | **pub** | racine | Retourne le répertoire de travail courant comme `AbsolutePathBuf`. |
| `AbsolutePathBuf::relative_to_current_dir<P>(path: P) -> std::io::Result<Self>` | **pub** | racine | Résout `path` contre `std::env::current_dir()`. |
| `AbsolutePathBuf::join<P>(&self, path: P) -> Self` | **pub** | racine | Retourne un nouvel `AbsolutePathBuf` en joignant `path` à `self`. Infaillible. |
| `AbsolutePathBuf::canonicalize(&self) -> std::io::Result<Self>` | **pub** | racine | Canonicalise via `dunce::canonicalize` (évite les préfixes verbatim Windows). Erreur si le chemin n'existe pas. |
| `AbsolutePathBuf::parent(&self) -> Option<Self>` | **pub** | racine | Retourne le parent comme `AbsolutePathBuf`. `debug_assert` que le résultat est absolu. |
| `AbsolutePathBuf::ancestors(&self) -> impl Iterator<Item = Self> + '_` | **pub** | racine | Itère les ancêtres comme `AbsolutePathBuf`. `debug_assert` sur chacun. |
| `AbsolutePathBuf::as_path(&self) -> &Path` | **pub** | racine | Référence au `Path` interne. |
| `AbsolutePathBuf::into_path_buf(self) -> PathBuf` | **pub** | racine | Consomme et retourne le `PathBuf` interne. |
| `AbsolutePathBuf::to_path_buf(&self) -> PathBuf` | **pub** | racine | Clone le `PathBuf` interne. |
| `AbsolutePathBuf::to_string_lossy(&self) -> Cow<'_, str>` | **pub** | racine | Délègue à `PathBuf::to_string_lossy`. |
| `AbsolutePathBuf::display(&self) -> Display<'_>` | **pub** | racine | Délègue à `PathBuf::display`. |
| `canonicalize_preserving_symlinks(path: &Path) -> std::io::Result<PathBuf>` | **pub** | racine | Canonicalise via `dunce`, mais si un ancêtre du chemin logique est un symlink imbriqué et que la canonicalisation le réécrit, retourne le chemin logique à la place. Tolère l'absence du fichier (retourne le chemin logique sans erreur). |
| `canonicalize_existing_preserving_symlinks(path: &Path) -> std::io::Result<PathBuf>` | **pub** | racine | Comme `canonicalize_preserving_symlinks` mais propage l'erreur de canonicalisation si le fichier n'existe pas. |
| `should_preserve_logical_path(logical: &Path) -> bool` | privé | racine | Retourne `true` si au moins un ancêtre du chemin (avec au moins deux niveaux de parent) est un lien symbolique (`symlink_metadata`). |
| `normalize_path_for_platform(path: &Path) -> Cow<'_, Path>` | privé | racine | Sur Windows, tente de supprimer les préfixes verbatim (`\\?\`, `\\.\`) via `normalize_windows_device_path`. Retourne `Cow::Borrowed` si rien à changer. |
| `normalize_windows_device_path(path: &str) -> Option<String>` | privé | racine | Supprime `\\?\UNC\` → `\\`, `\\.\UNC\` → `\\`, `\\?\<lettre>:\` → `<lettre>:\`, `\\.\<lettre>:\` → `<lettre>:\`. Retourne `None` pour les autres formes verbatim (ex. `\\?\GLOBALROOT`). |
| `is_windows_drive_absolute_path(path: &str) -> bool` | privé | racine | Vérifie le motif `<lettre>:<\|/>` (longueur ≥ 3 octets). |
| `AbsolutePathBufGuard::new(base_path: &Path) -> Self` | **pub** | racine | Installe `base_path` dans `ABSOLUTE_PATH_BASE` et retourne le garde. |
| `absolutize::absolutize(path: &Path) -> std::io::Result<PathBuf>` | privé (`pub(super)`) | `absolutize` | Si `path` est absolu : normalise. Sinon : résout contre `current_dir()`. |
| `absolutize::absolutize_from(path: &Path, base_path: &Path) -> PathBuf` | privé (`pub(super)`) | `absolutize` | Résout `path` contre `base_path`, puis normalise. Infaillible. |
| `absolutize::normalize_path(path: &Path) -> PathBuf` | privé | `absolutize` | Parcourt les composants : ignore `CurDir`, dépile sur `ParentDir`, copie sinon. Retourne `"."` si le résultat est vide. |
| `absolutize::path_with_base(path: &Path, base_path: &Path) -> PathBuf` (Unix) | privé | `absolutize` | Si `path` est absolu : retourne `path`. Sinon : `base_path.join(path)`. |
| `absolutize::path_with_base(path: &Path, base_path: &Path) -> PathBuf` (Windows) | privé | `absolutize` | Gère les chemins root-relatifs (`\foo`), les chemins drive-relatifs (`D:foo`) et les chemins absolus. Pour `D:foo` sans racine : greffe le corps de `base_path` sur le préfixe de `path`. |
| `test_support::test_path_buf(unix_path: &str) -> PathBuf` | **pub** | `test_support` | Sur Windows : convertit `/tmp/example` → `C:\tmp\example`. Ailleurs : `PathBuf::from(unix_path)`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `ABSOLUTE_PATH_BASE` | privé `thread_local! static RefCell<Option<PathBuf>>` | racine | Base de désérialisation courante pour le thread. Initialisé à `None`. Mutée uniquement via `AbsolutePathBufGuard`. |

### 4.4 API publique exportée (`pub use`)

Aucun réexport `pub use` à la racine. Les items publics sont directement accessibles :

| Item | Chemin d'accès |
|---|---|
| `AbsolutePathBuf` | `coder_utils_absolute_path::AbsolutePathBuf` |
| `AbsolutePathBufGuard` | `coder_utils_absolute_path::AbsolutePathBufGuard` |
| `canonicalize_preserving_symlinks` | `coder_utils_absolute_path::canonicalize_preserving_symlinks` |
| `canonicalize_existing_preserving_symlinks` | `coder_utils_absolute_path::canonicalize_existing_preserving_symlinks` |
| `test_support` (module) | `coder_utils_absolute_path::test_support` |
| `test_support::test_path_buf` | `coder_utils_absolute_path::test_support::test_path_buf` |
| `test_support::PathExt` | `coder_utils_absolute_path::test_support::PathExt` |
| `test_support::PathBufExt` | `coder_utils_absolute_path::test_support::PathBufExt` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_absolute_path (lib.rs)"]
        APB["struct AbsolutePathBuf(PathBuf)\nSerialize · Deserialize · JsonSchema · TS"]
        GUARD["struct AbsolutePathBufGuard\n(RAII thread-local base)"]
        TLS["thread_local ABSOLUTE_PATH_BASE\nRefCell(Option(PathBuf))"]
        SYMLINK["canonicalize_preserving_symlinks\ncanonicalize_existing_preserving_symlinks"]
        HELPERS["normalize_path_for_platform\nnormalize_windows_device_path\nis_windows_drive_absolute_path\nshould_preserve_logical_path"]
        TRAITS["impl AsRef Path · Deref\nimpl From · TryFrom\nimpl Deserialize"]
    end

    subgraph modabs["mod absolutize (privé — adapté MIT)"]
        ABSABS["absolutize() — fallible\nabsolutize_from() — infaillible"]
        NORM["normalize_path()"]
        PWB["path_with_base()\nUnix / Windows"]
        ABSABS --> NORM
        ABSABS --> PWB
    end

    subgraph modts["pub mod test_support"]
        TPB["test_path_buf()"]
        PEXT["trait PathExt (.abs())"]
        PBEXT["trait PathBufExt (.abs())"]
        PEXT --> APB
        PBEXT --> PEXT
    end

    APB -->|"construit via"| ABSABS
    APB -->|"~ via"| DIRS["dirs::home_dir()"]
    APB -->|"canonicalize via"| DUNCE["dunce::canonicalize"]
    SYMLINK -->|"canonicalize via"| DUNCE
    SYMLINK --> HELPERS
    GUARD -->|"écrit / réinitialise"| TLS
    TRAITS -->|"Deserialize lit"| TLS
    TRAITS -->|"Deserialize résout via"| ABSABS
    APB -.->|"JsonSchema"| SCHEMARS["schemars"]
    APB -.->|"TS type"| TSRS["ts-rs"]
```

## 6. Diagramme de flux (construction d'un `AbsolutePathBuf`)

```mermaid
flowchart TD
    A["Appel constructeur\nresolve_path_against_base / from_absolute_path\n/ from_absolute_path_checked"] --> B["maybe_expand_home_directory(path)"]
    B --> C{"Préfixe tilde ?"}
    C -->|oui| D["home_dir().join(reste)"]
    C -->|non| E["path.to_path_buf() inchangé"]
    D & E --> F["normalize_path_for_platform(expanded)"]
    F --> G{"Windows ET préfixe verbatim ?"}
    G -->|oui| H["normalize_windows_device_path\nsupp. double-backslash préfixe"]
    G -->|non| I["Cow::Borrowed (inchangé)"]
    H & I --> J{"Quelle variante ?"}
    J -->|"resolve_path_against_base"| K["absolutize_from(expanded, base)\npath_with_base + normalize_path\ninfaillible"]
    J -->|"from_absolute_path"| L["absolutize(expanded)\nsi absolu : normalize_path\nsinon : current_dir() + normalize_path"]
    J -->|"from_absolute_path_checked"| M{"expanded.is_absolute() ?"}
    M -->|non| N["Err(InvalidInput)"]
    M -->|oui| O["absolutize_from(expanded, racine)\ninfaillible"]
    K & L & O --> P["AbsolutePathBuf(résultat normalisé)"]
```

## 7. Diagramme de séquence (désérialisation avec `AbsolutePathBufGuard`)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (ex. coder-config)"
    participant Guard as "AbsolutePathBufGuard"
    participant TLS as "ABSOLUTE_PATH_BASE (thread_local)"
    participant Serde as "serde_json::from_str"
    participant Deser as "AbsolutePathBuf::deserialize"
    participant Abs as "resolve_path_against_base"

    Caller->>Guard: AbsolutePathBufGuard::new(&base_path)
    Guard->>TLS: borrow_mut() = Some(base_path.clone())
    Guard-->>Caller: "guard (RAII)"

    Caller->>Serde: "from_str::<AbsolutePathBuf>(&json)"
    Serde->>Deser: deserialize(deserializer)
    Deser->>Deser: PathBuf::deserialize → raw_path
    Deser->>TLS: borrow() → Some(base)
    alt "raw_path relatif ET base présente"
        Deser->>Abs: resolve_path_against_base(raw_path, base)
        Abs-->>Deser: AbsolutePathBuf
    else "raw_path absolu ET base absente"
        Deser->>Deser: from_absolute_path(raw_path)
        Deser-->>Deser: AbsolutePathBuf
    else "raw_path relatif ET base absente"
        Deser-->>Serde: "Err(deserialized without a base path)"
    end
    Serde-->>Caller: "Ok(AbsolutePathBuf) ou Err"

    Caller->>Guard: drop(guard)
    Guard->>TLS: borrow_mut() = None
```

## 8. Points d'attention

- **Normalisation ≠ canonicalisation** : `AbsolutePathBuf` résout les `.` et
  `..` lexicalement mais **ne suit pas les liens symboliques** et **ne vérifie
  pas l'existence** des composants. Pour un chemin physiquement réel, utiliser
  `canonicalize()` ou les fonctions `canonicalize_*_preserving_symlinks`.

- **`dunce` pour la canonicalisation** : `std::fs::canonicalize` peut retourner
  des chemins avec le préfixe verbatim `\\?\` sur Windows, incompatibles avec
  certaines API Win32. `dunce::canonicalize` les supprime automatiquement.
  `normalize_windows_device_path` fait la même chose à la construction, sans
  accès FS.

- **Garde thread-local non réentrant** : `AbsolutePathBufGuard::new` écrase
  silencieusement toute base précédente. Si deux gardes coexistent sur le même
  thread, la destruction du premier remet la base à `None` même si le second est
  encore actif. La désérialisation doit rester sur le même thread que la création
  du garde.

- **`parent()` et `ancestors()` avec `debug_assert`** : en mode debug, une
  assertion vérifie que le résultat est bien absolu. Un `AbsolutePathBuf`
  contenant uniquement la racine (`/` ou `C:\`) retourne `None` pour `parent()`.

- **`absolutize::path_with_base` sur Windows** : les chemins drive-relatifs
  (`D:foo` sans `\`) sont résolus en greffant le corps de la base sur le préfixe
  du chemin (`D:` + racine de base + segments de base + segments du chemin).
  Ce comportement correspond à `cmd.exe` mais peut surprendre.

- **`maybe_expand_home_directory` ignore les chemins `~user`** : seuls `~`,
  `~/…` et (sur Windows) `~\…` sont expansés. La forme `~alice/...` est laissée
  telle quelle — pas d'expansion par nom d'utilisateur.

- **Module `test_support` visible en production** : il est `pub` et donc
  accessible par toutes les crates dépendantes, pas uniquement dans les tests.
  Le trait `PathExt::abs()` utilise `#[expect(clippy::expect_used)]` car une
  panique y est acceptable dans un contexte de test.

- **Adaptation de `path-absolutize 3.1.1`** : le module `absolutize` est une
  copie locale (en-tête MIT en tête de fichier `absolutize.rs`) permettant de
  rendre la normalisation avec base explicite infaillible. La crate upstream
  n'est pas déclarée dans `Cargo.toml`.

- **`canonicalize_preserving_symlinks` tolère les chemins manquants** : si
  `dunce::canonicalize` échoue (fichier absent), la fonction retourne le chemin
  logique normalisé sans erreur. À l'inverse, `canonicalize_existing_preserving_symlinks`
  propage l'erreur — à utiliser pour valider l'existence en amont.

- **Pas de doctests** (`doctest = false`) : la couverture vient des `mod tests`
  dans `lib.rs` (17 tests) et `absolutize.rs` (8 tests), dont plusieurs sont
  conditionnels à la plateforme (`#[cfg(unix)]`, `#[cfg(windows)]`,
  `#[cfg(target_os = "windows")]`). Un test subprocess (`from_absolute_path_does_not_read_current_dir_when_path_is_absolute`)
  vérifie le comportement sans répertoire courant en relançant le binaire de
  test dans un processus fils.
