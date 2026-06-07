# coder-file-system

> Définit le contrat d'abstraction du système de fichiers pour coder-rs :
> le trait asynchrone `ExecutorFileSystem`, les structures d'options/métadonnées,
> et le contexte de bac à sable (`FileSystemSandboxContext`) qui conditionne
> l'exécution des opérations sous politique de sécurité.

| | |
|---|---|
| **Couche** | 4 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-file-system` est la **couche d'abstraction du système de fichiers** du
monorepo coder-rs. Elle définit l'interface unique (`ExecutorFileSystem`) que
toute implémentation concrète doit satisfaire — qu'il s'agisse d'un accès local
(`std::fs`) ou d'un accès distant via un exécuteur (exec-server).

La crate expose également :

- des **structures d'options** légères (`CreateDirectoryOptions`, `RemoveOptions`,
  `CopyOptions`) pour paramétrer les opérations ;
- `FileMetadata` et `ReadDirectoryEntry` pour représenter les résultats des
  introspections de chemin et de répertoire ;
- `FileSystemSandboxContext`, structure sérialisable décrivant la **politique de
  bac à sable** (landlock, sandbox Windows, profil de permissions) appliquée lors
  de chaque appel.

**Frontières** : la crate ne contient **aucune implémentation** concrète de
`ExecutorFileSystem` (ni locale ni distante) — elle pose uniquement le contrat.
Elle ne fait aucune I/O, ne gère pas de CLI, et n'exécute aucune logique métier
au-delà de la construction et de l'inspection de `FileSystemSandboxContext`.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-protocol` — fournit les types de permission (`PermissionProfile`,
    `FileSystemSandboxPolicy`, `FileSystemSandboxKind`, `FileSystemPath`,
    `FileSystemSpecialPath`, `NetworkSandboxPolicy`, `SandboxEnforcement`,
    `SandboxPolicy`) et la configuration sandbox Windows (`WindowsSandboxLevel`).
  - `coder-utils-absolute-path` — fournit `AbsolutePathBuf`, type de chemin
    absolu garanti non-relatif.
