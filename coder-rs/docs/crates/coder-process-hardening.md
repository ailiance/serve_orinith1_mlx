# coder-process-hardening

> Durcissement de processus pré-`main` : désactivation des core dumps, blocage
> de l'attachement de débogueur (`ptrace` / `PT_DENY_ATTACH`), et suppression
> des variables d'environnement dangereuses (`LD_*`, `DYLD_*`), sur Linux,
> macOS, FreeBSD, OpenBSD et Windows.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-process-hardening` regroupe les mesures de durcissement à appliquer au
plus tôt dans la vie du processus (via `#[ctor::ctor]` dans les binaires qui
l'utilisent). Elle prend en charge :

- **Linux / Android** : `prctl(PR_SET_DUMPABLE, 0)` pour désactiver ptrace et
  le dump ; `setrlimit(RLIMIT_CORE, 0)` pour interdire les core files ;
  suppression des variables `LD_*`.
- **macOS** : `ptrace(PT_DENY_ATTACH, ...)` pour bloquer le débogage ;
  `setrlimit(RLIMIT_CORE, 0)` ; suppression des variables `DYLD_*`.
- **FreeBSD / OpenBSD** : `setrlimit(RLIMIT_CORE, 0)` ; suppression des
  variables `LD_*`.
- **Windows** : point d'extension prévu, actuellement vide (TODO).

Expose également `disable_process_dumping()` comme API publique ciblée Linux
pour une utilisation programmatique.

