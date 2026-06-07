# coder-secrets

> Gestion locale de secrets chiffrés : stockage clé/valeur chiffré avec `age`
> (scrypt), clé de chiffrement dans le trousseau OS via `coder-keyring-store`,
> et utilitaire de caviardage de secrets dans les chaînes de caractères.

| | |
|---|---|
| **Couche** | 6 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-secrets` offre un stockage persistant et chiffré de secrets nommés,
organisés par portée (`Global` ou `Environment`). Elle est conçue pour stocker
des jetons d'API, des mots de passe et d'autres valeurs sensibles associées à
un projet ou à l'utilisateur global.

Responsabilités :

- **Modèle de données** : `SecretName` (newtype validé A-Z/0-9/_), `SecretScope`
  (Global ou Environment), `SecretListEntry`.
- **Abstraction de backend** : trait `SecretsBackend` (set/get/delete/list).
- **Backend local** : `LocalSecretsBackend` — fichier JSON sérialisé, chiffré
  avec `age` (scrypt), clé 32 octets générée une seule fois et stockée dans le
  trousseau OS, écritures atomiques via fichier temporaire + renommage.
- **Façade** : `SecretsManager` délègue au backend via `Arc<dyn SecretsBackend>`.
- **Détermination de l'environnement courant** : `environment_id_from_cwd` déduit
  un identifiant stable depuis la racine Git ou un hash du chemin canonique.
- **Caviardage** : `redact_secrets` applique des regex sur les chaînes pour
  masquer les clés et tokens connus avant journalisation.

**Frontières** : la crate ne gère pas la rotation de secrets, ne communique
pas avec un service distant, et ne se charge pas de la sélection du modèle.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-git-utils` — `get_git_repo_root` pour dériver un `environment_id`
  - `coder-keyring-store` — `KeyringStore` / `DefaultKeyringStore` pour la
    persistance de la passphrase dans le trousseau OS
- **Dépendances externes notables** :
  - `age` — chiffrement symétrique scrypt (crate `age`, identités `ScryptIdentity`/`ScryptRecipient`)
  - `anyhow` — propagation d'erreurs
  - `base64` — encodage ASCII-safe de la passphrase générée
  - `rand` — génération de passphrase via `OsRng`
  - `regex` — patterns de caviardage dans `sanitizer`
  - `schemars` — `JsonSchema` dérivé sur `SecretsBackendKind`
  - `serde` + `serde_json` — sérialisation du fichier de secrets
  - `sha2` — hash SHA-256 pour les identifiants d'environnement de repli
  - `tracing` — `warn!` sur les clés canoniques invalides
