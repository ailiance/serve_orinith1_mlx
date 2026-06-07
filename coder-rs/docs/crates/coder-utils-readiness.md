# coder-utils-readiness

> Drapeau de disponibilité asynchrone (readiness flag) avec autorisation par
> jeton : permet à plusieurs composants de s'abonner, de marquer l'état prêt
> de façon contrôlée, et à n'importe quel observateur d'attendre cet état
> sans polling.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-readiness` fournit un primitif de synchronisation de haut niveau
construit sur Tokio :

- **Abonnement par jeton** : `subscribe()` retourne un `Token` opaque. Seul
  le détenteur d'un token valide peut déclencher le passage à l'état prêt.
- **Passage irréversible à l'état prêt** : une fois `mark_ready(token)`
  appelé avec succès, le drapeau reste `true` définitivement.
- **Cas particulier sans abonné** : si aucun token n'est en circulation,
  `is_ready()` retourne `true` automatiquement (convention : pas d'attendus
  = déjà prêt).
- **Attente asynchrone** : `wait_ready()` se bloque jusqu'à ce que le
  drapeau soit prêt, via un canal `tokio::sync::watch`.
- **Gestion de timeout sur le verrou** : l'acquisition du `Mutex` interne
  est soumise à un timeout de 1 seconde pour éviter les interblocages.

**Frontières** : la crate n'expose aucun état global, ne fait aucune I/O
réseau ou fichier, et n'a aucune dépendance interne au workspace.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `tokio` (features `sync`, `time`) — `Mutex`, `watch`, `time::timeout`.
  - `async-trait` — dérivation du trait `Readiness` en tant que trait objet
    asynchrone.
  - `thiserror` — dérivation de `Error` sur `ReadinessError`.
  - `time` — `Duration` (ré-exporté depuis la bibliothèque standard via
    workspace ; `time` est listé dans les dépendances mais non utilisé
    directement dans le code source visible — il est présent pour cohérence
    workspace).
  - `assert_matches` (dev) + `tokio` (dev, features `macros`, `rt`,
    `rt-multi-thread`).
- **Crates dépendantes** : **aucune** recensée dans ce workspace.
  Cette crate est une feuille non consommée à ce jour (voir §8).

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Définit `Token`, `LOCK_TIMEOUT`, le trait `Readiness`, la struct `ReadinessFlag` et son implémentation, plus le module `errors`. |
| `errors` | privé (`mod errors`) | Définit `ReadinessError` avec deux variantes : `TokenLockFailed` et `FlagAlreadyReady`. |
| `tests` | privé (`#[cfg(test)]`) | 9 tests unitaires couvrant le cycle de vie complet du flag, les cas limites (token 0, doublons, contention de verrou). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct Token(i32)` | **pub** | racine | Jeton d'autorisation opaque. Dérive `Clone, Copy, PartialEq, Eq, Hash, Debug`. La valeur `0` est réservée et jamais distribuée. |
| `trait Readiness` | **pub** | racine | Interface asynchrone : `is_ready`, `subscribe`, `mark_ready`, `wait_ready`. Bound : `Send + Sync + 'static`. Annoté `#[async_trait]`. |
| `struct ReadinessFlag` | **pub** | racine | Implémentation concrète de `Readiness`. Champs : `ready: AtomicBool`, `next_id: AtomicI32`, `tokens: Mutex<HashSet<Token>>`, `tx: watch::Sender<bool>`. |
| `impl Default for ReadinessFlag` | **pub** | racine | Délègue à `ReadinessFlag::new()`. |
| `impl fmt::Debug for ReadinessFlag` | **pub** | racine | Affiche uniquement la valeur du champ `ready`. |
| `impl Readiness for ReadinessFlag` | **pub** | racine | Implémentation concrète des 4 méthodes du trait. |
| `enum ReadinessError` | privé (`mod errors`) | `errors` | `TokenLockFailed` (timeout d'acquisition du mutex), `FlagAlreadyReady` (subscribe sur un flag déjà prêt). Dérive `Debug, Error`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `ReadinessFlag::new() -> Self` | **pub** | racine | Crée un flag non prêt, initialise le channel `watch` sur `false`, `next_id` à 1 (0 réservé). |
| `ReadinessFlag::with_tokens<R>(&self, f: impl FnOnce(&mut HashSet<Token>) -> R) -> Result<R, ReadinessError>` | privé `async` | racine | Acquiert le mutex avec timeout `LOCK_TIMEOUT` ; retourne `TokenLockFailed` si le timeout expire. |
| `ReadinessFlag::load_ready(&self) -> bool` | privé | racine | Lecture atomique de `ready` avec `Ordering::Acquire`. |
| `Readiness::is_ready(&self) -> bool` | **pub** (trait) | racine | Vérifie d'abord l'atomique ; si `false` et que `try_lock` réussit avec un set vide, passe le flag à `true` (aucun abonné = déjà prêt) et envoie `true` sur le channel. |
| `Readiness::subscribe(&self) -> Result<Token, ReadinessError>` | **pub** (trait) `async` | racine | Vérifie d'abord l'atomique ; sous verrou, génère un token non-zero unique (boucle sur wrap-around `i32`) et l'insère dans le set. |
| `Readiness::mark_ready(&self, token: Token) -> Result<bool, ReadinessError>` | **pub** (trait) `async` | racine | Sous verrou : retire le token, passe `ready` à `true` (`Ordering::Release`), vide le set. Envoie `true` sur le channel (best-effort). Retourne `true` si c'est ce token qui a déclenché le passage. |
| `Readiness::wait_ready(&self)` | **pub** (trait) `async` | racine | Fast-path sur `is_ready()` et `rx.borrow()`, puis attend `rx.changed()` jusqu'à observer `true`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `LOCK_TIMEOUT` | privé `const Duration` | racine | `Duration::from_millis(1000)` — délai maximal d'attente sur `tokens.lock()` dans `with_tokens`. |

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` — tous les items publics sont définis directement dans
`lib.rs`. Le module `errors` est **privé** : `ReadinessError` n'est pas
accessible directement depuis l'extérieur de la crate.

> **Note** : `ReadinessError` n'étant pas `pub`, les appelants ne peuvent
> pas nommer le type d'erreur explicitement. Ils doivent utiliser
> l'inférence ou `Box<dyn Error>`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_readiness (lib.rs)"]
        TOKEN["Token(i32)"]
        TRAIT["trait Readiness\nis_ready / subscribe\nmark_ready / wait_ready"]
        FLAG["struct ReadinessFlag\nAtomicBool ready\nAtomicI32 next_id\nMutex HashSet-Token\nwatch::Sender-bool"]
        CONST["LOCK_TIMEOUT = 1s"]
        FLAG -->|"impl"| TRAIT
    end

    subgraph moderrors["mod errors (privé)"]
        ERR["enum ReadinessError\nTokenLockFailed\nFlagAlreadyReady"]
    end

    FLAG -->|"retourne"| ERR
    FLAG -.->|"tokio::sync::Mutex"| TOKIO["tokio sync + time"]
    FLAG -.->|"watch::Sender"| TOKIO
    TRAIT -.->|"async-trait"| ASYNCTRAIT["async-trait"]
```

## 6. Diagramme de flux (cycle de vie complet du drapeau)

```mermaid
flowchart TD
    A["ReadinessFlag::new()"] --> B["ready=false, next_id=1, tokens=empty"]
    B --> C{"subscribe()"}
    C -->|"flag déjà prêt"| E1["Err FlagAlreadyReady"]
    C -->|"timeout verrou"| E2["Err TokenLockFailed"]
    C -->|"Ok"| D["Token(n) inséré dans tokens"]
    D --> F{"mark_ready(token)"}
    F -->|"token inconnu"| G["Ok(false) — pas de changement"]
    F -->|"déjà prêt"| H["Ok(false)"]
    F -->|"token valide"| I["ready=true, set.clear(), tx.send(true)"]
    I --> J["Ok(true)"]
    B --> K{"is_ready() sans abonné"}
    K -->|"tokens vide"| L["ready=true automatiquement"]
    I --> M["wait_ready() débloqué"]
    L --> M
```

## 7. Diagramme de séquence (abonnement + attente + déclenchement)

```mermaid
sequenceDiagram
    participant A as "Composant A (producteur)"
    participant B as "Composant B (observateur)"
    participant Flag as "ReadinessFlag"
    participant Watch as "watch::channel"

    A->>Flag: subscribe()
    Flag->>Flag: with_tokens — génère Token(1)
    Flag-->>A: Ok(Token(1))

    B->>Flag: wait_ready()
    Flag->>Flag: is_ready() → false
    Flag->>Watch: subscribe() → rx
    Note over B,Watch: B attend rx.changed()

    A->>Flag: mark_ready(Token(1))
    Flag->>Flag: with_tokens — retire Token(1), ready=true
    Flag->>Watch: tx.send(true)
    Watch-->>B: changed() → true
    B-->>B: retourne (débloqué)
    Flag-->>A: Ok(true)
```

## 8. Points d'attention

- **Aucune crate dépendante recensée** : cette crate est actuellement une
  feuille _non consommée_ dans le workspace. Elle a été développée en
  prévision d'un usage futur ou constitue un artefact d'une refactorisation.
  Son API est stable et ses tests passent, mais aucune crate ne l'importe
  à ce jour.
- **`ReadinessError` est privé** (`mod errors` sans `pub`) : l'enum n'est
  pas accessible hors de la crate par son nom. C'est un choix potentiellement
  gênant pour les appelants qui souhaiteraient discriminer les erreurs via
  `match`. Si la crate est intégrée, rendre `errors` public (ou réexporter
  `ReadinessError`) devrait être envisagé.
- **Sémantique "sans abonné = prêt"** : `is_ready()` passe automatiquement
  le flag à `true` si le set de tokens est vide _et_ que `try_lock` réussit.
  Ce comportement est couvert par le test `is_ready_without_subscribers_marks_flag_ready`
  mais peut surprendre : un flag fraîchement créé est considéré prêt si
  personne ne s'abonne avant le premier appel à `is_ready()`.
- **Token 0 réservé** : la boucle de génération de tokens dans `subscribe`
  saute explicitement `0` et réessaie en cas de collision (wrap-around
  `i32`). Le test `subscribe_skips_zero_token` et `subscribe_avoids_duplicate_tokens`
  couvrent ces cas limites.
- **Timeout de verrou fixe à 1s** : le timeout `LOCK_TIMEOUT` est une
  constante non configurable. Le test `subscribe_returns_error_when_lock_is_held`
  vérifie ce comportement en bloquant le mutex depuis un thread séparé.
- **`mark_ready` vide le set** : après le passage à l'état prêt, tous les
  autres tokens en circulation sont invalidés (le set est vidé). Cela
  garantit qu'un deuxième appel à `mark_ready` avec le même token (ou un
  autre) retourne `Ok(false)`.
- **Aucun `unsafe`**. Le seul `unwrap` présent est dans les tests
  (`expect("...")` avec messages explicites) — pas en code de production.
