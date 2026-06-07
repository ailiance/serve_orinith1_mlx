# coder-aws-auth

> Chargement de credentials AWS et signature SigV4 de requêtes HTTP sortantes,
> encapsulant le SDK AWS Rust (`aws-config`, `aws-sigv4`) derrière une API
> synchrone/asynchrone minimale.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-aws-auth` centralise toute la logique d'authentification AWS en un seul
endroit :

- **Chargement de la configuration SDK** à partir du profil et de la région
  optionnels fournis par l'appelant, via la chaîne de providers standard
  `aws-config`.
- **Signature SigV4** d'une requête HTTP arbitraire (`method`, `url`, `headers`,
  `body`) en appliquant le protocole AWS Signature Version 4 via `aws-sigv4`.
- **Gestion d'erreurs typée** avec un enum `AwsAuthError` couvrant tous les
  points de défaillance (credentials, région, URI invalide, échec de signature)
  et exposant une méthode `is_retryable()` pour guider les politiques de retry.

**Frontières** : la crate ne fait aucune requête réseau propre (pas de client
HTTP) ; elle se contente de _signer_ des requêtes que l'appelant enverra
lui-même. Elle n'expose aucun état global mutable.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `aws-config` (feature `credentials-login`) — chargement de la configuration
    SDK et de la chaîne de providers de credentials.
  - `aws-credential-types` — trait `ProvideCredentials`, `SharedCredentialsProvider`,
    type `Credentials`.
  - `aws-sigv4` — algorithme de signature SigV4 (`sign`, `v4::SigningParams`,
    `SignableRequest`, `SignableBody`).
  - `aws-types` — `Region`.
  - `bytes` — `Bytes` pour le corps de la requête.
  - `http` — `HeaderMap`, `Method`, `Request`, `Uri`.
  - `thiserror` — dérivation de `Error` sur `AwsAuthError`.
  - `pretty_assertions` (dev) + `tokio` (dev, features `macros`, `rt-multi-thread`).
- **Crates dépendantes** (qui l'utilisent) : `coder-model-provider`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique : types publics (`AwsAuthConfig`, `AwsRequestToSign`, `AwsSignedRequest`, `AwsAuthError`, `AwsAuthContext`), impl de `AwsAuthContext`, tests d'intégration. |
| `config` | privé (`mod config`) | Chargement de `SdkConfig` via `aws_config::defaults`, extraction du provider de credentials et de la région résolue. |
| `signing` | privé (`mod signing`) | Conversion de `AwsRequestToSign` en `SignableRequest`, construction de `v4::SigningParams`, application des instructions SigV4, reconstruction du `AwsSignedRequest`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct AwsAuthConfig` | **pub** | racine | Configuration d'entrée : `profile: Option<String>`, `region: Option<String>`, `service: String`. Dérive `Debug, Clone, PartialEq, Eq`. |
| `struct AwsRequestToSign` | **pub** | racine | Requête HTTP à signer : `method: Method`, `url: String`, `headers: HeaderMap`, `body: Bytes`. Dérive `Debug, Clone, PartialEq, Eq`. |
| `struct AwsSignedRequest` | **pub** | racine | Résultat de la signature : `url: String`, `headers: HeaderMap` (contenant les en-têtes SigV4 ajoutés). Dérive `Debug, Clone, PartialEq, Eq`. |
| `enum AwsAuthError` | **pub** | racine | Erreurs possibles : `EmptyService`, `MissingCredentialsProvider`, `MissingRegion`, `Credentials`, `InvalidUri`, `BuildHttpRequest`, `InvalidHeaderValue`, `SigningRequest`, `SigningParams`, `SigningFailure`. Dérive `Debug, Error`. |
| `impl AwsAuthError` | **pub** | racine | Méthode `is_retryable(&self) -> bool`. |
| `struct AwsAuthContext` | **pub** | racine | Contexte chargé prêt à signer : champs privés `credentials_provider: SharedCredentialsProvider`, `region: String`, `service: String`. Dérive `Clone`. |
| `impl fmt::Debug for AwsAuthContext` | privé (trait impl) | racine | Affiche region/service uniquement (omet les credentials). |
| `impl AwsAuthContext` | **pub** | racine | Méthodes `load`, `region`, `service`, `sign`, `sign_at` (privée). |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `AwsAuthContext::load(config: AwsAuthConfig) -> Result<Self, AwsAuthError>` | **pub** `async` | racine | Charge le SDK AWS, extrait le provider de credentials et la région, valide que `service` n'est pas vide après trim. |
| `AwsAuthContext::region(&self) -> &str` | **pub** | racine | Accès en lecture à la région résolue. |
| `AwsAuthContext::service(&self) -> &str` | **pub** | racine | Accès en lecture au nom de service AWS. |
| `AwsAuthContext::sign(&self, request: AwsRequestToSign) -> Result<AwsSignedRequest, AwsAuthError>` | **pub** `async` | racine | Signe la requête avec `SystemTime::now()`. Délègue à `sign_at`. |
| `AwsAuthContext::sign_at(&self, request: AwsRequestToSign, time: SystemTime) -> Result<AwsSignedRequest, AwsAuthError>` | privé `async` | racine | Résout les credentials puis appelle `signing::sign_request`. Point d'entrée des tests (horodatage déterministe). |
| `AwsAuthError::is_retryable(&self) -> bool` | **pub** | racine | Retourne `true` pour `CredentialsError::ProviderTimedOut` et `ProviderError` uniquement. |
| `config::load_sdk_config(config: &AwsAuthConfig) -> Result<SdkConfig, AwsAuthError>` | `pub(crate)` `async` | `config` | Valide `service` non vide, construit le loader `aws_config::defaults`, applique profil et région optionnels. |
| `config::credentials_provider(sdk_config: &SdkConfig) -> Result<SharedCredentialsProvider, AwsAuthError>` | `pub(crate)` | `config` | Extrait le provider de credentials ou retourne `MissingCredentialsProvider`. |
| `config::resolved_region(sdk_config: &SdkConfig) -> Result<String, AwsAuthError>` | `pub(crate)` | `config` | Extrait la région résolue ou retourne `MissingRegion`. |
| `signing::sign_request(credentials: &Credentials, region: &str, service: &str, request: AwsRequestToSign, time: SystemTime) -> Result<AwsSignedRequest, AwsAuthError>` | `pub(crate)` | `signing` | Construit un `SignableRequest` à partir des headers, crée les `v4::SigningParams`, signe, applique les instructions sur un `http::Request`, renvoie l'URL et les headers résultants. |
| `signing::header_value(headers: &HeaderMap, name: &str) -> Option<String>` | `pub(crate)` `#[cfg(test)]` | `signing` | Helper de test : extrait la valeur d'un header sous forme de `String`. |

