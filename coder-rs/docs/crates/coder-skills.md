# coder-skills

> Installation des skills système embarquées : extrait les skills Coder
> pré-packagées (embedded via `include_dir!`) dans
> `CODER_HOME/skills/.system` avec un mécanisme de cache par empreinte pour
> éviter les réinstallations inutiles au démarrage.

| | |
|---|---|
| **Couche** | 1 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-skills` est responsable du cycle de vie des **skills système** de
Coder : des skills pré-construites, embarquées dans le binaire via
`include_dir!` au moment de la compilation, et extraites sur le système de
fichiers lors du démarrage de l'application.

Elle implémente un **cache par empreinte** (hash de l'arborescence embarquée)
pour ne réécrire les fichiers sur disque que si le contenu a changé depuis la
dernière installation.

**Ce que fait la crate :**
1. Calculer une empreinte hexadécimale (`DefaultHasher`) de l'ensemble des
   fichiers et répertoires embarqués.
2. Comparer cette empreinte au fichier marqueur
   `.ailiance_coder-system-skills.marker` existant.
3. Si l'empreinte correspond : skip (retour immédiat).
4. Sinon : supprimer l'ancienne arborescence, extraire la nouvelle, écrire le
   marqueur.

**Ce que la crate ne fait PAS :** installation de skills utilisateur,
téléchargement réseau, validation des skills, chargement à l'exécution.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-utils-absolute-path` — type `AbsolutePathBuf` (chemin absolu
    garanti à la compilation).
- **Dépendances externes notables** :
  - `include_dir` (workspace) — embedding statique d'un répertoire entier dans
    le binaire via la macro `include_dir!`.
  - `thiserror` (workspace) — dérivé `Error` pour `SystemSkillsError`.
