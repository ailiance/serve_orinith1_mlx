# coder-agent-identity

> Gère l'identité cryptographique des agents Coder : génération de paires de
> clés Ed25519, signature d'assertions de tâche, décodage/vérification de JWT
> d'identité et enregistrement de tâches auprès du backend ChatGPT/Coder.

| | |
|---|---|
| **Couche** | 4 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-agent-identity` est la brique cryptographique centrale qui permet à un
agent Coder de prouver son identité et d'être autorisé à opérer sur des tâches.
Elle couvre trois responsabilités distinctes :

1. **Gestion du matériel de clé** : génération d'une paire Ed25519 (PKCS#8
   DER encodé en base64), dérivation de la clé publique SSH correspondante, et
   conversion vers une clé Curve25519 pour le déchiffrement asymétrique
   (boîte NaCl/libsodium via `crypto_box`).

2. **Assertion d'autorisation par tâche** : construction d'un en-tête HTTP
   `Authorization: AgentAssertion <base64url(JSON)>` où le JSON contient
   `agent_runtime_id`, `task_id`, `timestamp` et une signature Ed25519 liant
   ces trois champs.

3. **Interaction avec le backend** : enregistrement d'une tâche via HTTP POST
   (avec signature temporelle), récupération et vérification du JWKS pour
   valider les JWT d'identité agents émis par le backend, déchiffrement du
   `task_id` si la réponse le fournit chiffré.

**Ce que la crate ne fait pas** : elle ne gère ni les sessions utilisateur, ni
les tokens de rafraîchissement, ni le flux d'authentification OAuth. Elle ne
stocke aucune clé — le stockage est délégué à l'appelant via
`AgentIdentityKey<'_>`. Elle n'expose aucun état global mutable.

---

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-protocol` — fournit `SessionSource` (pour `build_abom`) et
    `auth::PlanType` / `auth::KnownPlan` (claims JWT).

- **Dépendances externes notables** :
  - `ed25519-dalek` — signature Ed25519 (génération, signature, vérification),
    encodage/décodage PKCS#8.
  - `crypto_box` — déchiffrement asymétrique Curve25519 (NaCl `box`) pour
    les `encrypted_task_id`.
  - `sha2` — SHA-512 pour dériver la clé Curve25519 depuis la clé Ed25519.
  - `jsonwebtoken` — décodage et vérification RS256 des JWT d'identité, support
    JWKS.
  - `base64` — encodage/décodage base64 standard et base64url sans rembourrage.
  - `chrono` — horodatages RFC 3339 (UTC, précision à la seconde).
  - `reqwest` — client HTTP asynchrone pour les appels au backend (JWKS,
    enregistrement de tâche).
  - `serde` — sérialisation/désérialisation via `Serialize`/`Deserialize` sur les structs.
  - `serde_json` — sérialisation des enveloppes JSON (`to_vec`, `from_slice`, `from_str`) et désérialisation des réponses HTTP.
  - `rand` (OsRng) — génération d'octets aléatoires (clés, request-ids).
  - `anyhow` — propagation d'erreurs contextualisées.
  - `pretty_assertions` (dev) — assertions de test lisibles.

- **Crates dépendantes** (qui utilisent `coder-agent-identity`) :
  - `coder-login` — enregistrement de l'agent et gestion du cycle de vie
    d'identité lors de la connexion.
  - `coder-model-provider` — construction des en-têtes d'autorisation pour
    les appels au modèle.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Fichier unique : définit tous les types, toutes les fonctions publiques et privées, et le module de tests. Aucun sous-module de production. |
| `tests` (inline) | privé (`#[cfg(test)]`) | Tests unitaires : vérification de la signature d'assertion, rejet de runtime dépareillé, décodage JWT (avec et sans JWKS, alias de plan, validation d'émetteur/audience), construction d'URL JWKS. |