- **Crates dépendantes** : `coder-memories-write`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Définit les types publics (`SecretName`, `SecretScope`, `SecretListEntry`, `SecretsBackendKind`, `SecretsBackend`, `SecretsManager`), les fonctions utilitaires (`environment_id_from_cwd`), et les helpers internes (`compute_keyring_account`, `keyring_service`). |
| `local` | privé (`mod local`) | Implémentation `LocalSecretsBackend` : chargement/sauvegarde du fichier `local.age`, gestion de la passphrase dans le trousseau, écriture atomique. |
| `sanitizer` | privé (`mod sanitizer`) | Regex de caviardage de secrets. Seule `redact_secrets` est réexportée. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct SecretName(String)` | **pub** | racine | Newtype validé : caractères `A-Z`, `0-9`, `_` uniquement ; trim automatique ; non vide. |
| `impl SecretName` | pub | racine | `new(raw) -> Result<Self>`, `as_str() -> &str`. |
| `impl fmt::Display for SecretName` | pub | racine | Affiche la valeur interne. |
| `enum SecretScope` | **pub** | racine | `Global` ou `Environment(String)`. Dérive `PartialEq`, `Eq`, `Hash`. |
| `impl SecretScope` | pub | racine | `environment(id) -> Result<Self>`, `canonical_key(name) -> String`. |
| `struct SecretListEntry` | **pub** | racine | Paire `(scope, name)` retournée par `list`. |
| `enum SecretsBackendKind` | **pub** | racine | `Local` (seule variante, défaut). Dérive `Serialize`, `Deserialize`, `JsonSchema`, `Default`. |
| `trait SecretsBackend` | **pub** | racine | Abstraction `Send + Sync` : `set`, `get`, `delete`, `list`. |
| `struct SecretsManager` | **pub** | racine | Façade `Clone` autour de `Arc<dyn SecretsBackend>`. |
| `impl SecretsManager` | pub | racine | `new`, `new_with_keyring_store`, `set`, `get`, `delete`, `list`. |
| `struct SecretsFile` | privé | `local` | Enveloppe sérialisable `{ version: u8, secrets: BTreeMap<String, String> }`. |
| `impl SecretsFile` | privé | `local` | `new_empty() -> Self`. |
| `struct LocalSecretsBackend` | **pub** | `local` | Backend concret : `coder_home: PathBuf`, `keyring_store: Arc<dyn KeyringStore>`. |
| `impl LocalSecretsBackend` | pub | `local` | `new`, `set`, `get`, `delete`, `list` (méthodes concrètes doublant le trait). |
| `impl SecretsBackend for LocalSecretsBackend` | pub | `local` | Délègue vers les méthodes concrètes. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `SecretName::new(raw: &str) -> Result<Self>` | **pub** | racine | Valide et construit un `SecretName`. |
| `SecretName::as_str(&self) -> &str` | **pub** | racine | Accès à la valeur interne. |
| `SecretScope::environment(environment_id: impl Into<String>) -> Result<Self>` | **pub** | racine | Construit `Environment` après validation (non vide, trim). |
| `SecretScope::canonical_key(&self, name: &SecretName) -> String` | **pub** | racine | Génère la clé de stockage : `"global/<name>"` ou `"env/<id>/<name>"`. |
| `SecretsManager::new(coder_home: PathBuf, backend_kind: SecretsBackendKind) -> Self` | **pub** | racine | Construit avec `DefaultKeyringStore`. |
| `SecretsManager::new_with_keyring_store(coder_home, backend_kind, keyring_store) -> Self` | **pub** | racine | Construit avec un `KeyringStore` injecté (tests). |
| `SecretsManager::set/get/delete/list` | **pub** | racine | Délèguent au backend. |
| `environment_id_from_cwd(cwd: &Path) -> String` | **pub** | racine | Retourne le nom du dossier racine Git, ou `"cwd-<sha256[:12]>"` en repli. |
| `compute_keyring_account(coder_home: &Path) -> String` | `pub(crate)` | racine | Génère un identifiant de compte trousseau : `"secrets|<sha256[:16]>"` basé sur le chemin canonique de `coder_home`. |
| `keyring_service() -> &'static str` | `pub(crate)` | racine | Retourne `"coder"`. |
| `LocalSecretsBackend::new(coder_home, keyring_store) -> Self` | **pub** | `local` | Constructeur. |
| `LocalSecretsBackend::set/get/delete/list` | **pub** | `local` | Opérations CRUD avec chargement/sauvegarde du fichier chiffré. |
| `LocalSecretsBackend::secrets_dir(&self) -> PathBuf` | privé | `local` | `coder_home/secrets`. |
| `LocalSecretsBackend::secrets_path(&self) -> PathBuf` | privé | `local` | `coder_home/secrets/local.age`. |
| `LocalSecretsBackend::load_file(&self) -> Result<SecretsFile>` | privé | `local` | Lit, déchiffre et désérialise le fichier. Crée un fichier vide si absent. Valide la version. |
| `LocalSecretsBackend::save_file(&self, file: &SecretsFile) -> Result<()>` | privé | `local` | Sérialise, chiffre et écrit atomiquement. |
| `LocalSecretsBackend::load_or_create_passphrase(&self) -> Result<SecretString>` | privé | `local` | Charge la passphrase depuis le trousseau ou en génère une nouvelle et la persiste. |
| `write_file_atomically(path: &Path, contents: &[u8]) -> Result<()>` | privé | `local` | Écrit dans un fichier `.tmp-<pid>-<nonce>`, puis renomme atomiquement. Gère le cas Windows (no `rename` over existing). |
| `generate_passphrase() -> Result<SecretString>` | privé | `local` | Génère 32 octets aléatoires via `OsRng`, encode en base64 standard. |
| `wipe_bytes(bytes: &mut [u8])` | privé | `local` | Efface les octets avec `write_volatile` + `compiler_fence(SeqCst)`. |
| `encrypt_with_passphrase(plaintext, passphrase) -> Result<Vec<u8>>` | privé | `local` | Chiffre avec `age::encrypt` et `ScryptRecipient`. |
| `decrypt_with_passphrase(ciphertext, passphrase) -> Result<Vec<u8>>` | privé | `local` | Déchiffre avec `age::decrypt` et `ScryptIdentity`. |
| `parse_canonical_key(canonical_key: &str) -> Option<SecretListEntry>` | privé | `local` | Analyse `"global/<name>"` ou `"env/<id>/<name>"`. |
| `redact_secrets(input: String) -> String` | **pub** | `sanitizer` | Applique 4 regex de caviardage (clés OpenAI, AWS, Bearer, assignments). |
| `compile_regex(pattern: &str) -> Regex` | privé | `sanitizer` | Compile une regex, panique si invalide (protégé par le test `load_regex`). |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `KEYRING_SERVICE` | privé `const &str` | racine | `"coder"` — nom de service trousseau. |
| `SECRETS_VERSION` | privé `const u8` | `local` | `1` — version courante du format de fichier. |
| `LOCAL_SECRETS_FILENAME` | privé `const &str` | `local` | `"local.age"` — nom du fichier de secrets chiffré. |
| `OPENAI_KEY_REGEX` | privé `static LazyLock<Regex>` | `sanitizer` | Pattern `sk-[A-Za-z0-9]{20,}`. |
| `AWS_ACCESS_KEY_ID_REGEX` | privé `static LazyLock<Regex>` | `sanitizer` | Pattern `\bAKIA[0-9A-Z]{16}\b`. |
| `BEARER_TOKEN_REGEX` | privé `static LazyLock<Regex>` | `sanitizer` | Pattern Bearer token (≥ 16 chars). |
| `SECRET_ASSIGNMENT_REGEX` | privé `static LazyLock<Regex>` | `sanitizer` | Pattern `api_key=`, `token=`, `secret=`, `password=` avec valeur ≥ 8 chars. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `LocalSecretsBackend` | `local::LocalSecretsBackend` |
| `redact_secrets` | `sanitizer::redact_secrets` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_secrets"]
        ROOT["lib.rs\nSecretName, SecretScope\nSecretsBackend trait\nSecretsManager\nenvironment_id_from_cwd"]
        LOCAL["mod local (privé)\nLocalSecretsBackend\nSecretsFile\nwrite_file_atomically\ncrypt helpers"]
        SAN["mod sanitizer (privé)\nredact_secrets\nRegex statiques"]
        ROOT -->|"impl SecretsBackend"| LOCAL
        ROOT -.->|"pub use"| SAN
        ROOT -.->|"pub use"| LOCAL
    end

    LOCAL -->|"get_git_repo_root"| GIT["coder-git-utils"]
    LOCAL -->|"KeyringStore"| KR["coder-keyring-store"]
    LOCAL -->|"age scrypt"| AGE["age"]
    LOCAL -->|"OsRng"| RAND["rand"]
    SAN -->|"Regex"| REGEX["regex"]
