# coder-install-context

> Détecte et expose le contexte d'installation du binaire `coder` au démarrage :
> méthode d'installation (standalone, npm, bun, brew, autre), structure des
> répertoires du paquet, et localisation des ressources embarquées (ripgrep, zsh).

| | |
|---|---|
| **Couche** | 2 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-install-context` résout, une seule fois au démarrage, la question
« comment et où Coder a-t-il été installé ? ». Elle inspecte le chemin de
l'exécutable courant, les variables d'environnement de gestionnaire de paquets
(`AILIANCE_CODER_MANAGED_BY_NPM`, `AILIANCE_CODER_MANAGED_BY_BUN`) et le
répertoire `coder_home` pour produire un `InstallContext` immuable mémorisé dans
un `OnceLock` statique.

Le résultat sert aux crates de plus haut niveau à localiser les ressources
embarquées (binaire `rg`, interpréteur `zsh`) sans connaître l'arborescence
interne de chaque format d'installation.

**Ce que la crate ne fait PAS** :

- Elle ne modifie pas le système de fichiers.
- Elle ne gère pas la mise à jour ni le téléchargement de paquets.
- Elle n'expose aucune logique de lancement de processus.
- Elle ne tient pas compte des préférences utilisateur ni de la configuration.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-utils-absolute-path` — type `AbsolutePathBuf` garantissant des chemins
    absolus canoniques sans `unsafe`.
  - `coder-utils-home-dir` — résolution du répertoire `coder_home`
    (`~/.ailiance_coder` par défaut).
- **Dépendances externes notables** : aucune dépendance externe directe (la crate
  utilise uniquement la bibliothèque standard Rust). En développement :
  `pretty_assertions` et `tempfile` (dev-dependencies).
