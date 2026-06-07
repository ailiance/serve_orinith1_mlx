# coder-bwrap

> Binaire Linux-uniquement qui encapsule le moteur de sandboxing
> [bubblewrap](https://github.com/containers/bubblewrap) : compile les sources C
> vendorisées à la construction Cargo et délègue l'exécution à `bwrap_main` via
> FFI.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne workspace) |
| **Type** | bin (`bwrap`) |
| **Édition / version** | workspace |
| **Doctests** | n/a (binaire) |

---

## 1. Rôle et responsabilité

`coder-bwrap` produit un exécutable `bwrap` compilé dans l'arbre Cargo. Son
unique responsabilité est de fournir un binaire de sandboxing Linux (bubblewrap)
**sans dépendance sur un paquet système** `bwrap` préinstallé.

Le `build.rs` compile les quatre fichiers C de bubblewrap (`bubblewrap.c`,
`bind-mount.c`, `network.c`, `utils.c`) en une archive statique
`standalone_bwrap` via la crate `cc`, renomme le symbole `main` en
`bwrap_main`, puis lie `libcap`. Le `main.rs` Rust construit le vecteur
`argv` C-compatible et appelle `bwrap_main` via `unsafe extern "C"`.

**Frontières** : la crate ne contient **aucune** logique de sandboxing propre ;
tout vient du code C vendorisé. Elle ne produit aucune `lib` et n'est pas
utilisée comme dépendance workspace par d'autres crates.

**Statut** : aucune crate du workspace ne déclare `coder-bwrap` en dépendance —
c'est un binaire autonome livré dans la distribution Coder.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune**.
- **Dépendances externes notables** :
  - `libc` (target Linux uniquement) — types C (`c_int`, `c_char`).
  - `cc` (build-dep) — compilation des sources C vendorisées.
  - `pkg-config` (build-dep) — détection de `libcap`.
  - Sources C vendorisées : `coder-rs/vendor/bubblewrap/` (ou
    `AILIANCE_CODER_BWRAP_SOURCE_DIR`).
- **Crates dépendantes** : **aucune** — binaire terminal, non consommé comme lib.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `src/main.rs` | — | Point d'entrée conditionnel (3 variantes `cfg`) ; construit `argv` et appelle `bwrap_main` via FFI. |
| `build.rs` | — | Script de construction : détecte libcap, compile les sources C, pose le flag `cfg(bwrap_available)`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

_Aucun type défini._

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `main()` (variant `cfg(all(target_os="linux", bwrap_available))`) | privé | `main.rs` | Construit le vecteur `argv` C, appelle `bwrap_main` via FFI et propage le code de retour. |
| `main()` (variant `cfg(all(target_os="linux", not(bwrap_available)))`) | privé | `main.rs` | Panique avec message d'erreur explicatif (bubblewrap non compilé). |
| `main()` (variant `cfg(not(target_os="linux"))`) | privé | `main.rs` | Panique — OS non supporté. |
| `fn main()` | privé | `build.rs` | Orchestre la détection de la cible, les rerun-if-changed, et délègue à `try_build_bwrap`. |
| `fn try_build_bwrap() -> Result<(), String>` | privé | `build.rs` | Lit les chemins, appelle `pkg-config` pour libcap, écrit `config.h`, compile les 4 sources C, link libcap, pose `cfg(bwrap_available)`. |
| `fn resolve_bwrap_source_dir(manifest_dir: &Path) -> Result<PathBuf, String>` | privé | `build.rs` | Résout le répertoire source bubblewrap : `AILIANCE_CODER_BWRAP_SOURCE_DIR` en priorité, sinon `vendor/bubblewrap`. |
| `unsafe extern "C" fn bwrap_main(argc: libc::c_int, argv: *const *const c_char) -> libc::c_int` | privé (déclaration FFI) | `main.rs` | Symbole C compilé depuis bubblewrap.c, renommé via `-Dmain=bwrap_main`. |

### 4.3 Constantes / statiques

_Aucune._

### 4.4 API publique exportée (`pub use`)

