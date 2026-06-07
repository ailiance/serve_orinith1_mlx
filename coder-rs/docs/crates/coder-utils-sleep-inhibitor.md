# coder-utils-sleep-inhibitor

> Prévention cross-plateforme de la mise en veille système pendant l'exécution
> d'un tour : IOKit power assertions sur macOS, `systemd-inhibit` /
> `gnome-session-inhibit` sur Linux, `PowerCreateRequest` sur Windows,
> no-op sur les autres plateformes.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-sleep-inhibitor` expose un type unique `SleepInhibitor` qui
empêche la machine de se mettre en veille tant qu'un « tour » (agent turn)
est en cours. La logique plateforme est entièrement encapsulée derrière une
façade uniforme : l'appelant appelle uniquement `set_turn_running(true/false)`.

**Frontières** : la crate ne gère pas les timers, ne surveille pas l'activité
réseau, et ne persiste aucun état. Elle ne sait pas ce qu'est un « tour » —
c'est l'appelant qui contrôle la bascule.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `tracing` — journalisation des erreurs d'acquisition/libération.
  - `core-foundation 0.9` (macOS uniquement) — `CFString` pour l'API IOKit.
  - `libc` (Linux uniquement) — `prctl(PR_SET_PDEATHSIG)`, `getpid`, `getppid`,
    `raise(SIGTERM)` dans le `pre_exec` des processus enfants.
  - `windows-sys 0.61.2` features `Win32_Foundation`, `Win32_System_Power`,
    `Win32_System_SystemServices`, `Win32_System_Threading` (Windows uniquement).
- **Crates dépendantes** (qui l'utilisent) : `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique `SleepInhibitor` ; sélectionne le module `imp` selon la plateforme cible ; tests unitaires cross-platform. |
| `linux_inhibitor` (`cfg(target_os = "linux")`) | privé | `LinuxSleepInhibitor` : spawn de `systemd-inhibit` ou `gnome-session-inhibit` avec fallback et `PR_SET_PDEATHSIG`. |
| `macos` (`cfg(target_os = "macos")`) | privé | `SleepInhibitor` macOS : IOKit `IOPMAssertionCreateWithName` / `IOPMAssertionRelease` via `MacSleepAssertion`. |
| `iokit_bindings` (inclus dans `macos::iokit`) | privé | Bindings générés par `rust-bindgen 0.71.1` : types et fonctions IOKit (`IOPMAssertionCreateWithName`, `IOPMAssertionRelease`, constantes). |
| `windows_inhibitor` (`cfg(target_os = "windows")`) | privé | `WindowsSleepInhibitor` : `PowerCreateRequest` + `PowerSetRequest` + `PowerClearRequest` + `CloseHandle`. |
| `dummy` (`cfg(not(linux + macos + windows))`) | privé | `SleepInhibitor` no-op pour les plateformes non supportées. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct SleepInhibitor` | **pub** | racine | Façade cross-plateforme. Champs : `enabled: bool`, `turn_running: bool`, `platform: imp::SleepInhibitor`. Implémente `Debug`. |
| `struct LinuxSleepInhibitor` | `pub(crate)` | `linux_inhibitor` | Inhibiteur Linux. Champs : `state: InhibitState`, `preferred_backend: Option<LinuxBackend>`, `missing_backend_logged: bool`. |
| `pub(crate) use LinuxSleepInhibitor as SleepInhibitor` | `pub(crate)` | `linux_inhibitor` | Alias utilisé par `lib.rs` via `use linux_inhibitor as imp`. |
| `enum InhibitState` | privé | `linux_inhibitor` | `Inactive` (default) ou `Active { backend: LinuxBackend, child: Child }`. |
| `enum LinuxBackend` | privé | `linux_inhibitor` | `SystemdInhibit` ou `GnomeSessionInhibit`. Copy + Clone + Debug. |
| `impl Drop for LinuxSleepInhibitor` | privé | `linux_inhibitor` | Appelle `self.release()` à la destruction pour tuer le processus enfant. |
| `struct SleepInhibitor` (macOS) | `pub(crate)` | `macos` | Inhibiteur macOS. Champ : `assertion: Option<MacSleepAssertion>`. Default + Debug. |
| `struct MacSleepAssertion` | privé | `macos` | Détient un `IOPMAssertionID`. Libère l'assertion dans `Drop`. |
| `impl Drop for MacSleepAssertion` | privé | `macos` | Appelle `IOPMAssertionRelease(self.id)` en `unsafe`. |
| `struct SleepInhibitor` (Windows) | `pub(crate)` | `windows_inhibitor` | Inhibiteur Windows. Champ : `request: Option<PowerRequest>`. Default + Debug. |
| `pub(crate) use WindowsSleepInhibitor as SleepInhibitor` | `pub(crate)` | `windows_inhibitor` | Alias utilisé par `lib.rs`. |
| `struct WindowsSleepInhibitor` | `pub(crate)` | `windows_inhibitor` | Newtype portant `request: Option<PowerRequest>`. |
| `struct PowerRequest` | privé | `windows_inhibitor` | Détient `handle: HANDLE` et `request_type: POWER_REQUEST_TYPE`. Libère dans `Drop`. |
| `impl Drop for PowerRequest` | privé | `windows_inhibitor` | `PowerClearRequest` + `CloseHandle` en `unsafe`. |
| `struct SleepInhibitor` (dummy) | `pub(crate)` | `dummy` | Struct unit no-op. Default + Debug. |
| `mod iokit` | privé | `macos` | Module généré contenant les bindings IOKit (types, constantes, `extern "C"`). |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `SleepInhibitor::new(enabled: bool) -> Self` | **pub** | racine | Construit la façade avec l'état `enabled` et le backend plateforme. |
| `SleepInhibitor::set_turn_running(&mut self, turn_running: bool)` | **pub** | racine | Met à jour l'état du tour ; appelle `acquire` ou `release` selon `enabled` et `turn_running`. |
| `SleepInhibitor::is_turn_running(&self) -> bool` | **pub** | racine | Retourne le dernier état `turn_running` demandé par l'appelant. |
| `SleepInhibitor::acquire(&mut self)` | privé | racine | Délègue à `platform.acquire()`. |
| `SleepInhibitor::release(&mut self)` | privé | racine | Délègue à `platform.release()`. |
| `LinuxSleepInhibitor::new() -> Self` | `pub(crate)` | `linux_inhibitor` | `Self::default()`. |
| `LinuxSleepInhibitor::acquire(&mut self)` | `pub(crate)` | `linux_inhibitor` | Vérifie si le processus enfant est encore vivant ; tente `systemd-inhibit` puis `gnome-session-inhibit` avec fallback ; logue les échecs une seule fois. |
| `LinuxSleepInhibitor::release(&mut self)` | `pub(crate)` | `linux_inhibitor` | `std::mem::take` l'état, tue le processus enfant (`child.kill()` + `child.wait()`). |
| `spawn_backend(backend: LinuxBackend) -> Result<Child, io::Error>` | privé | `linux_inhibitor` | Construit la commande (`systemd-inhibit` ou `gnome-session-inhibit`) avec `pre_exec` pour `PR_SET_PDEATHSIG` et race-condition check (`getppid != parent_pid → raise SIGTERM`). |
| `child_exited(error: &io::Error) -> bool` | privé | `linux_inhibitor` | Détecte si l'erreur signifie que le processus est déjà terminé (`InvalidInput`). |
| `SleepInhibitor::new() -> Self` (macOS) | `pub(crate)` | `macos` | `Self::default()`. |
| `SleepInhibitor::acquire(&mut self)` (macOS) | `pub(crate)` | `macos` | Crée une `MacSleepAssertion` si aucune n'existe déjà. |
| `SleepInhibitor::release(&mut self)` (macOS) | `pub(crate)` | `macos` | `self.assertion = None` (déclenche `Drop` de `MacSleepAssertion`). |
| `MacSleepAssertion::create(name: &str) -> Result<Self, IOReturn>` | privé | `macos` | Appelle `IOPMAssertionCreateWithName` en `unsafe` avec le type `PreventUserIdleSystemSleep`. |
| `SleepInhibitor::new() -> Self` (Windows) | `pub(crate)` | `windows_inhibitor` | `Self::default()`. |
| `WindowsSleepInhibitor::acquire(&mut self)` | `pub(crate)` | `windows_inhibitor` | Crée un `PowerRequest` si aucun n'existe. |
| `WindowsSleepInhibitor::release(&mut self)` | `pub(crate)` | `windows_inhibitor` | `self.request = None` (déclenche `Drop`). |
| `PowerRequest::new_system_required(reason: &str) -> Result<Self, String>` | privé | `windows_inhibitor` | `PowerCreateRequest` + `PowerSetRequest(PowerRequestSystemRequired)` en `unsafe`. |
| `SleepInhibitor::new() -> Self` (dummy) | `pub(crate)` | `dummy` | `Self`. |
| `SleepInhibitor::acquire(&mut self)` (dummy) | `pub(crate)` | `dummy` | No-op. |
| `SleepInhibitor::release(&mut self)` (dummy) | `pub(crate)` | `dummy` | No-op. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `ASSERTION_REASON` | privé `const &str` | `linux_inhibitor` | `"Coder is running an active turn"` — raison passée aux helpers Linux. |
| `APP_ID` | privé `const &str` | `linux_inhibitor` | `"coder"` — identifiant `--who` pour `systemd-inhibit`. |
| `BLOCKER_SLEEP_SECONDS` | privé `const &str` | `linux_inhibitor` | `"2147483647"` (`i32::MAX`) — durée du `sleep` lancé par le backend. |
| `ASSERTION_REASON` | privé `const &str` | `macos` | `"Coder is running an active turn"` — nom de l'assertion IOKit. |
| `ASSERTION_TYPE_PREVENT_USER_IDLE_SYSTEM_SLEEP` | privé `const &str` | `macos` | `"PreventUserIdleSystemSleep"` — type d'assertion IOKit (impossible à exporter via bindgen car macro CFSTR). |
| `ASSERTION_REASON` | privé `const &str` | `windows_inhibitor` | `"Coder is running an active turn"` — raison de la power request Windows. |
| `kIOReturnSuccess` | privé `const u32` | `macos::iokit` (bindings) | `0` — code de retour IOKit indiquant le succès. |
| `kIOPMAssertionLevelOff` | privé `const` | `macos::iokit` (bindings) | `0` — niveau d'assertion désactivé. |
| `kIOPMAssertionLevelOn` | privé `const` | `macos::iokit` (bindings) | `255` — niveau d'assertion activé. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| *(aucun `pub use` externe)* | — |

> Les alias `pub(crate) use LinuxSleepInhibitor as SleepInhibitor` et
> `pub(crate) use WindowsSleepInhibitor as SleepInhibitor` sont internes à la
> crate et non visibles à l'extérieur.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_sleep_inhibitor (lib.rs)"]
        SI["pub struct SleepInhibitor\nenabled / turn_running / platform"]
        IMP["use ... as imp\n(sélection cfg)"]
    end

    subgraph linux["mod linux_inhibitor (cfg linux)"]
        LSI["LinuxSleepInhibitor\nstate + preferred_backend"]
        IS["enum InhibitState\nInactive / Active(backend, child)"]
        LB["enum LinuxBackend\nSystemdInhibit / GnomeSessionInhibit"]
        SB["spawn_backend(backend)\nCommandExt::pre_exec\nPR_SET_PDEATHSIG"]
        LSI --> IS
        LSI --> LB
        LSI --> SB
    end

    subgraph mac["mod macos (cfg macos)"]
        MSI["SleepInhibitor\nassertion: Option MacSleepAssertion"]
        MSA["MacSleepAssertion\nid: IOPMAssertionID"]
        IOK["mod iokit (bindings)\nIOPMAssertionCreateWithName\nIOPMAssertionRelease"]
        MSI --> MSA
        MSA --> IOK
    end

    subgraph win["mod windows_inhibitor (cfg windows)"]
        WSI["WindowsSleepInhibitor\nrequest: Option PowerRequest"]
        PR["PowerRequest\nhandle: HANDLE\nrequest_type"]
        WAPI["windows-sys\nPowerCreateRequest\nPowerSetRequest\nPowerClearRequest\nCloseHandle"]
        WSI --> PR
        PR --> WAPI
    end

    subgraph dummy["mod dummy (autres)"]
        DSI["SleepInhibitor (unit struct)\nacquire / release no-op"]
    end

    SI --> IMP
    IMP -->|cfg linux| LSI
    IMP -->|cfg macos| MSI
    IMP -->|cfg windows| WSI
    IMP -->|autres| DSI
```

