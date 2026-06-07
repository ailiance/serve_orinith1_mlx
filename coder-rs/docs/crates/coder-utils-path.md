# coder-utils-path

> Normalisation de chemins, résolution de chaînes de liens symboliques avec
> détection de cycles, et écriture atomique de fichiers — utilitaires partagés
> entre toutes les crates Coder qui manipulent le système de fichiers.

| | |
|---|---|
| **Couche** | 1 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-path` regroupe des fonctions utilitaires de bas niveau pour la
manipulation de chemins système :

- **Normalisation pour la comparaison** : résolution des symlinks via
  `canonicalize()` suivie d'une normalisation WSL (les chemins
  `/mnt/<drive>/…` sont mis en minuscules pour compenser
  l'insensibilité à la casse des systèmes de fichiers Windows montés
  sous WSL).
- **Normalisation pour le répertoire de travail natif** : sur Windows,
  suppression des préfixes verbatim `\\?\` via `dunce::simplified`.
- **Résolution de symlinks avec write-path sûr** : suit une chaîne de
  symlinks jusqu'au fichier final tout en gardant un chemin d'écriture
  stable ; détecte les cycles via un `HashSet` de chemins visités.
- **Écriture atomique** : écriture via un `NamedTempFile` dans le même
  répertoire que la cible, puis `persist()` (renommage atomique).
- **Détection WSL** : inspecte `WSL_DISTRO_NAME` et `/proc/version`
  pour déterminer si le processus tourne sous WSL.

**Frontières** : la crate ne fait aucune I/O réseau, ne dépend d'aucun
service d'application, et n'expose aucun état mutable global.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-utils-absolute-path` — type `AbsolutePathBuf` et méthodes
    `from_absolute_path`, `resolve_path_against_base`, `into_path_buf`.
- **Dépendances externes notables** :
  - `dunce` — simplification des chemins verbatim Windows (`\\?\…`).
  - `tempfile` — `NamedTempFile` pour l'écriture atomique.
  - `pretty_assertions` (dev).