**Frontières** : la crate ne gère pas les sandboxes (`seccomp`, AppArmor, etc.)
ni les namespaces. Elle n'interagit pas avec le réseau. Les mesures sont
one-shot et non réversibles.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `libc` — `prctl`, `ptrace`, `setrlimit`, `getpid`, `rlimit`,
    constantes `PR_SET_DUMPABLE`, `PT_DENY_ATTACH`, `RLIMIT_CORE`, `SIGTERM`.
  - `pretty_assertions` (dev) — assertions de test lisibles.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-linux-sandbox`, `coder-responses-api-proxy`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Toute la logique. Contient les fonctions publiques et privées, les constantes, et les tests dans `mod tests` (`cfg(all(test, unix))`). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

*(Aucun type struct/enum/trait défini dans cette crate.)*

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `pre_main_hardening()` | **pub** | racine | Point d'entrée principal. Dispatch vers `pre_main_hardening_linux`, `_macos`, `_bsd`, ou `_windows` selon `cfg`. |
| `disable_process_dumping() -> std::io::Result<()>` | **pub** (`cfg(target_os = "linux")`) | racine | Appelle `prctl(PR_SET_DUMPABLE, 0)` en `unsafe` ; retourne `Ok(())` ou `Err(last_os_error())`. |
| `pre_main_hardening_linux()` | `pub(crate)` (`cfg(linux \| android)`) | racine | `prctl(PR_SET_DUMPABLE, 0)` + `set_core_file_size_limit_to_zero()` + `remove_env_vars_with_prefix(b"LD_")`. Appelle `process::exit(PRCTL_FAILED_EXIT_CODE)` en cas d'échec de `prctl`. |
| `pre_main_hardening_macos()` | `pub(crate)` (`cfg(macos)`) | racine | `ptrace(PT_DENY_ATTACH, 0, null, 0)` + `set_core_file_size_limit_to_zero()` + `remove_env_vars_with_prefix(b"DYLD_")`. Appelle `process::exit(PTRACE_DENY_ATTACH_FAILED_EXIT_CODE)` en cas d'échec. |
| `pre_main_hardening_bsd()` | `pub(crate)` (`cfg(freebsd \| openbsd)`) | racine | `set_core_file_size_limit_to_zero()` + `remove_env_vars_with_prefix(b"LD_")`. |
| `pre_main_hardening_windows()` | `pub(crate)` (`cfg(windows)`) | racine | No-op (TODO : durcissement Windows). |
| `set_core_file_size_limit_to_zero()` | privé (`cfg(unix)`) | racine | `setrlimit(RLIMIT_CORE, { 0, 0 })` en `unsafe`. Appelle `process::exit(SET_RLIMIT_CORE_FAILED_EXIT_CODE)` en cas d'échec. |
| `remove_env_vars_with_prefix(prefix: &[u8])` | privé (`cfg(unix)`) | racine | Itère sur `std::env::vars_os()`, collecte les clés commençant par `prefix`, puis appelle `env::remove_var` en `unsafe` pour chacune. |
| `env_keys_with_prefix<I>(vars: I, prefix: &[u8]) -> Vec<OsString>` où `I: IntoIterator<Item = (OsString, OsString)>` | privé (`cfg(unix)`) | racine | Filtre les clés dont les octets bruts commencent par `prefix`. Gère les clés non-UTF-8 via `OsStrExt::as_bytes()`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `PRCTL_FAILED_EXIT_CODE` | privé `const i32` (`cfg(linux \| android)`) | racine | `5` — code de sortie si `prctl(PR_SET_DUMPABLE)` échoue. |
| `PTRACE_DENY_ATTACH_FAILED_EXIT_CODE` | privé `const i32` (`cfg(macos)`) | racine | `6` — code de sortie si `ptrace(PT_DENY_ATTACH)` échoue. |
| `SET_RLIMIT_CORE_FAILED_EXIT_CODE` | privé `const i32` (`cfg(linux \| android \| macos \| freebsd \| netbsd \| openbsd)`) | racine | `7` — code de sortie si `setrlimit(RLIMIT_CORE)` échoue. |

### 4.4 API publique exportée (`pub use`)

*(Aucun `pub use`.)*

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_process_hardening (lib.rs)"]
        PMH["pub fn pre_main_hardening()"]
        DPD["pub fn disable_process_dumping()\ncfg linux"]
        LINUX["pub(crate) fn pre_main_hardening_linux()"]
        MACOS["pub(crate) fn pre_main_hardening_macos()"]
        BSD["pub(crate) fn pre_main_hardening_bsd()"]
        WIN["pub(crate) fn pre_main_hardening_windows()"]
        CORE["fn set_core_file_size_limit_to_zero()\ncfg unix"]
        ENV["fn remove_env_vars_with_prefix(prefix)\ncfg unix"]
        ENVK["fn env_keys_with_prefix(vars, prefix)\ncfg unix"]
    end

    PMH -->|cfg linux| LINUX
    PMH -->|cfg macos| MACOS
    PMH -->|cfg bsd| BSD
    PMH -->|cfg windows| WIN
    LINUX --> CORE
    LINUX --> ENV
    MACOS --> CORE
    MACOS --> ENV
    BSD --> CORE
    BSD --> ENV
    ENV --> ENVK

    LINUX -.->|unsafe libc| PRCTL["libc::prctl\nPR_SET_DUMPABLE"]
    MACOS -.->|unsafe libc| PTRACE["libc::ptrace\nPT_DENY_ATTACH"]
    CORE -.->|unsafe libc| RLIM["libc::setrlimit\nRLIMIT_CORE"]
    ENV -.->|unsafe std| RENV["std::env::remove_var"]
    DPD -.->|unsafe libc| PRCTL
```

## 6. Diagramme de flux (`pre_main_hardening`, Linux)

```mermaid
flowchart TD
    A["pre_main_hardening()"] --> B{"cfg linux ?"}
    B -->|oui| C["prctl(PR_SET_DUMPABLE, 0)"]
    C --> D{"retcode == 0 ?"}
    D -->|non| E["eprintln! + process::exit(5)"]
    D -->|oui| F["setrlimit(RLIMIT_CORE, 0, 0)"]
    F --> G{"retcode == 0 ?"}
    G -->|non| H["eprintln! + process::exit(7)"]
    G -->|oui| I["env_keys_with_prefix(vars_os, 'LD_')"]
    I --> J["for key in keys:\nenv::remove_var(key)"]
    J --> K["retour"]

    B -->|cfg macos| L["ptrace(PT_DENY_ATTACH, 0, null, 0)"]
    L --> M{"retcode == -1 ?"}
    M -->|oui| N["eprintln! + process::exit(6)"]
    M -->|non| O["setrlimit(RLIMIT_CORE, 0, 0)"]
    O --> P["remove_env_vars_with_prefix('DYLD_')"]
    P --> K
```