> La crate est intentionnellement mono-fichier : ~400 lignes de code de
> production pour ~340 lignes de tests.

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct AgentIdentityKey<'a>` | **pub** | racine | Matériel de clé stocké référencé par durée de vie : `agent_runtime_id: &'a str` + `private_key_pkcs8_base64: &'a str`. Passé par copie aux fonctions de signature. |
| `struct AgentTaskAuthorizationTarget<'a>` | **pub** | racine | Cible d'assertion de tâche : `agent_runtime_id: &'a str` + `task_id: &'a str`. Validée contre `AgentIdentityKey` avant signature. |
| `struct AgentBillOfMaterials` | **pub** | racine | Métadonnées agent sérialisables : `agent_version: String`, `agent_harness_id: String`, `running_location: String`. Dérive `Serialize`, `Deserialize`, `Clone`, `Debug`, `PartialEq`, `Eq`. |
| `struct GeneratedAgentKeyMaterial` | **pub** | racine | Résultat de `generate_agent_key_material` : `private_key_pkcs8_base64: String` + `public_key_ssh: String`. |
| `struct AgentIdentityJwtClaims` | **pub** | racine | Claims d'un JWT d'identité agent : `iss`, `aud`, `iat`, `exp`, `agent_runtime_id`, `agent_private_key`, `account_id`, `chatgpt_user_id`, `email`, `plan_type: AuthPlanType`, `chatgpt_account_is_fedramp: bool`. Dérive `Deserialize`, `Clone`, `Debug`, `PartialEq`, `Eq`. |
| `struct AgentAssertionEnvelope` | privé | racine | Enveloppe JSON signée transportée dans l'en-tête `AgentAssertion` : `agent_runtime_id`, `task_id`, `timestamp`, `signature`. Dérive `Serialize`, `Deserialize`, `Clone`, `Debug`, `PartialEq`, `Eq`. |
| `struct RegisterTaskRequest` | privé | racine | Corps de la requête POST d'enregistrement de tâche : `timestamp: String`, `signature: String`. Dérive `Serialize`. |
| `struct RegisterTaskResponse` | privé | racine | Réponse du backend d'enregistrement : `task_id`, `task_id_camel`, `encrypted_task_id`, `encrypted_task_id_camel` (tous `Option<String>`, tous `#[serde(default)]`). Dérive `Deserialize`. Tolère snake_case et camelCase. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `authorization_header_for_agent_task(key: AgentIdentityKey<'_>, target: AgentTaskAuthorizationTarget<'_>) -> Result<String>` | **pub** | racine | Construit l'en-tête HTTP `Authorization: AgentAssertion <token>`. Vérifie la cohérence des `agent_runtime_id`, signe l'assertion, encode en base64url. |
| `fetch_agent_identity_jwks(client: &reqwest::Client, chatgpt_base_url: &str) -> Result<JwkSet>` | **pub async** | racine | Télécharge le JWKS depuis l'endpoint d'identité agent (timeout 10 s). |
| `decode_agent_identity_jwt(jwt: &str, jwks: Option<&JwkSet>) -> Result<AgentIdentityJwtClaims>` | **pub** | racine | Décode un JWT d'identité. Sans JWKS : extraction brute du payload base64url (pas de vérification de signature). Avec JWKS : vérification RS256 + audience + émetteur + kid. |
| `decode_agent_identity_jwt_payload<T: DeserializeOwned>(jwt: &str) -> Result<T>` | privé | racine | Extrait et désérialise le payload d'un JWT sans vérification de signature. Valide le format à 3 segments non vides. |
| `sign_task_registration_payload(key: AgentIdentityKey<'_>, timestamp: &str) -> Result<String>` | **pub** | racine | Signe `"<agent_runtime_id>:<timestamp>"` avec la clé Ed25519 ; retourne la signature encodée en base64 standard. |
| `register_agent_task(client: &reqwest::Client, chatgpt_base_url: &str, key: AgentIdentityKey<'_>) -> Result<String>` | **pub async** | racine | Enregistre une tâche auprès du backend (POST, timeout 30 s) ; retourne le `task_id` (en clair ou déchiffré depuis `encrypted_task_id`). |
| `task_id_from_register_task_response(key: AgentIdentityKey<'_>, response: RegisterTaskResponse) -> Result<String>` | privé | racine | Résout le `task_id` depuis la réponse : préfère `task_id`/`task_id_camel`, replie sur le déchiffrement de `encrypted_task_id`. |
| `decrypt_task_id_response(key: AgentIdentityKey<'_>, encrypted_task_id: &str) -> Result<String>` | **pub** | racine | Déchiffre un `task_id` chiffré en NaCl-box Curve25519 (base64 → ciphertext → plaintext UTF-8). |
| `generate_agent_key_material() -> Result<GeneratedAgentKeyMaterial>` | **pub** | racine | Génère 32 octets aléatoires (OsRng), crée une clé Ed25519, encode en PKCS#8 DER + base64 et en clé publique SSH `ssh-ed25519`. |
| `public_key_ssh_from_private_key_pkcs8_base64(private_key_pkcs8_base64: &str) -> Result<String>` | **pub** | racine | Dérive la clé publique SSH `ssh-ed25519` depuis une clé privée PKCS#8 base64. |
| `verifying_key_from_private_key_pkcs8_base64(private_key_pkcs8_base64: &str) -> Result<VerifyingKey>` | **pub** | racine | Retourne la `VerifyingKey` Ed25519 depuis une clé privée PKCS#8 base64. |
| `curve25519_secret_key_from_private_key_pkcs8_base64(private_key_pkcs8_base64: &str) -> Result<Curve25519SecretKey>` | **pub** | racine | Dérive une `Curve25519SecretKey` depuis une clé privée Ed25519 PKCS#8 base64 (via SHA-512 + clamping). |
| `agent_registration_url(chatgpt_base_url: &str) -> String` | **pub** | racine | Construit `<base>/v1/agent/register` (trim du slash final). |
| `agent_task_registration_url(chatgpt_base_url: &str, agent_runtime_id: &str) -> String` | **pub** | racine | Construit `<base>/v1/agent/<id>/task/register`. |
| `agent_identity_biscuit_url(chatgpt_base_url: &str) -> String` | **pub** | racine | Construit `<base>/authenticate_app_v2`. |
| `agent_identity_jwks_url(chatgpt_base_url: &str) -> String` | **pub** | racine | Construit l'URL JWKS : `<base>/wham/agent-identities/jwks` si la base contient `/backend-api`, sinon `<base>/agent-identities/jwks`. |
| `agent_identity_request_id() -> Result<String>` | **pub** | racine | Génère un identifiant de requête unique : `"coder-agent-identity-<16 octets aléatoires en base64url>"`. |
| `build_abom(session_source: SessionSource) -> AgentBillOfMaterials` | **pub** | racine | Construit l'`AgentBillOfMaterials` : version depuis `CARGO_PKG_VERSION`, harness-id (`"coder-app"` pour VSCode, `"coder-cli"` sinon), location `"<session_source>-<OS>"`. |
| `encode_ssh_ed25519_public_key(verifying_key: &VerifyingKey) -> String` | **pub** | racine | Encode une `VerifyingKey` Ed25519 au format SSH wire (`ssh-ed25519 <base64(blob)>`). Alloue exactement 51 octets de blob (4 + 11 + 4 + 32). |
| `sign_agent_assertion_payload(key: AgentIdentityKey<'_>, task_id: &str, timestamp: &str) -> Result<String>` | privé | racine | Signe `"<agent_runtime_id>:<task_id>:<timestamp>"` et encode la signature en base64 standard. |
| `serialize_agent_assertion(envelope: &AgentAssertionEnvelope) -> Result<String>` | privé | racine | Sérialise l'enveloppe en JSON via un `BTreeMap` (ordre alphabétique des clés garanti) puis encode en base64url sans rembourrage. |
| `curve25519_secret_key_from_signing_key(signing_key: &SigningKey) -> Curve25519SecretKey` | privé | racine | Dérive une clé Curve25519 depuis une clé Ed25519 : SHA-512 des 32 octets de clé privée, clamping bits 0-2 du premier octet, bits 6-7 du dernier. |
| `append_ssh_string(buf: &mut Vec<u8>, value: &[u8])` | privé | racine | Écrit une longueur uint32 big-endian suivie des octets dans le buffer SSH wire. |
| `signing_key_from_private_key_pkcs8_base64(private_key_pkcs8_base64: &str) -> Result<SigningKey>` | privé | racine | Décode base64 standard + PKCS#8 DER → `SigningKey` Ed25519. Point de convergence utilisé par toutes les fonctions de signature et de dérivation. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `AGENT_TASK_REGISTRATION_TIMEOUT` | privé `const Duration` | racine | `Duration::from_secs(30)` — timeout des requêtes d'enregistrement de tâche. |
| `AGENT_IDENTITY_JWKS_TIMEOUT` | privé `const Duration` | racine | `Duration::from_secs(10)` — timeout de la récupération JWKS. |
| `AGENT_IDENTITY_JWT_AUDIENCE` | privé `const &str` | racine | `"coder-app-server"` — audience attendue dans les JWT d'identité. |
| `AGENT_IDENTITY_JWT_ISSUER` | privé `const &str` | racine | `"https://chatgpt.com/coder-backend/agent-identity"` — émetteur attendu. |

