# coder-async-utils

> Utilitaires asynchrones basés sur Tokio : trait extension `OrCancelExt` qui
> permet d'associer n'importe quel `Future` à un `CancellationToken` et de
> retourner `Err(CancelErr::Cancelled)` si le token est annulé avant la fin du
> futur.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne workspace) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-async-utils` fournit une extension ergonomique pour la gestion de
l'annulation dans du code asynchrone Tokio. Le trait `OrCancelExt`, implémenté
pour **tout** `Future: Send`, permet d'écrire :

```rust
some_future.or_cancel(&token).await
```

au lieu du `tokio::select!` répété. Le résultat est `Ok(T)` si le futur se
termine en premier, ou `Err(CancelErr::Cancelled)` si le token est annulé.

**Frontières** : la crate ne gère pas les timeouts (pas de `Duration`), ne
fournit pas d'utilitaires de retry ni de supervision de tâches, et ne dépend
d'aucune autre crate interne du workspace.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `async-trait` — macros pour les traits asynchrones (avant stabilisation
    de `async fn in trait` stable).
  - `tokio` (features : `macros`, `rt`, `rt-multi-thread`, `time`) — runtime
    asynchrone, `select!`, `CancellationToken` via `tokio-util`.
  - `tokio-util` — `CancellationToken`.
  - `pretty_assertions` (dev).
- **Crates dépendantes** (qui l'utilisent) :
  `coder-core`, `coder-mcp`, `coder-protocol`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Définit `CancelErr`, le trait `OrCancelExt` et son implémentation générique pour `F: Future + Send`. Contient `mod tests`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum CancelErr` | **pub** | racine | Erreur unique `Cancelled` retournée quand le token est déclenché avant la fin du futur. Dérive `Debug`, `PartialEq`, `Eq`. |
| `trait OrCancelExt: Sized` | **pub** | racine | Extension de `Future` : associe un futur à un `CancellationToken`. |
| `impl<F: Future + Send> OrCancelExt for F` | **pub** (blanket impl) | racine | Implémentation générique pour tout futur `Send`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `async fn or_cancel(self, token: &CancellationToken) -> Result<Self::Output, CancelErr>` | **pub** (méthode de trait) | racine | Race le futur `self` contre `token.cancelled()` via `tokio::select!`. |

### 4.3 Constantes / statiques

_Aucune._

### 4.4 API publique exportée (`pub use`)

_Aucun réexport explicite — tout est à la racine._

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_async_utils (lib.rs)"]
        CE["enum CancelErr\n{ Cancelled }"]
        OCE["trait OrCancelExt\nor_cancel(token) -> Result"]
        IMPL["impl OrCancelExt for F: Future + Send\n(blanket impl)"]
        OCE --> CE
        IMPL --> OCE
    end

    TK["tokio::select!"] --> IMPL
    CT["tokio_util::sync::CancellationToken"] --> IMPL
    AT["async-trait"] --> OCE

    subgraph consumers["Crates dépendantes"]
        CORE["coder-core"]
        MCP["coder-mcp"]
        PROTO["coder-protocol"]
    end
    consumers --> OCE
```

## 6. Diagramme de flux (or_cancel)

```mermaid
flowchart TD
    A["future.or_cancel(token).await"] --> B["tokio::select!"]
    B --> C{"Qui se termine en premier ?"}
    C -->|"token.cancelled()"| D["Err(CancelErr::Cancelled)"]
    C -->|"future complète → res"| E["Ok(res)"]
```

## 7. Diagramme de séquence (annulation concurrente)

```mermaid
sequenceDiagram
    participant Caller as "Appelant (ex. coder-core)"
    participant OC as "or_cancel"
    participant Token as "CancellationToken"
    participant Fut as "Future sous-jacent"

    Caller->>OC: future.or_cancel(&token).await
    OC->>Token: surveiller cancelled()
    OC->>Fut: polled en parallèle

    alt Future complète en premier
        Fut-->>OC: Poll::Ready(value)
        OC-->>Caller: Ok(value)
    else Token annulé en premier
        Token-->>OC: cancelled() → ready
        OC-->>Caller: Err(CancelErr::Cancelled)
        note over Fut: "Future abandonnée (drop)"
    end
```

## 8. Points d'attention

- **`async-trait`** : la crate utilise encore le macro `#[async_trait]` de la
  crate éponyme. Depuis Rust 1.75, les `async fn` dans les traits sont stables
  pour les cas simples, mais la migration n'a pas encore été faite. À envisager
  lors d'une mise à jour de l'édition.
- **Blanket impl** : `impl<F: Future + Send> OrCancelExt for F` couvre tous les
  futurs `Send` du processus. Cela peut créer des conflits si une autre crate
  implémente aussi un trait d'extension sur `Future`. À surveiller si le
  workspace ajoute d'autres crates d'utilitaires async.
- **Pas de timeout** : `or_cancel` ne correspond pas à `tokio::time::timeout` —
  il s'agit strictement d'une annulation explicite via token, pas temporelle.
- **`CancelErr` non exhaustif** : l'enum n'a qu'une variante `Cancelled`. Si
  d'autres causes d'annulation devaient être distinguées, l'API publique devrait
  évoluer (breaking change).