```

## 6. Diagramme de flux (écriture d'un secret)

```mermaid
flowchart TD
    A["SecretsManager::set(scope, name, value)"] --> B["LocalSecretsBackend::set"]
    B --> C{"value vide ?"}
    C -->|oui| ERR1["Err: secret value must not be empty"]
    C -->|non| D["canonical_key = scope.canonical_key(name)"]
    D --> E["load_file()"]
    E --> F["load_or_create_passphrase()"]
    F --> G{"passphrase\ndans trousseau ?"}
    G -->|oui| H["Charge passphrase"]
    G -->|non| I["generate_passphrase()\n32 octets OsRng -> base64"]
    I --> J["save passphrase dans trousseau"]
    J --> H
    H --> K["decrypt_with_passphrase(ciphertext, pass)"]
    K --> L["serde_json::from_slice -> SecretsFile"]
    L --> M["file.secrets.insert(canonical_key, value)"]
    M --> N["save_file(file)"]
    N --> O["serde_json::to_vec + encrypt_with_passphrase"]
    O --> P["write_file_atomically(.tmp -> local.age)"]
    P --> Q["Ok(())"]
```

## 7. Diagramme de séquence (round-trip complet)

```mermaid
sequenceDiagram
    participant C as Appelant
    participant M as SecretsManager
    participant B as LocalSecretsBackend
    participant KR as KeyringStore
    participant FS as Systeme de fichiers

    C->>M: set(Global, "GITHUB_TOKEN", "ghp_xxx")
    M->>B: set(scope, name, value)
    B->>KR: load("coder", "secrets|<hash>")
    KR-->>B: None (premiere fois)
    B->>B: generate_passphrase() → base64(OsRng 32B)
    B->>KR: save("coder", "secrets|<hash>", passphrase)
    B->>FS: load secrets/local.age (absent)
    B->>B: SecretsFile::new_empty()
    B->>B: insert "global/GITHUB_TOKEN" = "ghp_xxx"
    B->>B: serde_json::to_vec + age::encrypt(scrypt)
    B->>FS: write .tmp, rename → local.age
    M-->>C: Ok(())

    C->>M: get(Global, "GITHUB_TOKEN")
    M->>B: get(scope, name)
    B->>KR: load → Some(passphrase)
    B->>FS: read local.age
    B->>B: age::decrypt + serde_json::from_slice
    B-->>M: Some("ghp_xxx")
    M-->>C: Ok(Some("ghp_xxx"))