- **Dépendances externes notables** :
  - `async-trait` — macro permettant aux traits d'avoir des méthodes `async fn`
    (limitation stable Rust au moment de l'écriture).
  - `serde` (feature `derive`) — sérialisation/désérialisation de
    `FileSystemSandboxContext` (format camelCase).
- **Crates dépendantes** (qui utilisent cette crate) :
  `coder-config`, `coder-exec-server`, `coder-git-utils`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier source. Déclare tous les types, le trait, le type alias, et la fonction utilitaire privée. Aucun sous-module. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct CreateDirectoryOptions` | **pub** | racine | Options pour la création de répertoire. Champ `recursive: bool` — crée les dossiers parents si `true`. |
| `struct RemoveOptions` | **pub** | racine | Options pour la suppression. Champs `recursive: bool` (suppression récursive) et `force: bool` (ignore les erreurs si absent). |
| `struct CopyOptions` | **pub** | racine | Options pour la copie. Champ `recursive: bool` — copie récursive d'arborescence si `true`. |
| `struct FileMetadata` | **pub** | racine | Métadonnées d'un chemin : `is_directory`, `is_file`, `is_symlink` (bool), `created_at_ms`, `modified_at_ms` (i64, epoch ms). |
| `struct ReadDirectoryEntry` | **pub** | racine | Entrée d'un listage de répertoire : `file_name: String`, `is_directory: bool`, `is_file: bool`. |
| `struct FileSystemSandboxContext` | **pub** | racine | Contexte de bac à sable transmis à chaque opération FS. Sérialisable en camelCase JSON. Champs : `permissions: PermissionProfile`, `cwd: Option<AbsolutePathBuf>`, `windows_sandbox_level: WindowsSandboxLevel`, `windows_sandbox_private_desktop: bool`, `use_legacy_landlock: bool`. |
| `impl FileSystemSandboxContext` | **pub** | racine | Bloc d'implémentation exposant les constructeurs et méthodes d'inspection du contexte. |
| `trait ExecutorFileSystem` | **pub** | racine | Contrat asynchrone d'accès au système de fichiers. Bound `Send + Sync`. Dix méthodes (neuf abstraites, une avec implémentation par défaut). |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `FileSystemSandboxContext::from_legacy_sandbox_policy(sandbox_policy: SandboxPolicy, cwd: AbsolutePathBuf) -> Self` | **pub** | racine | Construit un contexte depuis l'ancienne `SandboxPolicy` protocolaire. Dérive `FileSystemSandboxPolicy`, `SandboxEnforcement` et `NetworkSandboxPolicy`, puis délègue à `from_permission_profile_with_cwd`. |
| `FileSystemSandboxContext::from_permission_profile(permissions: PermissionProfile) -> Self` | **pub** | racine | Construit un contexte sans répertoire de travail (`cwd = None`). |
| `FileSystemSandboxContext::from_permission_profile_with_cwd(permissions: PermissionProfile, cwd: AbsolutePathBuf) -> Self` | **pub** | racine | Construit un contexte avec répertoire de travail explicite (`cwd = Some(cwd)`). |
| `FileSystemSandboxContext::from_permissions_and_cwd(permissions: PermissionProfile, cwd: Option<AbsolutePathBuf>) -> Self` | privé | racine | Constructeur interne commun : initialise `windows_sandbox_level = Disabled`, `windows_sandbox_private_desktop = false`, `use_legacy_landlock = false`. |
| `FileSystemSandboxContext::should_run_in_sandbox(&self) -> bool` | **pub** | racine | Retourne `true` si la politique FS est `Restricted` et n'accorde pas l'accès complet en écriture disque. |
| `FileSystemSandboxContext::has_cwd_dependent_permissions(&self) -> bool` | **pub** | racine | Retourne `true` si la politique FS contient des entrées relatives à `cwd` (glob non-absolu ou `ProjectRoots`). |
| `FileSystemSandboxContext::drop_cwd_if_unused(mut self) -> Self` | **pub** | racine | Efface `cwd` si aucune entrée de permission n'en dépend (optimisation de sérialisation). |
| `file_system_policy_has_cwd_dependent_entries(file_system_policy: &FileSystemSandboxPolicy) -> bool` | privé | racine | Itère sur les entrées de la politique et détecte les chemins relatifs (`GlobPattern` non-absolu) ou spéciaux (`ProjectRoots`). |
| `ExecutorFileSystem::canonicalize(&self, path: &AbsolutePathBuf, sandbox: Option<&FileSystemSandboxContext>) -> FileSystemResult<AbsolutePathBuf>` | **pub** (abstraite) | racine | Résout les liens symboliques et normalise le chemin dans le contexte de l'environnement d'exécution. |
| `ExecutorFileSystem::join(&self, base_path: &AbsolutePathBuf, path: &Path) -> FileSystemResult<AbsolutePathBuf>` | **pub** (abstraite) | racine | Joint lexicalement un chemin relatif `path` sur un chemin absolu `base_path`. |
| `ExecutorFileSystem::parent(&self, path: &AbsolutePathBuf) -> FileSystemResult<Option<AbsolutePathBuf>>` | **pub** (abstraite) | racine | Retourne le répertoire parent du chemin, ou `None` si le chemin est une racine. |
| `ExecutorFileSystem::read_file(&self, path: &AbsolutePathBuf, sandbox: Option<&FileSystemSandboxContext>) -> FileSystemResult<Vec<u8>>` | **pub** (abstraite) | racine | Lit le contenu brut (octets) du fichier désigné. |
| `ExecutorFileSystem::read_file_text(&self, path: &AbsolutePathBuf, sandbox: Option<&FileSystemSandboxContext>) -> FileSystemResult<String>` | **pub** (défaut) | racine | Lit le fichier puis décode en UTF-8 ; retourne `InvalidData` si l'encodage est invalide. Implémentation par défaut sur le trait. |
| `ExecutorFileSystem::write_file(&self, path: &AbsolutePathBuf, contents: Vec<u8>, sandbox: Option<&FileSystemSandboxContext>) -> FileSystemResult<()>` | **pub** (abstraite) | racine | Écrase ou crée le fichier avec le contenu fourni. |
| `ExecutorFileSystem::create_directory(&self, path: &AbsolutePathBuf, create_directory_options: CreateDirectoryOptions, sandbox: Option<&FileSystemSandboxContext>) -> FileSystemResult<()>` | **pub** (abstraite) | racine | Crée un répertoire, éventuellement de manière récursive. |
| `ExecutorFileSystem::get_metadata(&self, path: &AbsolutePathBuf, sandbox: Option<&FileSystemSandboxContext>) -> FileSystemResult<FileMetadata>` | **pub** (abstraite) | racine | Retourne les métadonnées du chemin (type, horodatages). |
| `ExecutorFileSystem::read_directory(&self, path: &AbsolutePathBuf, sandbox: Option<&FileSystemSandboxContext>) -> FileSystemResult<Vec<ReadDirectoryEntry>>` | **pub** (abstraite) | racine | Liste les entrées d'un répertoire. |
| `ExecutorFileSystem::remove(&self, path: &AbsolutePathBuf, remove_options: RemoveOptions, sandbox: Option<&FileSystemSandboxContext>) -> FileSystemResult<()>` | **pub** (abstraite) | racine | Supprime un fichier ou répertoire selon les options. |
| `ExecutorFileSystem::copy(&self, source_path: &AbsolutePathBuf, destination_path: &AbsolutePathBuf, copy_options: CopyOptions, sandbox: Option<&FileSystemSandboxContext>) -> FileSystemResult<()>` | **pub** (abstraite) | racine | Copie un fichier ou une arborescence selon les options. |

### 4.3 Constantes / statiques

Aucune constante ni statique dans cette crate.

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` — tous les symboles publics sont définis directement dans
`lib.rs` et exportés par leur position dans le module racine.

| Symbole réexporté de coder-protocol (via `use`) | Rôle dans cette crate |
|---|---|
| `coder_protocol::config_types::WindowsSandboxLevel` | Type du champ `windows_sandbox_level` de `FileSystemSandboxContext` |
| `coder_protocol::models::PermissionProfile` | Type du champ `permissions` de `FileSystemSandboxContext` |
| `coder_protocol::models::SandboxEnforcement` | Utilisé dans `from_legacy_sandbox_policy` |
| `coder_protocol::permissions::FileSystemPath` | Discriminé dans `file_system_policy_has_cwd_dependent_entries` |
| `coder_protocol::permissions::FileSystemSandboxKind` | Discriminé dans `should_run_in_sandbox` |
| `coder_protocol::permissions::FileSystemSandboxPolicy` | Politique FS extraite de `PermissionProfile` |
| `coder_protocol::permissions::FileSystemSpecialPath` | Variante `ProjectRoots` discriminée dans la fonction privée |
| `coder_protocol::permissions::NetworkSandboxPolicy` | Utilisé dans `from_legacy_sandbox_policy` |
| `coder_protocol::protocol::SandboxPolicy` | Paramètre de `from_legacy_sandbox_policy` |
| `coder_utils_absolute_path::AbsolutePathBuf` | Type de chemin absolu garanti |

> Ces `use` sont internes à l'implémentation ; ils ne constituent pas des
> réexports publics de la crate.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_file_system (lib.rs)"]
        TRAIT["ExecutorFileSystem (trait pub)\ncanonicalize / join / parent\nread_file / read_file_text\nwrite_file / create_directory\nget_metadata / read_directory\nremove / copy"]
        CTX["FileSystemSandboxContext (struct pub)\nfrom_legacy_sandbox_policy\nfrom_permission_profile\nfrom_permission_profile_with_cwd\nshould_run_in_sandbox\nhas_cwd_dependent_permissions\ndrop_cwd_if_unused"]
        PRIV["file_system_policy_has_cwd_dependent_entries (privé)"]
        OPTS["Options (struct pub)\nCreateDirectoryOptions\nRemoveOptions\nCopyOptions"]
        META["Résultats (struct pub)\nFileMetadata\nReadDirectoryEntry"]
        ALIAS["FileSystemResult = io::Result"]
        CTX --> PRIV
        CTX --> TRAIT
    end

    subgraph proto["coder-protocol"]
        PP["PermissionProfile"]
        FSP["FileSystemSandboxPolicy"]
        SP["SandboxPolicy"]
        WSL["WindowsSandboxLevel"]
    end

    subgraph abspath["coder-utils-absolute-path"]
        APB["AbsolutePathBuf"]
    end

    subgraph consumers["Crates dépendantes"]
        CFG["coder-config"]
        EXEC["coder-exec-server"]
        GIT["coder-git-utils"]
    end

    CTX -.->|"utilise"| PP
    CTX -.->|"utilise"| FSP
    CTX -.->|"utilise"| SP
    CTX -.->|"utilise"| WSL
    TRAIT -.->|"utilise"| APB
    CTX -.->|"utilise"| APB

    CFG -->|"impl ExecutorFileSystem"| TRAIT
    EXEC -->|"impl ExecutorFileSystem"| TRAIT
    GIT -->|"impl ExecutorFileSystem"| TRAIT
```

## 6. Diagramme de flux (construction et inspection de FileSystemSandboxContext)

```mermaid
flowchart TD
    A["Appelant possède SandboxPolicy + AbsolutePathBuf"] --> B["from_legacy_sandbox_policy(policy, cwd)"]
    B --> C["FileSystemSandboxPolicy::from_legacy_sandbox_policy_for_cwd(&policy, &cwd)"]
    C --> D["SandboxEnforcement::from_legacy_sandbox_policy(&policy)"]
    D --> E["NetworkSandboxPolicy::from(&policy)"]
    E --> F["PermissionProfile::from_runtime_permissions_with_enforcement(enforcement, &fs_policy, net_policy)"]
    F --> G["from_permission_profile_with_cwd(permissions, cwd)"]
    G --> H["from_permissions_and_cwd(permissions, Some(cwd))"]
    H --> I["FileSystemSandboxContext initialisé\nwindows_sandbox_level = Disabled\nwindows_sandbox_private_desktop = false\nuse_legacy_landlock = false"]

    I --> J{"should_run_in_sandbox ?"}
    J -->|"kind == Restricted\net pas full disk write"| K["Exécution dans le bac à sable"]
    J -->|"sinon"| L["Exécution directe"]

    I --> M{"has_cwd_dependent_permissions ?"}
    M -->|"entrée GlobPattern non-absolu\nou ProjectRoots"| N["cwd conservé"]
    M -->|"aucune entrée cwd-dépendante"| O["drop_cwd_if_unused → cwd = None"]
```

## 7. Diagramme de séquence (appel à read_file_text via ExecutorFileSystem)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (ex. coder-config)"
    participant FS as "impl ExecutorFileSystem (concrète)"
    participant Default as "read_file_text (défaut trait)"
    participant ReadFile as "read_file (abstraite)"
    participant Sandbox as "FileSystemSandboxContext"

    Caller->>Default: read_file_text(&path, Some(&sandbox_ctx))
    Default->>ReadFile: read_file(&path, Some(&sandbox_ctx))
    ReadFile->>Sandbox: inspection des permissions (dans l'impl concrète)
    alt chemin autorisé
        ReadFile-->>Default: Ok(Vec<u8>)
        Default->>Default: String::from_utf8(bytes)
        alt UTF-8 valide
            Default-->>Caller: Ok(String)
        else encodage invalide
            Default-->>Caller: Err(InvalidData)
        end
    else chemin refusé par le sandbox
        ReadFile-->>Default: Err(PermissionDenied)
        Default-->>Caller: Err(PermissionDenied)
    end
```

## 8. Points d'attention

- **Aucune implémentation concrète** : `coder-file-system` ne contient que le
  trait et les types de support. Toute logique d'accès disque (local ou distant)
  est déléguée aux crates dépendantes (`coder-exec-server`, `coder-config`,
  `coder-git-utils`). Ce choix évite les dépendances transitives sur `tokio` ou
  `std::fs` au niveau de la couche de contrat.

- **`async-trait`** : le trait utilise la macro `#[async_trait]` car Rust stable
  n'autorisait pas `async fn` dans les traits au moment de la conception. Une
  migration vers `async fn in trait` (stabilisé en Rust 1.75) serait envisageable
  sans changement de comportement.

- **`read_file_text` implémentation par défaut** : c'est la seule méthode du
  trait avec un corps. Elle délègue à `read_file` et ajoute uniquement le décodage
  UTF-8 avec `io::ErrorKind::InvalidData`. Les implémentations concrètes peuvent
  la surcharger pour une version optimisée (lecture directe en texte).

- **`FileSystemSandboxContext` sérialisable** : la struct dérive `serde::Serialize`
  et `serde::Deserialize` en camelCase. Le champ `cwd` est omis de la
  sérialisation si `None` (`skip_serializing_if`). C'est la seule struct de la
  crate qui traverse une frontière réseau (envoyée par `coder-exec-server` à un
  sandbox distant).

- **`drop_cwd_if_unused`** : cette méthode consomme `self` par valeur (`mut self`)
  et retourne un `Self` allégé. Son usage est une optimisation de sérialisation
  pour ne pas transporter un `AbsolutePathBuf` inutile.

- **Détection `cwd`-dépendante** : la fonction privée
  `file_system_policy_has_cwd_dependent_entries` couvre deux cas :
  (1) un `GlobPattern` dont le chemin n'est pas absolu (relatif au `cwd` à la
  résolution), et (2) la variante `FileSystemSpecialPath::ProjectRoots` qui
  désigne les racines de projet calculées depuis le répertoire de travail. Tout
  autre variant (`Path` absolu, `Special` non-`ProjectRoots`) est considéré
  indépendant du `cwd`.

- **Tests désactivés** : `test = false` et `doctest = false` dans `Cargo.toml`.
  La crate ne contient donc ni `#[cfg(test)]` ni exemples compilés. La couverture
  vient des tests d'intégration des crates dépendantes qui implémentent le trait.

- **`FileSystemResult<T>`** : alias de `io::Result<T>`. Ce choix maintient la
  compatibilité avec l'écosystème `std::io` sans introduire un type d'erreur
  propriétaire — les implémentations peuvent mapper vers les variantes standard
  (`PermissionDenied`, `NotFound`, `InvalidData`, etc.).