- **Crates dépendantes** (qui l'utilisent) :
  `coder-cli`, `coder-config`, `coder-core`, `coder-rollout`,
  `coder-thread-store`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique : déclare `mod env` (réexporte `is_wsl`), implémente toutes les fonctions de normalisation et d'I/O, héberge les fonctions privées de normalisation WSL. |
| `env` | `pub(crate)` (`mod env`) | Détection WSL via variable d'environnement et lecture de `/proc/version`. Seule `is_wsl` est réexportée publiquement. |
| `tests` (`path_utils_tests.rs`) | privé (`#[cfg(test)]`) | Tests unitaires organisés en sous-modules : `symlinks` (Unix), `wsl` (Linux), `native_workdir`, `path_comparison`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct SymlinkWritePaths` | **pub** | racine | Résultat de `resolve_symlink_write_paths` : `read_path: Option<PathBuf>` (cible finale, `None` si cycle ou erreur), `write_path: PathBuf` (chemin sûr pour l'écriture, original en cas d'échec). |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `is_wsl() -> bool` | **pub** | `env` | Retourne `true` si le processus tourne sous WSL. Sur Linux : vérifie `WSL_DISTRO_NAME` puis `/proc/version` (contient "microsoft"). Toujours `false` hors Linux. |
| `normalize_for_path_comparison(path: impl AsRef<Path>) -> std::io::Result<PathBuf>` | **pub** | racine | Canonicalise le chemin (`canonicalize()`) puis applique la normalisation WSL. Utilisé pour comparer deux chemins indépendamment des variations de casse ou de préfixe. |
| `paths_match_after_normalization(left: impl AsRef<Path>, right: impl AsRef<Path>) -> bool` | **pub** | racine | Compare deux chemins après normalisation. Si l'une des normalisations échoue (chemin inexistant), se replie sur l'égalité directe. |
| `normalize_for_native_workdir(path: impl AsRef<Path>) -> PathBuf` | **pub** | racine | Sur Windows, simplifie les préfixes verbatim via `dunce::simplified`. Identité sur les autres OS. |
| `resolve_symlink_write_paths(path: &Path) -> io::Result<SymlinkWritePaths>` | **pub** | racine | Suit la chaîne de symlinks jusqu'au fichier terminal. Détecte les cycles via un `HashSet`. En cas de cycle, d'erreur de metadata ou de lecture de lien, retourne `read_path: None` et `write_path` = chemin absolu original. |
| `write_atomically(write_path: &Path, contents: &str) -> io::Result<()>` | **pub** | racine | Crée les répertoires parents si nécessaire, écrit via `NamedTempFile::new_in(parent)` puis `persist()` (renommage atomique sur le même FS). |
| `normalize_for_wsl(path: PathBuf) -> PathBuf` | privé | racine | Wrapper interne : appelle `normalize_for_wsl_with_flag` avec le résultat de `env::is_wsl()`. |
| `normalize_for_native_workdir_with_flag(path: PathBuf, is_windows: bool) -> PathBuf` | privé | racine | Implémentation testable de la simplification Windows (paramètre booléen au lieu de `cfg!(windows)`). |
| `normalize_for_wsl_with_flag(path: PathBuf, is_wsl: bool) -> PathBuf` | privé | racine | Implémentation testable : si `is_wsl` et chemin sous `/mnt/<drive>`, applique `lower_ascii_path`. |
| `is_wsl_case_insensitive_path(path: &Path) -> bool` | privé | racine | Vérifie que le chemin commence par `/mnt/<lettre-unique>` (composants : RootDir / "mnt" / lettre ASCII unique). Retourne toujours `false` hors Linux. |
| `ascii_eq_ignore_case(left: &[u8], right: &[u8]) -> bool` | privé `#[cfg(target_os = "linux")]` | racine | Comparaison insensible à la casse ASCII sans allocation. |
| `lower_ascii_path(path: PathBuf) -> PathBuf` | privé `#[cfg(target_os = "linux")]` | racine | Met en minuscules tous les octets ASCII du chemin via les extensions `OsStrExt`/`OsStringExt`. |
| `lower_ascii_path(path: PathBuf) -> PathBuf` | privé `#[cfg(not(target_os = "linux"))]` | racine | Identité (retourne le chemin inchangé). |

### 4.3 Constantes / statiques

Aucune constante ou variable statique définie dans cette crate.

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `is_wsl` | `env::is_wsl` |

> Les autres items publics (`normalize_for_path_comparison`,
> `paths_match_after_normalization`, `normalize_for_native_workdir`,
> `resolve_symlink_write_paths`, `write_atomically`, `SymlinkWritePaths`)
> sont définis directement dans `lib.rs` sans `pub use`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_path (lib.rs)"]
        PUB["API publique\nnormalize_for_path_comparison\npaths_match_after_normalization\nnormalize_for_native_workdir\nresolve_symlink_write_paths\nwrite_atomically\nSymlinkWritePaths"]
        PRIV["Helpers privés\nnormalize_for_wsl\nnormalize_for_wsl_with_flag\nnormalize_for_native_workdir_with_flag\nis_wsl_case_insensitive_path\nlower_ascii_path\nascii_eq_ignore_case"]
    end

    subgraph modenv["mod env (pub crate)"]
        ISWSL["is_wsl()"]
    end

    PUB -->|"pub use"| ISWSL
    PUB --> PRIV
    PRIV --> ISWSL

    PUB -.->|"AbsolutePathBuf"| ABSPATH["coder-utils-absolute-path"]
    PUB -.->|"NamedTempFile"| TEMPFILE["tempfile"]
    PRIV -.->|"simplified()"| DUNCE["dunce"]
```

## 6. Diagramme de flux (résolution de symlinks)

```mermaid
flowchart TD
    A["resolve_symlink_write_paths(path)"] --> B["AbsolutePathBuf::from_absolute_path → root"]
    B --> C["current = root.clone()"]
    C --> LOOP["boucle"]
    LOOP --> D["symlink_metadata(current)"]
    D -->|"NotFound"| R1["Ok — read_path: Some(current), write_path: current"]
    D -->|"autre Err"| R2["Ok — read_path: None, write_path: root"]
    D -->|"Ok(meta)"| E{"is_symlink ?"}
    E -->|"non"| R3["Ok — read_path: Some(current), write_path: current"]
    E -->|"oui"| F{"visited.insert(current) ?"}
    F -->|"déjà vu (cycle)"| R4["Ok — read_path: None, write_path: root"]
    F -->|"nouveau"| G["read_link(current)"]
    G -->|"Err"| R5["Ok — read_path: None, write_path: root"]
    G -->|"Ok(target)"| H{"target absolu ?"}
    H -->|"oui"| I["AbsolutePathBuf::from_absolute_path(target)"]
    H -->|"relatif"| J["AbsolutePathBuf::resolve_path_against_base(target, parent)"]
    I -->|"Err"| R6["Ok — read_path: None, write_path: root"]
    J -->|"Err"| R6
    I -->|"Ok(next)"| K["current = next"]
    J -->|"Ok(next)"| K
    K --> LOOP
```

## 7. Diagramme de séquence (écriture atomique)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante"
    participant WA as "write_atomically"
    participant FS as "Système de fichiers"
    participant TMP as "NamedTempFile"

    Caller->>WA: write_atomically(write_path, contents)
    WA->>FS: write_path.parent() → parent_dir
    WA->>FS: create_dir_all(parent_dir)
    FS-->>WA: Ok(())
    WA->>TMP: NamedTempFile::new_in(parent_dir)
    TMP-->>WA: Ok(tmp)
    WA->>FS: fs::write(tmp.path(), contents)
    FS-->>WA: Ok(())
    WA->>TMP: tmp.persist(write_path)
    Note over TMP,FS: rename() atomique — même FS garanti
    TMP-->>WA: Ok(())
    WA-->>Caller: Ok(())
```

## 8. Points d'attention

- **Flags booléens pour la testabilité** : `normalize_for_wsl_with_flag` et
  `normalize_for_native_workdir_with_flag` acceptent un booléen en lieu et
  place de `cfg!(target_os)` / `cfg!(windows)`. Cela permet aux tests
  d'exercer les branches spécifiques à chaque OS depuis n'importe quelle
  plateforme.
- **`lower_ascii_path` et les chemins WSL** : l'implémentation Linux itère sur
  les _octets_ du chemin (via `OsStrExt::as_bytes`) sans décodage UTF-8,
  ce qui est correct car les composants de chemin Windows montés sous WSL
  sont tous ASCII. L'implémentation non-Linux est une identité.
- **`resolve_symlink_write_paths` ne limite pas la profondeur** : les cycles
  sont détectés via `HashSet`, mais une chaîne de symlinks très longue
  (non cyclique) sera suivie indéfiniment. En pratique, le VFS du noyau
  impose une limite (Linux : 40 niveaux).
- **`AbsolutePathBuf::from_absolute_path` sur un chemin relatif** : l'appel
  peut échouer (chemin non absolu). La fonction `resolve_symlink_write_paths`
  gère ce cas avec `unwrap_or_else` (repli sur `path.to_path_buf()`), ce
  qui est le seul `unwrap_or_else` toléré dans cette crate.
- **`write_atomically` ne garantit l'atomicité que sur le même FS** : le
  `NamedTempFile` est créé dans le répertoire parent de la cible. Si le
  parent et la cible se trouvent sur des FS différents, `persist()` peut
  échouer avec `EXDEV`. Ce cas est hors scope dans l'usage actuel.
- **Aucun `unsafe`**, aucun `unwrap`/`expect` en code de production.