- **Crates dépendantes** (qui l'utilisent) : `coder-core-skills`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Module unique : toutes les fonctions, constantes, le type d'erreur, et le module de test interne. |
| `mod tests` | privé (`#[cfg(test)]`) | Test unitaire `fingerprint_traverses_nested_entries` : vérifie que la traversée de `SYSTEM_SKILLS_DIR` atteint les fichiers imbriqués attendus. |
| `build.rs` | build script | Déclare `cargo:rerun-if-changed` récursivement sur `src/assets/samples/` pour invalider le cache de compilation si un fichier de skill change. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum SystemSkillsError` | **pub** | racine | Erreur unique de la crate. Variante : `Io { action: &'static str, source: std::io::Error }`. Format : `"io error while {action}: {source}"`. Dérivé `Debug`, `thiserror::Error`. |
| `impl SystemSkillsError` | privé | racine | Constructeur privé `io(action, source) -> Self`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `system_cache_root_dir(coder_home: &AbsolutePathBuf) -> AbsolutePathBuf` | **pub** | racine | Retourne `<coder_home>/skills/.system` (chemin de cache des skills système). |
| `install_system_skills(coder_home: &AbsolutePathBuf) -> Result<(), SystemSkillsError>` | **pub** | racine | Point d'entrée principal : crée le répertoire skills, vérifie l'empreinte, supprime l'ancienne arbo si nécessaire, extrait les skills embarquées, écrit le marqueur. |
| `read_marker(path: &AbsolutePathBuf) -> Result<String, SystemSkillsError>` | privé | racine | Lit le fichier marqueur, trim les espaces, retourne le contenu. |
| `embedded_system_skills_fingerprint() -> String` | privé | racine | Calcule l'empreinte hexadécimale de `SYSTEM_SKILLS_DIR` : collecte chemins+hashes, trie, hashe avec salt `v1`. |
| `collect_fingerprint_items(dir: &Dir<'_>, items: &mut Vec<(String, Option<u64>)>)` | privé | racine | Traversée récursive de `include_dir::Dir` : push `(chemin, None)` pour les répertoires, `(chemin, Some(hash_contenu))` pour les fichiers. |
| `write_embedded_dir(dir: &Dir<'_>, dest: &AbsolutePathBuf) -> Result<(), SystemSkillsError>` | privé | racine | Extrait récursivement un `include_dir::Dir` vers `dest` sur disque (`create_dir_all` + `fs::write`). |
| `SystemSkillsError::io(action: &'static str, source: std::io::Error) -> Self` | privé | racine | Constructeur interne de la variante `Io`. |
| `fingerprint_traverses_nested_entries()` | privé (`#[test]`) | `mod tests` | Vérifie que `collect_fingerprint_items` trouve bien `skill-creator/SKILL.md` et `skill-creator/scripts/init_skill.py`. |
| `main()` (build.rs) | — | build script | Déclare les dépendances de rebuild Cargo sur `src/assets/samples/` et tous ses fichiers récursivement. |
| `visit_dir(dir: &Path)` | privé (build.rs) | build script | Traversée récursive pour émettre `cargo:rerun-if-changed` sur chaque entrée. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `SYSTEM_SKILLS_DIR` | privé `const Dir` | racine | `include_dir!("$CARGO_MANIFEST_DIR/src/assets/samples")` — arborescence des skills système embarquée au moment de la compilation. |
| `SYSTEM_SKILLS_DIR_NAME` | privé `const &str` | racine | `".system"` — nom du sous-répertoire de cache dans `skills/`. |
| `SKILLS_DIR_NAME` | privé `const &str` | racine | `"skills"` — nom du répertoire skills dans `CODER_HOME`. |
| `SYSTEM_SKILLS_MARKER_FILENAME` | privé `const &str` | racine | `".ailiance_coder-system-skills.marker"` — nom du fichier d'empreinte. |
| `SYSTEM_SKILLS_MARKER_SALT` | privé `const &str` | racine | `"v1"` — sel de versioning intégré dans l'empreinte pour invalider les caches lors de changements de format. |

### 4.4 API publique exportée (`pub use`)

Aucun réexport — l'API publique est composée de `system_cache_root_dir`,
`install_system_skills`, et `SystemSkillsError`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder-skills (lib.rs)"]
        INSTALL["install_system_skills(coder_home)"]
        ROOTDIR["system_cache_root_dir(coder_home)"]
        FINGER["embedded_system_skills_fingerprint()"]
        COLLECT["collect_fingerprint_items(dir, items)"]
        WRITE["write_embedded_dir(dir, dest)"]
        READMARK["read_marker(path)"]
        ERR["SystemSkillsError\nenum + io()"]

        INSTALL --> ROOTDIR
        INSTALL --> READMARK
        INSTALL --> FINGER
        INSTALL --> WRITE
        FINGER --> COLLECT
        WRITE -.->|"Err"| ERR
        INSTALL -.->|"Err"| ERR
    end

    subgraph embedded["Données embarquées"]
        ASSETS["src/assets/samples/\nimagegen / openai-docs\nplugin-creator / skill-creator\nskill-installer"]
        SKILLSDIR["SYSTEM_SKILLS_DIR\ninclude_dir::Dir (static)"]
        ASSETS -->|"include_dir! à la compilation"| SKILLSDIR
    end

    SKILLSDIR -.->|"utilisé par"| FINGER
    SKILLSDIR -.->|"utilisé par"| WRITE

    ABSPATH["coder-utils-absolute-path\nAbsolutePathBuf"] -.->|"type param"| INSTALL
    INCLUDEDIR["include_dir\n(Dir, DirEntry, File)"] -.-> SKILLSDIR

    BUILD["build.rs\nrerun-if-changed"] -->|"invalide cache si skill modifiée"| ASSETS
    CONSUMER["coder-core-skills\n(dépendant)"] -->|"installe skills système"| INSTALL
```

## 6. Diagramme de flux (`install_system_skills`)

```mermaid
flowchart TD
    A["install_system_skills(coder_home)"] --> B["create_dir_all(skills_root_dir)"]
    B --> C["system_cache_root_dir(coder_home) -> dest_system"]
    C --> D["embedded_system_skills_fingerprint() -> expected"]
    D --> E{"dest_system est un répertoire\nET marker == expected ?"}
    E -->|oui, cache valide| SKIP["return Ok(()) — skip"]
    E -->|non| F{"dest_system existe ?"}
    F -->|oui| G["fs::remove_dir_all(dest_system)"]
    F -->|non| H["write_embedded_dir(SYSTEM_SKILLS_DIR, dest_system)"]
    G --> H
    H --> I["fs::write(marker_path, expected + newline)"]
    I --> OK["return Ok(())"]
```

## 7. Diagramme de séquence (calcul d'empreinte et installation)

```mermaid
sequenceDiagram
    participant App as coder-core-skills
    participant ISS as install_system_skills
    participant FP as embedded_system_skills_fingerprint
    participant FS as Système de fichiers

    App->>ISS: install_system_skills(coder_home)
    ISS->>FS: create_dir_all(skills/)
    ISS->>FP: embedded_system_skills_fingerprint()
    FP->>FP: collect_fingerprint_items(SYSTEM_SKILLS_DIR, items)
    Note over FP: Traverse récursive répertoires + fichiers
    FP->>FP: trier par chemin
    FP->>FP: hasher avec salt "v1" + chemins + hashes contenus
    FP-->>ISS: "a3f2c91d..." (hex)

    ISS->>FS: read marker (.ailiance_coder-system-skills.marker)
    alt marker manquant ou différent
        ISS->>FS: remove_dir_all(.system/) si existe
        ISS->>ISS: write_embedded_dir(SYSTEM_SKILLS_DIR, .system/)
        loop pour chaque entrée embarquée
            ISS->>FS: create_dir_all(sous-répertoire)
            ISS->>FS: fs::write(fichier, contenu embarqué)
        end
        ISS->>FS: fs::write(marker, "a3f2c91d...\n")
    else marker == empreinte
        ISS-->>App: Ok(()) (skip rapide)
    end
    ISS-->>App: Ok(())
```

## 8. Points d'attention

- **`DefaultHasher` non stable** : `std::collections::hash_map::DefaultHasher`
  n'est pas garanti stable entre versions de Rust ou entre plateformes. L'empreinte
  générée peut varier entre compilateurs, ce qui forcerait une réinstallation
  inutile. Pour un usage en production (marker persistant entre versions), un hash
  déterministe (FNV, SipHash fixé, SHA-256) serait plus robuste. Le sel `"v1"`
  permet de forcer une invalidation intentionnelle en cas de changement de format.
- **`write_embedded_dir` est récursif** : pour des arborescences très profondes,
  cela pourrait provoquer un dépassement de pile. En pratique, les skills ont
  2-3 niveaux de profondeur — pas de risque avec la structure actuelle.
- **Suppression totale avant réinstallation** : si `write_embedded_dir` échoue à
  mi-chemin après `remove_dir_all`, l'arborescence `.system` sera partiellement
  extraite et le marqueur absent — la prochaine exécution retentera l'installation
  complète, ce qui est correct.
- **Contenu embarqué** : 5 skills exemples sont intégrées dans le binaire à la
  compilation (`imagegen`, `openai-docs`, `plugin-creator`, `skill-creator`,
  `skill-installer`). Tout fichier ajouté dans `src/assets/samples/` augmente la
  taille du binaire.
- **`build.rs`** émet `cargo:rerun-if-changed` pour chaque fichier
  individuellement (via `visit_dir`), garantissant que l'ajout, la modification
  ou la suppression d'un fichier de skill déclenche une recompilation. Sans cela,
  Cargo ne détecterait pas les changements dans les sous-répertoires.
- **`SYSTEM_SKILLS_MARKER_FILENAME` commence par `.`** : fichier caché sur
  Unix, évitant qu'il soit confondu avec une skill réelle lors d'un listing.
- **Pas de `unsafe`** : la crate est purement safe. `include_dir!` génère des
  données statiques à la compilation sans accès unsafe.