### 4.3 Constantes / statiques

Aucune constante ou variable statique définie dans cette crate.

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` — tous les types publics sont définis directement dans `lib.rs`
et accessibles via `coder_aws_auth::*`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_aws_auth (lib.rs)"]
        CONFIG_TYPES["AwsAuthConfig\nAwsRequestToSign\nAwsSignedRequest\nAwsAuthError"]
        CTX["AwsAuthContext\n(load / sign / region / service)"]
    end

    subgraph modcfg["mod config (privé)"]
        LC["load_sdk_config"]
        CP["credentials_provider"]
        RR["resolved_region"]
        LC --> CP
        LC --> RR
    end

    subgraph modsign["mod signing (privé)"]
        SR["sign_request"]
        HV["header_value (cfg test)"]
    end

    CTX -->|"async load()"| LC
    CTX -->|"async sign_at()"| SR

    LC -.->|"aws-config"| AWSCFG["aws_config"]
    CP -.->|"aws-credential-types"| AWSCRED["aws_credential_types"]
    SR -.->|"aws-sigv4"| AWSSIG["aws_sigv4"]
    SR -.->|"http"| HTTP["http crate"]
```

## 6. Diagramme de flux (signature d'une requête)

```mermaid
flowchart TD
    A["Appelant : AwsAuthContext::sign(request)"] --> B["sign_at(request, SystemTime::now())"]
    B --> C["credentials_provider.provide_credentials().await"]
    C -->|"Err"| E1["AwsAuthError::Credentials"]
    C -->|"Ok(credentials)"| D["signing::sign_request(credentials, region, service, request, time)"]
    D --> D1["Convertir headers → Vec paires str"]
    D1 -->|"Err ToStr"| E2["AwsAuthError::InvalidHeaderValue"]
    D1 --> D2["SignableRequest::new(method, url, headers, body)"]
    D2 -->|"Err"| E3["AwsAuthError::SigningRequest"]
    D2 --> D3["v4::SigningParams::builder().build()"]
    D3 -->|"Err"| E4["AwsAuthError::SigningParams"]
    D3 --> D4["aws_sigv4::http_request::sign(signable, params)"]
    D4 -->|"Err"| E5["AwsAuthError::SigningFailure"]
    D4 --> D5["instructions.apply_to_request_http1x"]
    D5 --> D6["AwsSignedRequest { url, headers }"]
    D6 --> Z["Ok(AwsSignedRequest)"]
```

