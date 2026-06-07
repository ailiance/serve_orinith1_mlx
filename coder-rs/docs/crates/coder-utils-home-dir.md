# coder-utils-home-dir

> Résolution du répertoire de configuration Coder (`~/.ailiance_coder`) avec
> prise en charge de la variable d'environnement `AILIANCE_CODER_HOME` pour
> le surcharger ; valide l'existence et le type du chemin quand la variable
> est définie, et retourne un `AbsolutePathBuf` canonicalisé.

| | |
|---|---|
| **Couche** | 1 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-home-dir` expose une seule fonction publique, `find_coder_home()`,
qui détermine le répertoire racine de configuration et de données de Coder
(le « coder home »). La logique est la suivante :

1. Si la variable d'environnement `AILIANCE_CODER_HOME` est définie et non vide,
   son contenu est utilisé comme chemin. La crate vérifie alors que :
   - le chemin **existe** sur le système de fichiers ;
   - il s'agit bien d'un **répertoire** (pas d'un fichier ou d'un lien brisé) ;
   - le chemin peut être **canonicalisé** (les erreurs de canonicalisation sont
     remontées avec un message contextualisé).
2. Si la variable est absente ou vide, le chemin par défaut `~/.ailiance_coder`
   est construit à partir du répertoire home de l'utilisateur courant
   (`dirs::home_dir()`). Dans ce cas, **aucune vérification d'existence** n'est
   effectuée.

Dans les deux cas, le résultat est un `AbsolutePathBuf` normalisé (via
`coder-utils-absolute-path`).

**Ce que la crate ne fait PAS** :

- Elle ne crée pas le répertoire si celui-ci est absent.
- Elle ne gère pas les sous-répertoires internes (plugins, config, releases…).
- Elle n'expose aucune logique de migration ou de versionnage du répertoire.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-utils-absolute-path` — type `AbsolutePathBuf` et normalisation.
- **Dépendances externes notables** :
  - `dirs` — résolution du répertoire home de l'utilisateur (`home_dir()`).
  - `pretty_assertions`, `tempfile` (dev) — tests.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-install-context`, `coder-core`, `coder-arg0`, `coder-tui`,
  `coder-network-proxy`, `coder-rmcp-client`, `coder-app-server-daemon`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fichier source : définit `find_coder_home` (pub) et `find_coder_home_from_env` (privé), ainsi que le module de tests. |
| `tests` | privé (`#[cfg(test)]`) | Quatre tests couvrant : chemin manquant, fichier au lieu d'un répertoire, répertoire valide (canonicalisation), absence de variable (défaut). |

> La crate est monofichier sans sous-modules.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

Aucun type, struct, enum ou trait défini dans cette crate. L'API repose
entièrement sur des fonctions libres.

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `find_coder_home() -> std::io::Result<AbsolutePathBuf>` | **pub** | racine | Lit `AILIANCE_CODER_HOME` depuis l'environnement (filtre les valeurs vides) et délègue à `find_coder_home_from_env`. Point d'entrée public de la crate. |
| `find_coder_home_from_env(coder_home_env: Option<&str>) -> std::io::Result<AbsolutePathBuf>` | privé | racine | Implémentation testable : résout le coder home à partir d'une valeur de variable d'environnement fournie explicitement ou de `None` pour le chemin par défaut. |

#### Détail de `find_coder_home_from_env`

- **Branche `Some(val)`** (variable définie) :
  1. `std::fs::metadata(path)` — vérifie l'existence ; remplace `NotFound` par
     un message mentionnant `AILIANCE_CODER_HOME`.
  2. `metadata.is_dir()` — retourne `Err(InvalidInput)` si ce n'est pas un
     répertoire.
  3. `path.canonicalize()` — résout les symlinks ; erreur contextualisée.
  4. `AbsolutePathBuf::from_absolute_path(canonical)` — normalisation finale.
