# coder-keyring-store

> Abstraction multiplateforme du trousseau de clés système : définit le trait
> `KeyringStore` et son implémentation par défaut `DefaultKeyringStore` (appuyée
> sur la crate `keyring`), ainsi qu'un `MockKeyringStore` pour les tests.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`, `test = false`) |

---

## 1. Rôle et responsabilité

`coder-keyring-store` centralise l'accès au trousseau de clés du système
d'exploitation (Keychain macOS, Secret Service Linux, Credential Manager Windows,
etc.) derrière une interface unifiée. Elle sert de **couche d'indirection** pour :

- **Charger** un secret identifié par `(service, account)` depuis le trousseau.
- **Sauvegarder** ou mettre à jour un secret.
- **Supprimer** une entrée du trousseau (retourne `false` si absente, `true` si
  supprimée).

La crate expose également un `MockKeyringStore` dans le module `tests` pour
permettre aux crates consommatrices de tester leur logique sans accéder au
trousseau réel.

**Frontières** : la crate ne gère pas la rotation, le chiffrement applicatif
supplémentaire, ni l'authentification Coder. Elle est uniquement responsable du
CRUD de secrets dans le trousseau natif.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `keyring` (workspace) — façade multiplateforme des trousseaux natifs,
    avec sélection de feature selon la cible :
    - Linux : `crypto-rust` + `linux-native-async-persistent`
    - macOS : `crypto-rust` + `apple-native`
    - Windows : `crypto-rust` + `windows-native`
    - FreeBSD / OpenBSD : `crypto-rust` + `sync-secret-service`
  - `tracing` (workspace) — traces `trace!` pour chaque opération (début,
    succès, erreur, absence d'entrée).
- **Crates dépendantes** (qui l'utilisent) :
  `coder-login`, `coder-rmcp-client`, `coder-secrets`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Définit `CredentialStoreError`, le trait `KeyringStore`, l'implémentation `DefaultKeyringStore`, et le sous-module `tests`. |
| `tests` | **pub** (`pub mod tests`) | Fournit `MockKeyringStore` : implémentation en mémoire de `KeyringStore` pour les tests unitaires des crates consommatrices. Utilise `keyring::mock::MockCredential` via un `HashMap` protégé par `Mutex`. |

> Le module `tests` est `pub` — il est conçu pour être importé dans les crates
> dépendantes lors des tests, pas dans le code de production.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum CredentialStoreError` | **pub** | racine | Type d'erreur unique de la crate, wrappant `keyring::Error`. Variante : `Other(KeyringError)`. Implémente `Debug`, `Display`, `Error`. |
| `impl CredentialStoreError` | **pub** | racine | Méthodes utilitaires : `new`, `message`, `into_error`. |
| `impl fmt::Display for CredentialStoreError` | **pub** | racine | Délègue l'affichage au `KeyringError` sous-jacent. |
| `impl Error for CredentialStoreError` | **pub** | racine | Marqueur d'erreur standard. |
| `trait KeyringStore` | **pub** | racine | Interface abstraite : `load`, `save`, `delete`. Bound `Debug + Send + Sync`. |
| `struct DefaultKeyringStore` | **pub** | racine | Implémentation réelle via `keyring::Entry`. Sans état (unit struct). |
| `impl KeyringStore for DefaultKeyringStore` | **pub** | racine | Opérations CRUD sur le trousseau natif avec traces `tracing::trace!`. |
| `struct MockKeyringStore` | **pub** | `tests` | Implémentation en mémoire : `Arc<Mutex<HashMap<String, Arc<MockCredential>>>>`. Dérivé `Default, Clone, Debug`. |
| `impl MockKeyringStore` | **pub** | `tests` | Méthodes helpers : `credential`, `saved_value`, `set_error`, `contains`. |
| `impl KeyringStore for MockKeyringStore` | **pub** | `tests` | Implémentation mock de `load`/`save`/`delete` en mémoire. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `CredentialStoreError::new(error: KeyringError) -> Self` | **pub** | racine | Constructeur depuis un `KeyringError`. |
| `CredentialStoreError::message(&self) -> String` | **pub** | racine | Retourne le message d'erreur sous forme de `String`. |
| `CredentialStoreError::into_error(self) -> KeyringError` | **pub** | racine | Déstructure et retourne le `KeyringError` sous-jacent. |
| `KeyringStore::load(&self, service: &str, account: &str) -> Result<Option<String>, CredentialStoreError>` | **pub** (trait) | racine | Charge un secret : `Ok(None)` si absent, `Ok(Some(val))` si présent, `Err` si erreur. |
| `KeyringStore::save(&self, service: &str, account: &str, value: &str) -> Result<(), CredentialStoreError>` | **pub** (trait) | racine | Sauvegarde ou met à jour un secret. |
| `KeyringStore::delete(&self, service: &str, account: &str) -> Result<bool, CredentialStoreError>` | **pub** (trait) | racine | Supprime une entrée : `Ok(true)` si supprimée, `Ok(false)` si absente. |
| `DefaultKeyringStore::load` | **pub** (impl trait) | racine | Crée une `Entry`, appelle `get_password()`, mappe `NoEntry` en `Ok(None)`. |
| `DefaultKeyringStore::save` | **pub** (impl trait) | racine | Crée une `Entry`, appelle `set_password(value)`. |
| `DefaultKeyringStore::delete` | **pub** (impl trait) | racine | Crée une `Entry`, appelle `delete_credential()`, mappe `NoEntry` en `Ok(false)`. |
| `MockKeyringStore::credential(&self, account: &str) -> Arc<MockCredential>` | **pub** | `tests` | Retourne (ou crée) le `MockCredential` pour un compte. |
| `MockKeyringStore::saved_value(&self, account: &str) -> Option<String>` | **pub** | `tests` | Retourne le mot de passe sauvegardé ou `None`. |
| `MockKeyringStore::set_error(&self, account: &str, error: KeyringError)` | **pub** | `tests` | Programme une erreur à retourner lors des prochaines opérations sur ce compte. |
| `MockKeyringStore::contains(&self, account: &str) -> bool` | **pub** | `tests` | Retourne `true` si une entrée existe pour ce compte. |
| `MockKeyringStore::load` | **pub** (impl trait) | `tests` | Lookup dans le `HashMap` interne ; `NoEntry` mappé en `Ok(None)`. |
| `MockKeyringStore::save` | **pub** (impl trait) | `tests` | Insère/met à jour dans le `HashMap` via `MockCredential::set_password`. |
| `MockKeyringStore::delete` | **pub** (impl trait) | `tests` | Appelle `delete_credential()` puis retire l'entrée du `HashMap`. |

### 4.3 Constantes / statiques

Aucune constante ou statique définie dans cette crate.

### 4.4 API publique exportée (`pub use`)

Aucun réexport — tous les items publics sont définis directement à la racine ou
dans `pub mod tests`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder-keyring-store (lib.rs)"]
        ERR["CredentialStoreError\nenum + impls"]
        TRAIT["trait KeyringStore\nload / save / delete"]
        DEFAULT["DefaultKeyringStore\n(unit struct)"]
        DEFAULT -->|"impl"| TRAIT
        ERR -->|"retourné par"| TRAIT
    end

    subgraph mod_tests["pub mod tests"]
        MOCK["MockKeyringStore\nArc Mutex HashMap"]
        MOCK -->|"impl"| TRAIT
    end

    KEYRING["keyring\n(Entry, MockCredential)"] -.->|"utilisée par"| DEFAULT
    KEYRING -.->|"MockCredential"| MOCK
    TRACING["tracing\n(trace!)"] -.->|"traces"| DEFAULT

    CONSUMERS["coder-login\ncoder-rmcp-client\ncoder-secrets"] -->|"dyn KeyringStore"| TRAIT
    TESTSUITE["tests des crates\nconsommatrices"] -->|"MockKeyringStore"| MOCK
```

## 6. Diagramme de flux (opération `load`)

```mermaid
flowchart TD
    A["KeyringStore::load(service, account)"] --> B["DefaultKeyringStore::load"]
    B --> C["trace! keyring.load start"]
    C --> D["Entry::new(service, account)"]
    D --> E{"Erreur création ?"}
    E -->|oui| F["Err(CredentialStoreError::new(e))"]
    E -->|non| G["entry.get_password()"]
    G --> H{"Résultat ?"}
    H -->|"Ok(password)"| I["trace! success\nOk(Some(password))"]
    H -->|"Err(NoEntry)"| J["trace! no entry\nOk(None)"]
    H -->|"Err(autre)"| K["trace! error\nErr(CredentialStoreError::new(e))"]
```

## 7. Diagramme de séquence (cycle complet save → load → delete)

```mermaid
sequenceDiagram
    participant App as Crate appelante
    participant KS as DefaultKeyringStore
    participant Entry as keyring::Entry
    participant OS as Trousseau natif

    App->>KS: save("coder", "token", "abc123")
    KS->>Entry: Entry::new("coder", "token")
    Entry-->>KS: entry
    KS->>Entry: set_password("abc123")
    Entry->>OS: stocke credential
    OS-->>Entry: Ok(())
    Entry-->>KS: Ok(())
    KS-->>App: Ok(())

    App->>KS: load("coder", "token")
    KS->>Entry: Entry::new("coder", "token")
    Entry-->>KS: entry
    KS->>Entry: get_password()
    Entry->>OS: récupère credential
    OS-->>Entry: "abc123"
    Entry-->>KS: Ok("abc123")
    KS-->>App: Ok(Some("abc123"))

    App->>KS: delete("coder", "token")
    KS->>Entry: Entry::new("coder", "token")
    Entry-->>KS: entry
    KS->>Entry: delete_credential()
    Entry->>OS: supprime credential
    OS-->>Entry: Ok(())
    Entry-->>KS: Ok(())
    KS-->>App: Ok(true)
```

## 8. Points d'attention

- **`pub mod tests` dans le code de production** : le module `tests` contenant
  `MockKeyringStore` est compilé en dehors de `#[cfg(test)]`. C'est un choix
  délibéré pour permettre son utilisation dans les tests d'autres crates. Cela
  signifie que `keyring::mock::MockCredential` est une dépendance de production
  (pas seulement dev).
- **`unwrap_or_else(PoisonError::into_inner)`** dans `MockKeyringStore` : si le
  `Mutex` interne est empoisonné (panic d'un autre thread), le verrou est quand
  même acquis via `PoisonError::into_inner`. Choix pragmatique acceptable dans
  un contexte de mock, mais à surveiller si les tests deviennent multi-threadés
  complexes.
- **Sélection de features multiplateforme** : la dépendance `keyring` est
  paramétrée différemment par cible (Linux, macOS, Windows, BSD). Toute nouvelle
  cible doit être ajoutée au `Cargo.toml` ou `DefaultKeyringStore` sera en erreur
  de compilation.
- **`CredentialStoreError::Other`** : variante unique wrappant `KeyringError`. La
  dénomination `Other` laisse la porte ouverte à de futures variantes spécifiques
  sans casser l'API, mais actuellement tout est `Other`.
- **Pas de tests dans la crate** (`test = false`) : la couverture est assurée par
  les tests des crates `coder-login`, `coder-rmcp-client`, `coder-secrets` via
  `MockKeyringStore`.
- **Granularité `(service, account)`** : suit exactement le modèle `keyring`.
  Les conventions de nommage (`service` = nom de l'application, `account` = URL
  ou identifiant) sont définies par les crates consommatrices, pas ici.