## 6. Diagramme de flux (cycle acquire / release, Linux)

```mermaid
flowchart TD
    A["set_turn_running(true)"] --> B{"enabled ?"}
    B -->|non| Z["release() → no-op"]
    B -->|oui| C["acquire()"]
    C --> D{"état Active ?\nenfant vivant ?"}
    D -->|oui, vivant| E["retour immédiat"]
    D -->|exited / erreur| F["state = Inactive\ntenter backends"]
    F --> G["spawn_backend(SystemdInhibit)"]
    G --> H{"enfant vivant ?"}
    H -->|oui| I["state = Active\nretour"]
    H -->|non / erreur| J["spawn_backend(GnomeSessionInhibit)"]
    J --> K{"enfant vivant ?"}
    K -->|oui| L["state = Active\nretour"]
    K -->|non| M["warn une seule fois\nmissing_backend_logged = true"]

    A2["set_turn_running(false)"] --> N["release()"]
    N --> O{"état Active ?"}
    O -->|non| P["no-op"]
    O -->|oui| Q["child.kill() + child.wait()\nstate = Inactive"]
```

## 7. Diagramme de séquence (acquisition d'assertion IOKit, macOS)

```mermaid
sequenceDiagram
    participant App as coder-tui
    participant SI as SleepInhibitor (facade)
    participant MSI as macos::SleepInhibitor
    participant IOKit as IOKit (FFI)

    App->>SI: set_turn_running(true)
    SI->>MSI: acquire()
    alt assertion déjà présente
        MSI-->>SI: retour immédiat
    else aucune assertion
        MSI->>IOKit: IOPMAssertionCreateWithName("PreventUserIdleSystemSleep", level=255, "Coder is running an active turn", &mut id)
        alt kIOReturnSuccess
            IOKit-->>MSI: Ok(id)
            MSI->>MSI: self.assertion = Some(MacSleepAssertion { id })
        else erreur IOKit
            IOKit-->>MSI: Err(iokit_error)
            MSI->>MSI: warn!(iokit_error)
        end
    end

    App->>SI: set_turn_running(false)
    SI->>MSI: release()
    MSI->>MSI: self.assertion = None
    note over MSI,IOKit: Drop de MacSleepAssertion
    MSI->>IOKit: IOPMAssertionRelease(id)
    IOKit-->>MSI: IOReturn
```