### 4.4 API publique exportée (`pub use`)

Aucun réexport `pub use`. Toute l'API publique est définie directement à la
racine de `lib.rs` et accessible via le nom de crate
`coder_agent_identity::*`.

---

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_agent_identity (lib.rs)"]
        subgraph keymgmt["Gestion des clés"]
            GEN["generate_agent_key_material()"]
            PKCS8["signing_key_from_private_key_pkcs8_base64()"]
            C25519["curve25519_secret_key_from_signing_key()"]
            SSHENC["encode_ssh_ed25519_public_key()"]
            GEN --> PKCS8
            GEN --> SSHENC
            C25519 --> PKCS8
        end

        subgraph assertion["Assertion de tâche"]
            AUTHHEADER["authorization_header_for_agent_task()"]
            SIGNASSERT["sign_agent_assertion_payload()"]
            SERENVELOPE["serialize_agent_assertion()"]
            AUTHHEADER --> SIGNASSERT
            AUTHHEADER --> SERENVELOPE
            SIGNASSERT --> PKCS8
        end

        subgraph registration["Enregistrement réseau"]
            REGTASK["register_agent_task() async"]
            SIGNREG["sign_task_registration_payload()"]
            TASKIDFN["task_id_from_register_task_response()"]
            DECRYPT["decrypt_task_id_response()"]
            REGTASK --> SIGNREG
            REGTASK --> TASKIDFN
            TASKIDFN --> DECRYPT
            SIGNREG --> PKCS8
            DECRYPT --> C25519
        end

        subgraph jwt["JWT / JWKS"]
            FETCHJWKS["fetch_agent_identity_jwks() async"]
            DECODEJWT["decode_agent_identity_jwt()"]
            DECODEPAYLOAD["decode_agent_identity_jwt_payload()"]
            DECODEJWT --> DECODEPAYLOAD
        end

        subgraph urls["Constructeurs d'URL"]
            URLREG["agent_registration_url()"]
            URLTASK["agent_task_registration_url()"]
            URLBISCUIT["agent_identity_biscuit_url()"]
            URLJWKS["agent_identity_jwks_url()"]
        end

        ABOM["build_abom()"]
        REQID["agent_identity_request_id()"]
    end

    PROT["coder-protocol\nSessionSource / AuthPlanType"]
    ED25519["ed25519-dalek"]
    CRYPTOBOX["crypto_box"]
    SHA2["sha2"]
    JWTOKEN["jsonwebtoken"]
    REQWEST["reqwest"]

    PKCS8 -.->|"utilise"| ED25519
    GEN -.->|"utilise"| ED25519
    C25519 -.->|"utilise"| SHA2
    DECRYPT -.->|"utilise"| CRYPTOBOX
    FETCHJWKS -.->|"utilise"| REQWEST
    REGTASK -.->|"utilise"| REQWEST
    DECODEJWT -.->|"utilise"| JWTOKEN
    ABOM -.->|"utilise"| PROT