## 7. Diagramme de séquence (chargement + signature)

```mermaid
sequenceDiagram
    participant Caller as "coder-model-provider"
    participant Ctx as "AwsAuthContext"
    participant Cfg as "mod config"
    participant SDK as "aws_config SDK"
    participant Sign as "mod signing"
    participant SigV4 as "aws_sigv4"

    Caller->>Ctx: load(AwsAuthConfig)
    Ctx->>Cfg: load_sdk_config(config)
    Cfg->>SDK: aws_config::defaults(...).load().await
    SDK-->>Cfg: SdkConfig
    Cfg->>Cfg: credentials_provider(sdk_config)
    Cfg->>Cfg: resolved_region(sdk_config)
    Cfg-->>Ctx: Ok(provider, region)
    Ctx-->>Caller: Ok(AwsAuthContext)

    Caller->>Ctx: sign(AwsRequestToSign)
    Ctx->>Ctx: sign_at(request, now())
    Ctx->>Ctx: provide_credentials().await
    Ctx->>Sign: sign_request(credentials, region, service, request, time)
    Sign->>SigV4: SignableRequest::new(...)
    Sign->>SigV4: v4::SigningParams::builder().build()
    Sign->>SigV4: sign(signable_request, params)
    SigV4-->>Sign: (instructions, _signature)
    Sign->>Sign: instructions.apply_to_request_http1x
    Sign-->>Ctx: Ok(AwsSignedRequest)
    Ctx-->>Caller: Ok(AwsSignedRequest)
```

## 8. Points d'attention

- **`sign_at` est privée** mais constitue le vrai point d'entrée des tests :
  elle accepte un `SystemTime` arbitraire pour produire des signatures
  déterministes. `sign` est juste un wrapper sur `SystemTime::now()`.
- **Validation de `service` en double** : la vérification `service.trim().is_empty()`
  est effectuée à la fois dans `config::load_sdk_config` (retourne
  `AwsAuthError::EmptyService` tôt) et dans `AwsAuthContext::load` (trim avant
  stockage). La logique de validation vit dans `config.rs` ; `lib.rs` se
  contente de trimmer la valeur stockée.
- **`is_retryable()` est restrictif** : seules les variantes `ProviderTimedOut`
  et `ProviderError` sont considérées retryables. Les erreurs de configuration
  (`NotLoaded`, `InvalidConfiguration`) et les erreurs de signature sont
  définitives.
- **`SharedCredentialsProvider`** implémente `Clone` mais pas `Debug` de façon
  significative — d'où le `impl fmt::Debug for AwsAuthContext` manuel qui omet
  le provider avec `finish_non_exhaustive()`.
- **Dépendance à `aws-config` feature `credentials-login`** : active la chaîne
  de providers de login interactif (SSO AWS). Cette feature peut augmenter
  sensiblement le temps de compilation.
- **Pas de doctests** (`doctest = false`). La couverture vient de 4 tests
  `#[tokio::test]` et 2 tests `#[test]` synchrones dans `lib.rs`.
- **Aucun `unsafe`**, aucun `unwrap`/`expect` en code de production.