- **Crates dépendantes** (qui l'utilisent) :
  `coder-cli`, `coder-core`, `coder-linux-sandbox`, `coder-thread-store`,
  `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier source : définit tous les types, constantes, fonctions publiques et privées, ainsi que le module de tests. |
| `mod tests` | privé (`#[cfg(test)]`) | Tests d'intégration in-process : crée des arborescences temporaires avec `tempfile` et vérifie la détection de chaque mode d'installation. |

> La crate est monofichier ; il n'y a pas de sous-modules séparés.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum StandalonePlatform` | **pub** | racine | Discriminant de plateforme pour une installation standalone : `Unix` ou `Windows`. |
| `StandalonePlatform::Unix` | **pub** | racine | Variante — toutes plateformes non-Windows. |
| `StandalonePlatform::Windows` | **pub** | racine | Variante — Windows. |
| `struct CoderPackageLayout` | **pub** | racine | Décrit l'arborescence d'un paquet Coder « nouvelle génération » (`bin/`, `coder-resources/`, `coder-path/`, `coder-package.json`). |
| `struct InstallContext` | **pub** | racine | Contexte complet d'installation : méthode de démarrage + éventuelle structure de paquet. Singleton global via `OnceLock`. |
| `enum InstallMethod` | **pub** | racine | Méthode d'installation détectée parmi cinq variantes. |
| `InstallMethod::Standalone { release_dir, resources_dir, platform }` | **pub** | racine | Variante — installation gérée par le gestionnaire de releases autonome de Coder. |
| `InstallMethod::Npm` | **pub** | racine | Variante — shim `coder.js` géré par npm. |
| `InstallMethod::Bun` | **pub** | racine | Variante — shim `coder.js` géré par bun. |
| `InstallMethod::Brew` | **pub** | racine | Variante — binaire issu d'un préfixe Homebrew (`/opt/homebrew` ou `/usr/local`). macOS uniquement. |
| `InstallMethod::Other` | **pub** | racine | Variante — tout autre contexte : `cargo run`, binaires intégrés, lanceurs personnalisés, tests. |
| `impl InstallContext` | **pub** | racine | Méthodes associées sur `InstallContext`. |
| `impl CoderPackageLayout` | privé | racine | Méthode de construction interne de `CoderPackageLayout`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `InstallContext::from_exe(is_macos: bool, current_exe: Option<&Path>, managed_by_npm: bool, managed_by_bun: bool) -> Self` | **pub** | racine | Construit un `InstallContext` à partir du chemin de l'exécutable et des drapeaux de gestionnaire. Résout `coder_home` en appelant `coder_utils_home_dir::find_coder_home()`. |
| `InstallContext::from_exe_with_coder_home(is_macos: bool, current_exe: Option<&Path>, managed_by_npm: bool, managed_by_bun: bool, coder_home: Option<&Path>) -> Self` | privé | racine | Variante testable de `from_exe` : accepte `coder_home` en paramètre au lieu de le résoudre depuis l'environnement. |
| `InstallContext::current() -> &'static Self` | **pub** | racine | Retourne le singleton `InstallContext` global, initialisé une seule fois via `OnceLock`. Lit `std::env::current_exe()` et les variables d'environnement `AILIANCE_CODER_MANAGED_BY_NPM` / `AILIANCE_CODER_MANAGED_BY_BUN`. |
| `InstallContext::rg_command(&self) -> PathBuf` | **pub** | racine | Retourne le chemin vers `rg` (ripgrep). Cherche d'abord dans `package_layout.path_dir`, puis dans `resources_dir` de l'installation standalone, et repasse sur le nom `rg` / `rg.exe` par défaut. |
| `InstallContext::bundled_resource(&self, file_name: impl AsRef<Path>) -> Option<AbsolutePathBuf>` | **pub** | racine | Localise une ressource embarquée par nom de fichier. Cherche d'abord dans `package_layout.resources_dir`, puis dans `resources_dir` standalone. Retourne `None` si introuvable ou si le chemin pointe vers un répertoire. |
| `InstallContext::bundled_zsh_path(&self) -> Option<AbsolutePathBuf>` | **pub** | racine | Retourne le chemin vers le binaire `zsh` embarqué (`coder-resources/zsh/bin/zsh`). Toujours `None` sur Windows (`cfg!(windows)`). |
| `InstallContext::bundled_zsh_bin_dir(&self) -> Option<AbsolutePathBuf>` | **pub** | racine | Retourne le répertoire parent du `zsh` embarqué (`coder-resources/zsh/bin/`). `None` si `bundled_zsh_path()` retourne `None`. |
| `CoderPackageLayout::from_exe(exe_path: &Path) -> Option<Self>` | privé | racine | Tente de reconnaître un paquet Coder « nouvelle génération » à partir du chemin de l'exécutable : vérifie que le parent s'appelle `bin` et que la racine du paquet contient `coder-package.json`. |
| `install_method_from_exe(exe_path: &Path, coder_home: Option<&Path>, package_layout: Option<&CoderPackageLayout>, is_macos: bool) -> InstallMethod` | privé | racine | Orchestre la détection de la méthode d'installation hors npm/bun : tente standalone, puis Homebrew, sinon `Other`. |
| `standalone_install_method(exe_path: &Path, coder_home: Option<&Path>, package_layout: Option<&CoderPackageLayout>) -> Option<InstallMethod>` | privé | racine | Vérifie que le répertoire de release est un sous-chemin de `<coder_home>/packages/standalone/releases/`. Retourne `Some(InstallMethod::Standalone { … })` ou `None`. |
| `canonical_absolute_path(path: &Path) -> Option<AbsolutePathBuf>` | privé | racine | Canonicalise un chemin via `std::fs::canonicalize`, puis le convertit en `AbsolutePathBuf`. Retourne `None` en cas d'erreur I/O. |
| `standalone_platform() -> StandalonePlatform` | privé | racine | Retourne `StandalonePlatform::Windows` sur Windows, `StandalonePlatform::Unix` sinon. Résolu à la compilation via `cfg!(windows)`. |
| `existing_dir(path: AbsolutePathBuf) -> Option<AbsolutePathBuf>` | privé | racine | Retourne `Some(path)` si le chemin est un répertoire existant, `None` sinon. |
| `default_rg_command() -> PathBuf` | privé | racine | Retourne `PathBuf::from("rg.exe")` sur Windows, `PathBuf::from("rg")` ailleurs. |
| `zsh_resource_path() -> PathBuf` | privé | racine | Construit le chemin relatif `zsh/bin/zsh` à l'intérieur du répertoire de ressources. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `BIN_DIRNAME` | privé `const &str` | racine | `"bin"` — nom du sous-répertoire contenant l'exécutable dans un paquet nouvelle génération. |
| `PACKAGE_METADATA_FILENAME` | privé `const &str` | racine | `"coder-package.json"` — fichier sentinelle signalant une racine de paquet. |
| `PATH_DIRNAME` | privé `const &str` | racine | `"coder-path"` — sous-répertoire ajouté au `PATH` (contient `rg`, etc.). |
| `RELEASES_DIRNAME` | privé `const &str` | racine | `"releases"` — composant du chemin vers les releases standalone. |
| `RESOURCES_DIRNAME` | privé `const &str` | racine | `"coder-resources"` — sous-répertoire des ressources embarquées. |
| `STANDALONE_PACKAGES_DIRNAME` | privé `const &str` | racine | `"standalone"` — composant du chemin standalone (`packages/standalone/releases/`). |
| `ZSH_DIRNAME` | privé `const &str` | racine | `"zsh"` — sous-répertoire des ressources zsh dans `coder-resources`. |
| `INSTALL_CONTEXT` | privé `static OnceLock<InstallContext>` | racine | Singleton global initialisé une seule fois lors du premier appel à `InstallContext::current()`. |
| `TEST_RESOURCE_NAME` | privé `const &str` (`#[cfg(test)]`) | `tests` | `"coder-test-helper"` — nom de fichier de ressource factice utilisé dans les tests. |

### 4.4 API publique exportée (`pub use`)

Aucun réexport `pub use`. Tous les items publics (`InstallContext`, `InstallMethod`,
`CoderPackageLayout`, `StandalonePlatform`) sont définis directement dans `lib.rs`
et accessibles sans réexport.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_install_context (lib.rs)"]
        SINGLETON["static INSTALL_CONTEXT\n(OnceLock)"]
        IC["struct InstallContext\n{ method, package_layout }"]
        IM["enum InstallMethod\nStandalone | Npm | Bun | Brew | Other"]
        CPL["struct CoderPackageLayout\n{ package_dir, bin_dir, resources_dir, path_dir }"]
        SP["enum StandalonePlatform\nUnix | Windows"]
        SINGLETON -->|"initialise (once)"| IC
        IC --> IM
        IC --> CPL
        IM -->|"variante Standalone"| SP
    end

    subgraph helpers["Fonctions privées"]
        FME["install_method_from_exe()"]
        SIM["standalone_install_method()"]
        CAP["canonical_absolute_path()"]
        SPLAT["standalone_platform()"]
        EXDIR["existing_dir()"]
        DRG["default_rg_command()"]
        ZRP["zsh_resource_path()"]
    end

    IC -->|"construit via"| FME
    FME --> SIM
    SIM --> CAP
    FME --> SPLAT
    CPL -->|"construit via"| CAP
    CPL -->|"vérifie"| EXDIR

    crate -.->|"AbsolutePathBuf"| ABSLIB["coder-utils-absolute-path"]
    crate -.->|"find_coder_home()"| HOMEDIR["coder-utils-home-dir"]
```

## 6. Diagramme de flux (détection de la méthode d'installation)

```mermaid
flowchart TD
    A["InstallContext::current()"] --> B["OnceLock déjà initialisé ?"]
    B -->|oui| Z0["retourne &'static InstallContext"]
    B -->|non| C["from_exe(is_macos, current_exe, npm, bun)"]
    C --> D["find_coder_home() → coder_home"]
    D --> E["CoderPackageLayout::from_exe(exe_path)"]
    E --> F{"exe_path canonicalisable ?"}
    F -->|non| G["package_layout = None"]
    F -->|oui| H{"parent == 'bin' ET coder-package.json présent ?"}
    H -->|non| G
    H -->|oui| I["package_layout = Some(CoderPackageLayout)"]
    G & I --> J{"managed_by_npm ?"}
    J -->|oui| K["method = Npm"]
    J -->|non| L{"managed_by_bun ?"}
    L -->|oui| M["method = Bun"]
    L -->|non| N{"current_exe fourni ?"}
    N -->|non| O["method = Other"]
    N -->|oui| P["install_method_from_exe()"]
    P --> Q{"release_dir sous packages/standalone/releases/ ?"}
    Q -->|oui| R["method = Standalone { release_dir, resources_dir, platform }"]
    Q -->|non| S{"is_macos ET préfixe /opt/homebrew ou /usr/local ?"}
    S -->|oui| T["method = Brew"]
    S -->|non| O
    K & M & R & T & O --> U["InstallContext { method, package_layout }"]
    U --> V["INSTALL_CONTEXT.set(context)"]
    V --> Z0
```

## 7. Diagramme de séquence (résolution d'une ressource embarquée)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (ex. coder-core)"
    participant IC as "InstallContext"
    participant FS as "Système de fichiers"

    Caller->>IC: current()
    IC-->>Caller: "&'static InstallContext"

    Caller->>IC: bundled_resource("mon-helper")
    IC->>IC: package_layout.resources_dir présent ?
    alt "package_layout.resources_dir = Some(dir)"
        IC->>FS: dir.join('mon-helper').is_file() ?
        FS-->>IC: true
        IC-->>Caller: Some(AbsolutePathBuf)
    else "package_layout absent ou resources_dir = None"
        IC->>IC: method == Standalone { resources_dir: Some(dir) } ?
        alt "oui"
            IC->>FS: dir.join('mon-helper').is_file() ?
            FS-->>IC: true
            IC-->>Caller: Some(AbsolutePathBuf)
        else "non ou fichier introuvable"
            IC-->>Caller: None
        end
    end

    Caller->>IC: rg_command()
    IC->>IC: package_layout.path_dir présent ?
    alt "path_dir = Some(dir) ET rg est un fichier"
        IC->>FS: dir.join('rg').is_file() ?
        FS-->>IC: true
        IC-->>Caller: "PathBuf (chemin bundlé)"
    else "Standalone resources_dir ET rg est un fichier"
        IC->>FS: resources_dir.join('rg').is_file() ?
        FS-->>IC: true
        IC-->>Caller: "PathBuf (chemin bundlé)"
    else "aucune ressource trouvée"
        IC-->>Caller: "PathBuf::from('rg') — commande PATH système"
    end
```

## 8. Points d'attention

- **Singleton non réinitialisable** : `INSTALL_CONTEXT` est un `OnceLock` global.
  Une fois initialisé par le premier appel à `current()`, il est figé pour la
  durée de vie du processus. Les tests qui nécessitent des contextes différents
  doivent utiliser `from_exe_with_coder_home()` directement (méthode privée,
  utilisée uniquement dans les tests `#[cfg(test)]`).

- **Ordre de priorité des sources de `resources_dir`** : pour `rg_command()` et
  `bundled_resource()`, `package_layout.path_dir` / `package_layout.resources_dir`
  sont consultés **avant** `InstallMethod::Standalone.resources_dir`. Les deux
  peuvent coexister (test `standalone_package_layout_keeps_standalone_install_method`).

- **Détection Homebrew limitée à macOS** : la vérification de préfixe
  (`/opt/homebrew`, `/usr/local`) n'est tentée que si `is_macos = true`. Sur
  Linux, un exécutable dans `/usr/local/bin` atterrit en `InstallMethod::Other`.

- **`bundled_zsh_path` toujours `None` sur Windows** : la condition est résolue à
  la compilation via `cfg!(windows)`, sans test de chemin.

- **Canonicalisation requise** : toutes les comparaisons de chemins
  (`starts_with`, égalité de `AbsolutePathBuf`) opèrent sur des chemins
  **canonicalisés**. Un chemin contenant des liens symboliques non résolus peut
  échapper à la détection standalone. `canonical_absolute_path()` retourne `None`
  si le fichier n'existe pas sur le FS au moment de l'appel.

- **Rebrand en cours** : les variables d'environnement (`AILIANCE_CODER_MANAGED_BY_NPM`,
  `AILIANCE_CODER_MANAGED_BY_BUN`) et le chemin `~/.ailiance_coder` portent encore
  le préfixe `ailiance_coder` de l'ancienne marque (ex-Codex). Les constantes de
  noms de répertoires (`coder-path`, `coder-resources`, `coder-package.json`) ont
  déjà été migrées vers `coder`.

- **`existing_dir` ne suit pas les liens symboliques** : `path.is_dir()` suit les
  liens symboliques par défaut sur la plupart des OS, mais la canonicalisation
  préalable dans `CoderPackageLayout::from_exe` garantit que les chemins stockés
  sont réels.

- **Pas de doctests** (`doctest = false`) : la couverture est assurée par les
  huit tests dans `mod tests`, qui couvrent les cas : standalone legacy, standalone
  sans ressources, paquet nouvelle génération, paquet standalone + layout, npm +
  layout, repli `rg` sans `coder-path`, ressources ignorées si répertoire, npm/bun
  prioritaires, Homebrew sur macOS.