## 8. Points d'attention

- **`unsafe` Linux — `pre_exec` + `prctl(PR_SET_PDEATHSIG)`** : le callback
  `pre_exec` s'exécute dans le processus enfant après `fork()` mais avant
  `exec()`. Le PID parent est capturé avant le `fork` pour détecter une race
  où le parent mourrait entre le fork et l'armement de `PDEATHSIG` : si
  `getppid() != parent_pid`, l'enfant se tue lui-même avec `raise(SIGTERM)`.
  L'invariant à maintenir : ce callback ne doit effectuer que des opérations
  async-signal-safe (`prctl`, `getppid`, `raise`).
- **`unsafe` macOS — `IOPMAssertionCreateWithName` / `IOPMAssertionRelease`** :
  les `CFStringRef` passés à IOKit sont valides pour toute la durée de l'appel
  (les variables `CFString` sont maintenues en vie sur la pile). L'ID retourné
  est libéré exactement une fois dans `Drop` de `MacSleepAssertion`.
- **Incompatibilité de types `__CFString`** : `core-foundation` et `iokit_bindings`
  déclarent chacun un type opaque `__CFString`. Pour traverser la frontière FFI,
  `as_concrete_TypeRef()` est casté en `iokit::CFStringRef`. Ce cast est sûr car
  les deux types sont des pointeurs opaques vers la même structure C.
- **`unsafe` Windows — `PowerCreateRequest` / `CloseHandle`** : le handle est
  valide jusqu'au `Drop`. En cas d'échec de `PowerSetRequest`, le handle est
  fermé immédiatement avant de retourner une erreur (pas de fuite).
- **Idempotence de `acquire`** : les trois backends (macOS, Windows, Linux) sont
  idempotents — un second `acquire()` sans `release()` intermédiaire est un
  no-op. Sur Linux, l'état est vérifié via `child.try_wait()` ; un enfant mort
  déclenche un redémarrage.
- **Gestion des backends Linux manquants** : si ni `systemd-inhibit` ni
  `gnome-session-inhibit` n'est disponible, un avertissement est émis **une
  seule fois** (`missing_backend_logged`), et `acquire()` devient silencieusement
  sans effet.
- **`BLOCKER_SLEEP_SECONDS = i32::MAX`** : valeur acceptée par les implémentations
  courantes de `sleep`. Un test unitaire (`sleep_seconds_is_i32_max`) vérifie que
  la constante chaîne est bien égale à `format!("{}", i32::MAX)`.
- **Pas de doctests** (`doctest = false`).
