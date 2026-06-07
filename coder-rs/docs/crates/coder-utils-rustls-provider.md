# coder-utils-rustls-provider

> Initialisation process-wide du fournisseur cryptographique rustls (`ring`),
> garantissant qu'un seul appel à `install_default` est effectué même si
> plusieurs crates initialisent rustls.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne workspace) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |
| **Tests** | désactivés (`test = false`) |

---

## 1. Rôle et responsabilité

rustls depuis la version 0.22 exige qu'un fournisseur cryptographique soit
installé avant utilisation. Quand `ring` **et** `aws-lc-rs` sont tous deux
présents dans le graphe de dépendances (ce qui est le cas dans coder-rs),
rustls ne peut pas choisir automatiquement — `install_default()` doit être
appelé explicitement, et ne peut l'être qu'une fois par processus.

`coder-utils-rustls-provider` centralise cet appel via un `std::sync::Once`,
exposant `ensure_rustls_crypto_provider()` que chaque point d'entrée appelle au
démarrage. La valeur de retour de `install_default()` est délibérément ignorée
(`let _ = ...`) : si le provider est déjà installé, l'appel est un no-op.

**Frontières** : la crate ne configure pas TLS au-delà du choix du provider
(`ring`), ne gère pas les certificats, et ne crée pas de connexions.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `rustls` — API `crypto::ring::default_provider().install_default()`.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-api`, `coder-app-server-client`, `coder-app-server-transport`,
  `coder-client`, `coder-exec-server`, `coder-network-proxy`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Unique fonction `ensure_rustls_crypto_provider` avec un `static Once`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

_Aucun type propre défini._

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `ensure_rustls_crypto_provider()` | **pub** | racine | Appelle `rustls::crypto::ring::default_provider().install_default()` via `Once`. Idempotent — sans effet si déjà initialisé. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `RUSTLS_PROVIDER_INIT: Once` | privé `static` (local à la fn) | racine | Garantit l'appel unique à `install_default()` dans le cycle de vie du processus. |

### 4.4 API publique exportée (`pub use`)

_Aucun réexport._

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_rustls_provider (lib.rs)"]
        FN["ensure_rustls_crypto_provider() pub"]
        ONCE["static RUSTLS_PROVIDER_INIT: Once"]
        FN --> ONCE
    end

    RUSTLS["rustls::crypto::ring\ndefault_provider().install_default()"] --> FN

    subgraph consumers["Crates dépendantes (6)"]
        API["coder-api"]
        ASC["coder-app-server-client"]
        AST["coder-app-server-transport"]
        CLI["coder-client"]
        EXEC["coder-exec-server"]
        NET["coder-network-proxy"]
    end
    consumers --> FN
```

## 6. Diagramme de flux (initialisation process-wide)

```mermaid
flowchart TD
    A["Point d'entrée (ex. coder-api)"] --> B["ensure_rustls_crypto_provider()"]
    B --> C{"RUSTLS_PROVIDER_INIT déjà exécuté ?"}
    C -->|oui| D["No-op (Once garantit)"]
    C -->|non| E["rustls::crypto::ring::default_provider()"]
    E --> F["provider.install_default()"]
    F --> G{"Ok ou Err (déjà installé) ?"}
    G -->|"Ok(())"| H["Provider ring installé globalement"]
    G -->|"Err (déjà présent)"| I["Ignoré via let _ = ..."]
    H --> J["rustls utilisable dans le processus"]
    I --> J
```

## 7. Diagramme de séquence (démarrage multi-crates)

```mermaid
sequenceDiagram
    participant Main as "main() du binaire"
    participant API as "coder-api (init)"
    participant Net as "coder-network-proxy (init)"
    participant ERP as "ensure_rustls_crypto_provider"
    participant Once as "static Once"
    participant Rustls as "rustls global"

    Main->>API: initialiser
    API->>ERP: ensure_rustls_crypto_provider()
    ERP->>Once: call_once(|| install_default())
    Once->>Rustls: ring::default_provider().install_default()
    Rustls-->>Once: Ok(())
    Once-->>ERP: done (flag posé)
    ERP-->>API: retour

    Main->>Net: initialiser
    Net->>ERP: ensure_rustls_crypto_provider()
    ERP->>Once: call_once(...) → déjà exécuté, no-op
    Once-->>ERP: no-op
    ERP-->>Net: retour (provider déjà prêt)
```

## 8. Points d'attention

- **`let _ = install_default()`** : le résultat est ignoré volontairement. Si
  un autre provider (ex. `aws-lc-rs`) a été installé avant la première
  invocation de cette fonction, `ring` ne sera **pas** installé, mais aucune
  erreur ne sera signalée. Cela peut produire un comportement TLS inattendu si
  l'ordre d'initialisation n'est pas maîtrisé.
- **Couplage au provider `ring`** : le choix de `ring` est codé en dur.
  Si le projet souhaitait passer à `aws-lc-rs` (ex. pour la conformité FIPS),
  cette crate devrait être modifiée. Un paramètre ou une feature serait
  nécessaire.
- **Tests désactivés** (`test = false`) : l'idempotence est garantie par `Once`
  (comportement stdlib), mais aucun test ne vérifie que le provider est bien
  utilisable après l'appel.
- **6 dépendants** : cette crate est un point de coordination critique pour
  toutes les crates qui utilisent TLS. Son absence dans le graphe de dépendances
  d'un point d'entrée peut provoquer une panique rustls au premier handshake.