## 7. Diagramme de séquence (durcissement pré-main, macOS)

```mermaid
sequenceDiagram
    participant Ctor as ctor::ctor (pré-main)
    participant PMH as pre_main_hardening
    participant Libc as libc (FFI)
    participant Env as std::env

    Ctor->>PMH: pre_main_hardening()
    PMH->>Libc: unsafe ptrace(PT_DENY_ATTACH, 0, null_mut(), 0)
    alt retcode == -1
        Libc-->>PMH: -1
        PMH->>PMH: eprintln! erreur
        PMH->>PMH: process::exit(6)
    else retcode == 0
        Libc-->>PMH: 0
    end
    PMH->>Libc: unsafe setrlimit(RLIMIT_CORE, rlim{0,0})
    alt retcode != 0
        Libc-->>PMH: -1
        PMH->>PMH: eprintln! + process::exit(7)
    else ok
        Libc-->>PMH: 0
    end
    PMH->>Env: vars_os() → iterator
    Env-->>PMH: [(OsString, OsString), ...]
    PMH->>PMH: env_keys_with_prefix(vars, b"DYLD_")
    loop pour chaque clé DYLD_*
        PMH->>Env: unsafe remove_var(key)
    end
    PMH-->>Ctor: ()
```

## 8. Points d'attention

- **`unsafe` omniprésent** : toutes les opérations de durcissement font appel
  à des syscalls `libc` en `unsafe`. Les invariants sont :
  - `prctl(PR_SET_DUMPABLE, 0, 0, 0, 0)` : la signature accepte 5 arguments ;
    les 3 derniers sont ignorés pour cette option, mais doivent être présents.
  - `ptrace(PT_DENY_ATTACH, 0, null_mut(), 0)` : `pid = 0` désigne le processus
    courant sur macOS ; les arguments `addr` et `data` sont ignorés pour cette
    option.
  - `setrlimit(RLIMIT_CORE, &rlim)` : le pointeur `&rlim` est valide pour toute
    la durée de l'appel (variable sur la pile).
  - `env::remove_var(key)` : marqué `unsafe` depuis Rust 1.68 car non thread-safe
    en présence de threads concurrents. L'invariant implicite est que cette
    fonction est appelée **pré-main**, avant la création de tout thread.
- **Sortie forcée (`process::exit`) en cas d'échec** : si `prctl`,
  `ptrace(PT_DENY_ATTACH)` ou `setrlimit` échoue, le processus est terminé avec
  un code spécifique (5, 6, 7). Il n'y a pas de propagation d'erreur — un échec
  de durcissement est considéré comme fatal.
- **Race condition évitée par `env_keys_with_prefix`** : les clés sont d'abord
  collectées dans un `Vec<OsString>`, puis supprimées. Itérer sur
  `vars_os()` tout en supprimant des variables serait un comportement indéfini.
- **Gestion des clés d'environnement non-UTF-8** : `OsStrExt::as_bytes()` est
  utilisé pour comparer le préfixe byte-à-byte, ce qui fonctionne même pour des
  clés non valides en UTF-8. Couvert par le test `env_keys_with_prefix_handles_non_utf8_entries`.
- **Windows — TODO** : `pre_main_hardening_windows` est un stub vide. Le
  commentaire indique `TODO(mbolin)`. Aucune mesure de durcissement n'est
  appliquée sur Windows.
- **`disable_process_dumping`** : seule API publique retournant un `Result`
  plutôt que d'appeler `process::exit`. Permet une utilisation programmatique
  (ex. vérification dans des tests) sans sortie forcée.
- **Pas de doctests** (`doctest = false`).
