# `coder-utils-sleep-inhibitor`

> Crate `lib` — dossier `coder-rs/utils/sleep-inhibitor`.
> Documentation de référence générée (Phase 4). Voir l'[index](README.md).

**Rôle (doc de crate `//!`)** : Cross-platform helper for preventing idle sleep while a turn is running. Platform-specific behavior: - macOS: Uses native IOKit power assertions instead of spawning `caffeinate`. - Linux: Spawns `systemd-inhibit` or `gnome-session-inhibit` while active. - Windows: Uses `PowerCreateRequest` + `PowerSetRequest` with   `PowerRequestSystemRequired`. - Other platforms: No-op backend.

## Fichiers (6)

| Fichier | Rôle (doc `//!`) | Interfaces publiques |
|---|---|---|
| `src/dummy.rs` | — | — |
| `src/iokit_bindings.rs` | — | `const kIOReturnSuccess`, `struct __CFString`, `type CFStringRef`, `type kern_return_t`, `type IOReturn`, `type IOPMAssertionID`, `type IOPMAssertionLevel`, `const kIOPMAssertionLevelOff`, `const kIOPMAssertionLevelOn`, `type _bindgen_ty_36`, `fn IOPMAssertionRelease`, `fn IOPMAssertionCreateWithName` |
| `src/lib.rs` | Cross-platform helper for preventing idle sleep while a turn is running. Platform-specific behavior: - macOS: Uses native IOKit power assertions instead of spawning `caffeinate`. - Linux: Spawns `systemd-inhibit` or `gnome-session-inhibit` while active. - Windows: Uses `PowerCreateRequest` + `PowerSetRequest` with   `PowerRequestSystemRequired`. - Other platforms: No-op backend. | `struct SleepInhibitor`, `fn new`, `fn set_turn_running`, `fn is_turn_running` |
| `src/linux_inhibitor.rs` | — | — |
| `src/macos.rs` | — | — |
| `src/windows_inhibitor.rs` | — | — |