```

## 8. Points d'attention

- **`wipe_bytes` utilise `unsafe`** : l'unique bloc `unsafe` de la crate, dans
  `local.rs`, appelle `std::ptr::write_volatile` pour empêcher le compilateur
  d'élider l'effacement de la passphrase générée en mémoire. C'est le seul
  contournement intentionnel de la règle `#![deny(unsafe_code)]` — justifié par
  le besoin de sécurité.
- **`compile_regex` peut paniquer** : le `panic!` est protégé par le test
  `load_regex` qui compile toutes les regex au démarrage des tests. En
  production le binaire ne peut pas appeler `compile_regex` avec un pattern
  invalide car les patterns sont des littéraux constants.
- **`environment_id_from_cwd` contient deux `unwrap`** : l'un sur le digest
  SHA-256 (`.get(..12)` avec `.unwrap_or(hex.as_str())` — jamais None en
  pratique), l'autre dans `compute_keyring_account` (même structure). Ce n'est
  pas strictement nécessaire car la garde `unwrap_or` est présente.
- **Écriture atomique sur Windows** : `fs::rename` échoue si le fichier de
  destination existe sur Windows. Le code contourne ce cas avec une suppression
  explicite suivie d'un second renommage.
- **Format de fichier versionné** : la version `0` est rétrocompatible (migrée
  vers `1` à la lecture). Les versions supérieures à `SECRETS_VERSION` sont
  rejetées avec une erreur explicite.
- **Aucun dépendant autre que `coder-memories-write`** : la crate est peu
  utilisée ; vérifier si l'interface `SecretsBackend` est suffisamment stable
  avant d'élargir l'usage.
- **Scrypt = lent par conception** : chaque opération de lecture/écriture
  déchiffre/rechiffre le fichier entier. Acceptable pour un petit nombre de
  secrets (< quelques centaines) ; à surveiller si le volume augmente.
