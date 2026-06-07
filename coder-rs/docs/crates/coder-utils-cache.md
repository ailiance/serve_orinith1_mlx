# coder-utils-cache

> Cache LRU thread-safe protégé par un mutex Tokio, avec dégradation gracieuse
> hors runtime, et utilitaire de hachage SHA-1 pour les clés basées sur le
> contenu.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-cache` fournit :

- **`BlockingLruCache<K, V>`** : cache LRU à capacité fixe, protégé par un
  `tokio::sync::Mutex`. Le verrouillage est bloquant (`block_in_place`) mais
  ne peut s'exécuter que si un runtime Tokio est actif. En l'absence de runtime
  (tests synchrones, initialisation statique), toutes les opérations sont des
  no-ops, ce qui évite les paniques.
- **`sha1_digest`** : calcule le condensat SHA-1 de 20 octets d'une tranche
  d'octets, utile pour construire des clés de cache basées sur le contenu plutôt
  que sur le chemin.

**Frontières** : la crate ne définit pas de politique d'éviction autre que LRU,
n'expose pas de TTL, et ne fait aucune I/O.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `lru` — implémentation de `LruCache<K, V>` avec `LruCache::new(NonZeroUsize)`.
  - `sha1` — implémentation SHA-1 via le trait `Digest`.
  - `tokio` (features `sync`, `rt`, `rt-multi-thread`) — `Mutex`, `Handle::try_current`, `block_in_place`.
  - `tokio` (dev, features `macros`, `rt`, `rt-multi-thread`) — macros `#[tokio::test]`.