_Binaire — pas d'API publique._

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph build["build.rs (build-time)"]
        RESOLVE["resolve_bwrap_source_dir"]
        TBW["try_build_bwrap"]
        PKGCFG["pkg-config → libcap"]
        CC["cc::Build → standalone_bwrap.a"]
        CFG["cfg(bwrap_available)"]
        TBW --> RESOLVE
        TBW --> PKGCFG
        TBW --> CC
        TBW --> CFG
    end

    subgraph src["src/main.rs (runtime)"]
        MAIN_OK["main (Linux + bwrap_available)\nConstruit argv C-compatible\nAppelle bwrap_main via FFI"]
        MAIN_MISS["main (Linux, pas bwrap)\npanic! message explicatif"]
        MAIN_OS["main (non-Linux)\npanic! OS non supporté"]
    end

    VENDOR["vendor/bubblewrap/*.c\n(bubblewrap.c, bind-mount.c\nnetwork.c, utils.c)"] --> CC
    CC -->|"link statique"| MAIN_OK
    PKGCFG -->|"libcap headers + libs"| CC
    CFG -->|"cfg gate"| MAIN_OK
```

## 6. Diagramme de flux (démarrage du binaire)

```mermaid
flowchart TD
    A["cargo run / exécution bwrap"] --> B{"target_os == linux ?"}
    B -->|non| PANIC_OS["panic: bwrap is only supported on Linux"]
    B -->|oui| C{"cfg(bwrap_available) ?"}
    C -->|non| PANIC_MISS["panic: bubblewrap not available in this build"]
    C -->|oui| D["std::env::args_os() → CString par arg"]
    D --> E["Construire argv_ptrs: Vec *const c_char (null-terminé)"]
    E --> F["unsafe bwrap_main(argc, argv_ptrs.as_ptr())"]
    F --> G["std::process::exit(exit_code)"]
```

## 7. Diagramme de séquence (build.rs — compilation bubblewrap)

```mermaid
sequenceDiagram
    participant Cargo as "Cargo (build système)"
    participant Build as "build.rs"
    participant PkgCfg as "pkg-config"
    participant CC as "cc::Build"
    participant FS as "Système de fichiers"

    Cargo->>Build: Exécuter build.rs
    Build->>Build: Vérifier target_os == linux
    alt linux
        Build->>Build: resolve_bwrap_source_dir()
        Build->>PkgCfg: probe("libcap")
        PkgCfg-->>Build: include_paths, link_paths, libs
        Build->>FS: Écrire OUT_DIR/config.h
        Build->>CC: Ajouter bubblewrap.c, bind-mount.c, network.c, utils.c
        Build->>CC: -D_GNU_SOURCE -Dmain=bwrap_main -idirafter(libcap headers)
        CC-->>Build: standalone_bwrap.a liée
        Build->>Cargo: rustc-cfg=bwrap_available
        Build->>Cargo: rustc-link-lib=cap
    else non-linux ou SKIP
        Build->>Cargo: (aucune action de compilation)
    end
```

## 8. Points d'attention

- **`unsafe` FFI inévitable** : l'appel à `bwrap_main` est le seul `unsafe` du
  binaire. Le commentaire `SAFETY` documente les invariants : le vecteur
  `argv_ptrs` est null-terminé et ses pointeurs restent valides pendant toute la
  durée de l'appel (les `CString` propriétaires sont conservées dans `cstrings`).
- **`unwrap_or_else` / `panic!` dans `main`** : le projet interdit généralement
  `unwrap` et `panic`, mais ici c'est volontaire — une conversion `argv` en
  `CString` ne peut échouer que si un argument contient un octet nul, ce qui est
  un cas fatal légitime pour un point d'entrée.
- **Flag `cfg(bwrap_available)`** : custom cfg enregistré via
  `cargo:rustc-check-cfg`. Sans lui, `rustc` lancerait un warning sur un cfg
  inconnu. Sa présence ou son absence conditionne lequel des trois `main` est
  compilé.
- **Source personnalisable** : la variable `AILIANCE_CODER_BWRAP_SOURCE_DIR`
  permet d'utiliser un checkout bubblewrap alternatif (utile pour les builds
  cross ou pour patcher la version vendorisée). Si la variable est définie mais
  que le chemin n'existe pas, `build.rs` échoue explicitement.
- **Crate sans dépendant workspace** : aucune autre crate ne l'importe. C'est un
  binaire de distribution — son absence ne bloque aucune autre compilation.
- **Linux-only** : `libc` n'est déclaré que dans `[target.'cfg(target_os =
  "linux")'.dependencies]`. Sur macOS/Windows, la crate compile (les deux `main`
  de fallback ne dépendent pas de `libc`) mais le binaire ne fait que paniquer.