- **Branche `None`** (variable absente) :
  1. `dirs::home_dir()` — erreur `NotFound("Could not find home directory")` si
     le home est introuvable.
  2. Pousse `.ailiance_coder` sur le home.
  3. `AbsolutePathBuf::from_absolute_path(p)` — normalisation (pas de
     vérification d'existence).

### 4.3 Constantes / statiques

Aucune constante ni statique définie dans cette crate.

### 4.4 API publique exportée (`pub use`)

Aucun réexport `pub use`. L'unique item public est :

| Item | Chemin d'accès |
|---|---|
| `find_coder_home` | `coder_utils_home_dir::find_coder_home` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_home_dir (lib.rs)"]
        FCH["find_coder_home() — pub\nlit AILIANCE_CODER_HOME depuis env"]
        FCHE["find_coder_home_from_env(Option) — privé\nlogique de résolution"]
        FCH -->|"délègue"| FCHE
    end

    subgraph branche_some["Branche Some(val) — variable définie"]
        META["std::fs::metadata(path)\nvérif existence"]
        ISDIR["metadata.is_dir()\nvérif type répertoire"]
        CANON["path.canonicalize()\nrésolution symlinks"]
        APB1["AbsolutePathBuf::from_absolute_path\nnormalisation"]
        META --> ISDIR --> CANON --> APB1
    end

    subgraph branche_none["Branche None — valeur par défaut"]
        HOME["dirs::home_dir()"]
        PUSH[".push('.ailiance_coder')"]
        APB2["AbsolutePathBuf::from_absolute_path\nnormalisation sans vérif existence"]
        HOME --> PUSH --> APB2
    end

    FCHE -->|"Some(val)"| META
    FCHE -->|"None"| HOME

    crate -.->|"AbsolutePathBuf"| ABSLIB["coder-utils-absolute-path"]
    crate -.->|"home_dir()"| DIRS["dirs"]
```

## 6. Diagramme de flux (résolution du coder home)

```mermaid
flowchart TD
    A["find_coder_home()"] --> B["std::env::var('AILIANCE_CODER_HOME')"]
    B --> C{"Définie et non vide ?"}
    C -->|non| D["dirs::home_dir()"]
    D --> E{"home trouvé ?"}
    E -->|non| F["Err(NotFound)\n'Could not find home directory'"]
    E -->|oui| G["home.push('.ailiance_coder')"]
    G --> H["AbsolutePathBuf::from_absolute_path(p)\n(sans vérif existence)"]
    H --> OK1["Ok(AbsolutePathBuf)"]
    C -->|oui| I["PathBuf::from(val)"]
    I --> J["std::fs::metadata(path)"]
    J --> K{"Erreur ?"}
    K -->|"NotFound"| L["Err(NotFound)\n'AILIANCE_CODER_HOME points to X, but that path does not exist'"]
    K -->|"autre"| M["Err(kind)\n'failed to read AILIANCE_CODER_HOME X: ...'"]
    K -->|ok| N["metadata.is_dir() ?"]
    N -->|non| O["Err(InvalidInput)\n'...path is not a directory'"]
    N -->|oui| P["path.canonicalize()"]
    P --> Q{"Erreur ?"}
    Q -->|oui| R["Err(kind)\n'failed to canonicalize AILIANCE_CODER_HOME X: ...'"]
    Q -->|non| S["AbsolutePathBuf::from_absolute_path(canonical)"]
    S --> OK2["Ok(AbsolutePathBuf)"]
```

## 7. Diagramme de séquence (appel depuis `coder-install-context`)

```mermaid
sequenceDiagram
    participant IC as "InstallContext::from_exe"
    participant HDir as "find_coder_home()"
    participant Env as "std::env"
    participant FS as "Système de fichiers"
    participant Dirs as "dirs::home_dir()"
    participant APB as "AbsolutePathBuf::from_absolute_path"

    IC->>HDir: find_coder_home()
    HDir->>Env: var("AILIANCE_CODER_HOME")
    alt "AILIANCE_CODER_HOME définie et non vide"
        Env-->>HDir: Some(val)
        HDir->>FS: metadata(val)
        FS-->>HDir: Ok(metadata)
        HDir->>HDir: metadata.is_dir() ?
        HDir->>FS: canonicalize(val)
        FS-->>HDir: Ok(canonical)
        HDir->>APB: from_absolute_path(canonical)
        APB-->>HDir: Ok(AbsolutePathBuf)
    else "AILIANCE_CODER_HOME absente ou vide"
        Env-->>HDir: None
        HDir->>Dirs: home_dir()
        Dirs-->>HDir: Some(home)
        HDir->>HDir: home.push('.ailiance_coder')
        HDir->>APB: from_absolute_path(p)
        APB-->>HDir: Ok(AbsolutePathBuf)
    end
    HDir-->>IC: Ok(AbsolutePathBuf) ou Err
    IC->>IC: coder_home.as_deref() → Option<&Path>
```

## 8. Points d'attention

- **Asymétrie de validation entre les deux branches** : quand `AILIANCE_CODER_HOME`
  est définie, l'existence et le type du chemin sont vérifiés (erreur fatale si
  absent ou non-répertoire). Quand la variable est absente, `~/.ailiance_coder`
  est retourné **sans vérification d'existence** — le répertoire peut ne pas
  encore exister (il est créé par d'autres crates au premier démarrage).

- **Canonicalisation uniquement sur la branche `Some`** : la branche par défaut
  utilise `AbsolutePathBuf::from_absolute_path` (normalisation lexicale) et non
  `canonicalize`. Si `~` contient des symlinks, le chemin retourné peut différer
  du chemin physique réel.

- **Variable d'environnement avec préfixe `ailiance_coder`** : `AILIANCE_CODER_HOME`
  et le répertoire `.ailiance_coder` portent encore l'ancien nom de marque
  (rebrand ex-Codex en cours). Le préfixe sera probablement migré vers `CODER_`
  dans une version future.

- **`dirs::home_dir()` vs `dirs::home_dir()` dans `coder-utils-absolute-path`** :
  la même dépendance `dirs` est utilisée ici pour `home_dir()` et dans
  `coder-utils-absolute-path` pour l'expansion de `~`. Les deux appellent la
  même implémentation mais de façon indépendante — pas de cache partagé.

- **Pas de doctests** (`doctest = false`) : les quatre tests dans `mod tests`
  couvrent les cas nominaux et d'erreur via `find_coder_home_from_env` (fonction
  privée appelée directement dans les tests pour éviter de polluer
  l'environnement de test avec `std::env::set_var`).

- **Pas de gestion de `std::env::set_var` dans les tests** : les tests passent
  la valeur de la variable directement à `find_coder_home_from_env`, ce qui
  les rend sûrs dans un contexte multithread (pas de mutation globale de
  l'environnement).