- **Crates dépendantes** (qui l'utilisent) : `coder-core`, `coder-utils-image`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Définit `BlockingLruCache`, `sha1_digest`, et la fonction privée `lock_if_runtime`. Contient les tests unitaires dans `mod tests`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct BlockingLruCache<K, V>` | **pub** | racine | Cache LRU protégé par `Mutex<LruCache<K, V>>`. Paramétré par `K: Eq + Hash`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `BlockingLruCache::new(capacity: NonZeroUsize) -> Self` | **pub** (`#[must_use]`) | racine | Construit un cache avec la capacité donnée. |
| `BlockingLruCache::try_with_capacity(capacity: usize) -> Option<Self>` | **pub** (`#[must_use]`) | racine | Construit un cache si `capacity > 0`, retourne `None` sinon. |
| `BlockingLruCache::get_or_insert_with(&self, key: K, value: impl FnOnce() -> V) -> V` où `V: Clone` | **pub** | racine | Retourne la valeur en cache ou calcule/insère via `value()`. Si hors runtime, appelle `value()` sans mettre en cache. |
| `BlockingLruCache::get_or_try_insert_with<E>(&self, key: K, value: impl FnOnce() -> Result<V, E>) -> Result<V, E>` où `V: Clone` | **pub** | racine | Comme `get_or_insert_with`, mais la factory peut échouer. |
| `BlockingLruCache::get<Q>(&self, key: &Q) -> Option<V>` où `K: Borrow<Q>`, `Q: Hash + Eq + ?Sized`, `V: Clone` | **pub** | racine | Retourne un clone de la valeur en cache pour `key`, si présente. No-op hors runtime. |
| `BlockingLruCache::insert(&self, key: K, value: V) -> Option<V>` | **pub** | racine | Insère `value` pour `key` ; retourne l'entrée précédente si elle existait. No-op hors runtime (retourne `None`). |
| `BlockingLruCache::remove<Q>(&self, key: &Q) -> Option<V>` où `K: Borrow<Q>`, `Q: Hash + Eq + ?Sized` | **pub** | racine | Supprime et retourne l'entrée pour `key`. No-op hors runtime. |
| `BlockingLruCache::clear(&self)` | **pub** | racine | Vide toutes les entrées. No-op hors runtime. |
| `BlockingLruCache::with_mut<R>(&self, callback: impl FnOnce(&mut LruCache<K, V>) -> R) -> R` | **pub** | racine | Exécute `callback` avec un accès mutable au `LruCache` interne. Hors runtime : opère sur un `LruCache::unbounded()` temporaire (les modifications ne sont pas persistées). |
| `BlockingLruCache::blocking_lock(&self) -> Option<MutexGuard<'_, LruCache<K, V>>>` | **pub** | racine | Retourne le guard du mutex si un runtime Tokio est actif, `None` sinon. |
| `sha1_digest(bytes: &[u8]) -> [u8; 20]` | **pub** (`#[must_use]`) | racine | Calcule le condensat SHA-1 de `bytes`. |
| `lock_if_runtime<K, V>(m: &Mutex<LruCache<K, V>>) -> Option<MutexGuard<'_, LruCache<K, V>>>` où `K: Eq + Hash` | privé | racine | Vérifie `Handle::try_current()` ; si présent, verrouille via `block_in_place`. Retourne `None` hors runtime. |

### 4.3 Constantes / statiques

*(Aucune constante ni statique.)*

### 4.4 API publique exportée (`pub use`)

*(Aucun `pub use` : les symboles publics sont définis directement dans `lib.rs`.)*

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_cache (lib.rs)"]
        BLC["pub struct BlockingLruCache K V\ninner: Mutex LruCache K V"]
        SHA["pub fn sha1_digest(bytes) -> [u8; 20]"]
        LIR["fn lock_if_runtime\nHandle::try_current\n+ block_in_place"]
        BLC --> LIR
    end

    LIR -.->|tokio| TH["tokio::runtime::Handle\n::try_current()"]
    LIR -.->|tokio| BIP["tokio::task::block_in_place"]
    BLC -.->|lru| LRU["lru::LruCache"]
    SHA -.->|sha1| SHA1["sha1::Sha1 (Digest)"]
```

## 6. Diagramme de flux (`get_or_insert_with`)

```mermaid
flowchart TD
    A["get_or_insert_with(key, value_fn)"] --> B["lock_if_runtime()"]
    B --> C{"runtime Tokio\ndisponible ?"}
    C -->|non| D["value_fn()\n(pas de mise en cache)"]
    D --> Z["retourne V"]
    C -->|oui| E["block_in_place: m.blocking_lock()"]
    E --> F{"guard.get(key)\nprésent ?"}
    F -->|oui| G["retourne v.clone()"]
    F -->|non| H["value_fn() → v"]
    H --> I["guard.put(key, v.clone())"]
    I --> J["retourne v"]
```

## 7. Diagramme de séquence (cache hit puis cache miss)

```mermaid
sequenceDiagram
    participant Caller as Crate appelante
    participant Cache as BlockingLruCache
    participant RT as tokio runtime
    participant LRU as LruCache interne

    Note over Caller,LRU: Cache MISS → calcul et insertion
    Caller->>Cache: get_or_insert_with("img.png", || compute())
    Cache->>RT: Handle::try_current()
    RT-->>Cache: Ok(handle)
    Cache->>Cache: block_in_place(|| m.blocking_lock())
    Cache->>LRU: guard.get("img.png")
    LRU-->>Cache: None
    Cache->>Cache: compute() → value
    Cache->>LRU: guard.put("img.png", value.clone())
    Cache-->>Caller: value

    Note over Caller,LRU: Cache HIT → retour immédiat
    Caller->>Cache: get_or_insert_with("img.png", || compute())
    Cache->>RT: Handle::try_current()
    RT-->>Cache: Ok(handle)
    Cache->>Cache: block_in_place(|| m.blocking_lock())
    Cache->>LRU: guard.get("img.png")
    LRU-->>Cache: Some(value)
    Cache-->>Caller: value.clone()
```

## 8. Points d'attention

- **Pas d'`unsafe`** : toute la crate est safe Rust. Le verrouillage bloquant
  via `block_in_place` est légal dans un contexte multi-thread Tokio
  (`rt-multi-thread`) mais provoque une **panique** dans un runtime
  `current_thread`. La crate est conçue pour être utilisée exclusivement avec
  un runtime multi-thread.
- **Dégradation hors runtime** : `lock_if_runtime` retourne `None` si
  `Handle::try_current()` échoue. Toutes les méthodes de `BlockingLruCache`
  traitent ce `None` comme un no-op ou passent par une factory directe. Ce
  comportement est validé par le test `disabled_without_runtime`.
- **`with_mut` hors runtime** : opère sur un `LruCache::unbounded()` temporaire
  (capacité illimitée, sans limit). Les modifications effectuées par le callback
  ne sont **pas** persistées dans le cache réel. C'est intentionnel pour les
  appels hors runtime.
- **Double `clone`** dans `get_or_insert_with` : la valeur est clonée avant
  insertion (`guard.put(key, v.clone())`) puis retournée directement. Le cache
  conserve sa propre copie ; le coût est O(1) clone supplémentaire à l'écriture.
- **Éviction LRU transparente** : `lru::LruCache::put` évince automatiquement
  l'entrée la moins récemment utilisée quand la capacité est dépassée. Aucun
  hook d'éviction n'est exposé.
- **`sha1_digest`** : SHA-1 est utilisé ici comme **clé de cache**, pas à des
  fins cryptographiques. Les risques de collision SHA-1 sont acceptables pour
  cet usage (détection de staleness de contenu).
- **Pas de doctests** (`doctest = false`).