```

---

## 6. Diagramme de flux (enregistrement d'une tâche et résolution du task_id)

```mermaid
flowchart TD
    A["register_agent_task(client, base_url, key)"] --> B["Horodatage UTC RFC 3339 (secondes)"]
    B --> C["sign_task_registration_payload(key, timestamp)\n→ Ed25519('agent_runtime_id:timestamp')"]
    C --> D["POST /v1/agent/<id>/task/register\n{timestamp, signature}\ntimeout 30 s"]
    D --> E{"HTTP 2xx ?"}
    E -->|non| F["bail! status + body (tronqué 512 chars)"]
    E -->|oui| G["Désérialise RegisterTaskResponse"]
    G --> H{"task_id\nou task_id_camel ?"}
    H -->|présent| I["Retourne task_id tel quel"]
    H -->|absent| J{"encrypted_task_id\nou encrypted_task_id_camel ?"}
    J -->|absent| K["bail! 'omitted task id'"]
    J -->|présent| L["decrypt_task_id_response(key, ciphertext)"]
    L --> M["base64-decode ciphertext"]
    M --> N["curve25519_secret_key_from_signing_key\n(SHA-512 de clé Ed25519 + clamping)"]
    N --> O["NaCl unseal(ciphertext)\n→ plaintext"]
    O --> P{"UTF-8 valide ?"}
    P -->|non| Q["bail! 'not valid UTF-8'"]
    P -->|oui| I
```

---

## 7. Diagramme de séquence (construction de l'en-tête AgentAssertion)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (coder-model-provider)"
    participant API as "authorization_header_for_agent_task"
    participant Check as "Vérification runtime_id"
    participant Sign as "sign_agent_assertion_payload"
    participant PKCS8 as "signing_key_from_private_key_pkcs8_base64"
    participant Ed as "ed25519-dalek SigningKey"
    participant Ser as "serialize_agent_assertion"

    Caller->>API: key (AgentIdentityKey), target (AgentTaskAuthorizationTarget)
    API->>Check: key.agent_runtime_id == target.agent_runtime_id ?
    alt identifiants dépareillés
        Check-->>API: Err("does not match")
        API-->>Caller: Err(anyhow)
    end
    API->>API: Utc::now() → timestamp RFC 3339
    API->>Sign: (key, task_id, timestamp)
    Sign->>PKCS8: base64-decode + PKCS#8 DER
    PKCS8->>Ed: SigningKey::from_pkcs8_der
    Ed-->>PKCS8: SigningKey
    PKCS8-->>Sign: SigningKey
    Sign->>Ed: sign("agent_runtime_id:task_id:timestamp")
    Ed-->>Sign: Signature (64 octets)
    Sign-->>API: BASE64_STANDARD.encode(signature)
    API->>Ser: AgentAssertionEnvelope {agent_runtime_id, task_id, timestamp, signature}
    Ser->>Ser: serde_json::to_vec(BTreeMap) — clés triées alphabétiquement
    Ser->>Ser: URL_SAFE_NO_PAD.encode(json_bytes)
    Ser-->>API: token base64url
    API-->>Caller: Ok("AgentAssertion <token>")
```

---

## 8. Points d'attention

- **Mode dégradé JWT sans JWKS** : `decode_agent_identity_jwt` accepte
  `jwks = None` et extrait alors le payload sans vérification de signature
  (via `decode_agent_identity_jwt_payload`). Ce mode est utilisé dans les
  environnements où le JWKS n'est pas disponible (tests, appels internes). Il
  ne valide ni l'émetteur, ni l'audience, ni l'expiration. L'appelant est
  responsable de ne pas utiliser ce mode en production sans contrôle amont.

- **Dérivation Curve25519 depuis Ed25519** : `curve25519_secret_key_from_signing_key`
  applique SHA-512 sur les 32 octets de clé privée Ed25519 et conserve les 32
  premiers octets après clamping (bits 0-2 du premier octet mis à 0, bit 7
  mis à 0, bit 6 mis à 1 pour le dernier octet). Cette dérivation est la
  même que celle utilisée par libsodium pour convertir une clé Ed25519 en
  clé X25519. Elle n'est **pas** standard au sens IETF mais est déterministe
  et reproductible.

- **Double format camelCase / snake_case** : `RegisterTaskResponse` expose
  `task_id`/`task_id_camel` et `encrypted_task_id`/`encrypted_task_id_camel`
  pour tolérer les deux conventions de nommage JSON selon la version du
  backend. Cela trahit un historique d'évolution de l'API sans versionning
  strict — à surveiller lors de futures migrations.

- **Sérialisation de l'assertion via `BTreeMap`** : `serialize_agent_assertion`
  utilise un `BTreeMap` (pas la struct `AgentAssertionEnvelope` directement)
  pour garantir un ordre alphabétique des clés JSON, indépendamment de serde.
  Si de nouveaux champs sont ajoutés à l'enveloppe, il faudra les ajouter
  manuellement dans ce `BTreeMap`.

- **URL JWKS bifurquée** : `agent_identity_jwks_url` détecte la présence de
  `/backend-api` dans l'URL de base pour choisir entre deux chemins
  (`/wham/agent-identities/jwks` vs `/agent-identities/jwks`). Ce couplage
  implicite à la structure d'URL du backend est fragile ; tout renommage de
  route backend silencieux casserait la détection.

- **`unwrap`/`expect` dans les tests** : le module `tests` utilise `expect`
  abondamment, ce qui est acceptable en contexte de test. La production est
  exempte de `unwrap`/`expect` (conforme aux lints workspace).

- **Pas de validation du `task_id` retourné** : la crate accepte tout `String`
  retourné par le backend comme `task_id` valide, sans vérification de format
  ou de longueur. Un backend malveillant ou bogué pourrait retourner n'importe
  quelle chaîne.

- **Timeout d'enregistrement fixe** : `AGENT_TASK_REGISTRATION_TIMEOUT` est
  codé en dur à 30 secondes. Sur des réseaux lents ou lors de pics de charge
  backend, ce délai peut être insuffisant ou au contraire bloquer trop longtemps.
