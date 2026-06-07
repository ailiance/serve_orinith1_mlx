# coder-utils-image

> Chargement, décodage, redimensionnement et encodage d'images pour les
> prompts LLM : normalise tout fichier image en PNG/JPEG/WebP sous 2 048 px,
> avec cache LRU par digest SHA-1 et conversion en data URL base64.

| | |
|---|---|
| **Couche** | 1 |
| **Type** | lib (+ bench `prompt_images`) |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-image` expose une seule fonction d'entrée publique,
`load_for_prompt_bytes`, qui transforme un contenu binaire d'image en un
`EncodedImage` prêt à être intégré dans un prompt multimodal :

- **Détection du format** via la signature magique du fichier (`image::guess_format`).
- **Décodage** en `DynamicImage` (prend en charge PNG, JPEG, GIF, WebP).
- **Redimensionnement** si une dimension dépasse `MAX_DIMENSION` (2 048 px) :
  mise à l'échelle proportionnelle avec le filtre Triangle.
- **Encodage de sortie** : passe-travers octet-par-octet pour PNG, JPEG et
  WebP dans les limites ; réencodage PNG RGBA8 pour GIF ou formats non
  supportés.
- **Cache LRU** global (32 entrées) indexé par `(sha1_digest(bytes), mode)` :
  un même fichier non modifié est traité une seule fois quelle que soit la
  crate appelante.
- **Conversion data URL** via `EncodedImage::into_data_url` pour injection
  directe dans un prompt (`data:image/png;base64,...`).

**Ce que la crate ne fait PAS** : elle ne lit pas de fichiers depuis le disque
(l'appelant fournit les octets), ne gère pas de chemins réseau, et n'expose
aucune API asynchrone propre (le cache interne est bloquant/synchrone).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-utils-cache` — `BlockingLruCache` et `sha1_digest`.
- **Dépendances externes notables** :
  - `base64` — encodage STANDARD pour la data URL.
  - `image` (features `jpeg`, `png`, `gif`, `webp`) — décodage/encodage
    d'images ; `JpegEncoder` (qualité 85), `PngEncoder`, `WebPEncoder`
    (lossless).
  - `mime_guess` — inférence du type MIME depuis l'extension de chemin
    (utilisée dans la construction d'erreur `UnsupportedImageFormat`).
  - `thiserror` — dérivation de `ImageProcessingError`.
  - `tokio` (features `fs`, `rt`, `rt-multi-thread`, `macros`) — runtime pour
    les tests `#[tokio::test]`.
  - `divan` (dev) — harness de benchmark.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-core`, `coder-protocol`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Définit `EncodedImage`, `PromptImageMode`, `ImageCacheKey`, la constante `MAX_DIMENSION`, le cache global `IMAGE_CACHE`, et les fonctions `load_for_prompt_bytes`, `can_preserve_source_bytes`, `encode_image`, `format_to_mime`. Héberge les tests unitaires. |
| `error` | **pub** (`pub mod error`) | Définit l'enum `ImageProcessingError` avec ses variantes et la logique de construction dans `decode_error`. |
| `tests` | privé (`#[cfg(test)]`) | Tests unitaires dans `lib.rs`. |
| `benches/prompt_images` | binaire de bench | Benchmarks `divan` pour les chemins cache-miss et cache-hit sur des fixtures synthétiques PNG/JPEG. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct EncodedImage` | **pub** | racine | Résultat du traitement : octets encodés, type MIME, dimensions finales. Dérive `Debug`, `Clone`. |
| `impl EncodedImage` | **pub** | racine | `into_data_url(self) -> String` — produit `data:<mime>;base64,<b64>`. |
| `enum PromptImageMode` | **pub** | racine | `ResizeToFit` : redimensionne si > `MAX_DIMENSION` ; `Original` : pas de redimensionnement. Dérive `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`. |
| `struct ImageCacheKey` | privé | racine | Clé du cache : `digest: [u8; 20]` (SHA-1) + `mode: PromptImageMode`. Dérive `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Hash`. |
| `enum ImageProcessingError` | **pub** | `error` | Variantes d'erreur : `Read`, `Decode`, `Encode`, `UnsupportedImageFormat`. Dérive `Debug`, `thiserror::Error`. |
| `impl ImageProcessingError` | **pub** | `error` | `decode_error(path, source) -> Self` et `is_invalid_image(&self) -> bool`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `load_for_prompt_bytes(path: &Path, file_bytes: Vec<u8>, mode: PromptImageMode) -> Result<EncodedImage, ImageProcessingError>` | **pub** | racine | Point d'entrée principal. Calcule la clé de cache, délègue au cache LRU ; si cache miss : détecte le format, décode, redimensionne si nécessaire, encode, retourne l'`EncodedImage`. |
| `EncodedImage::into_data_url(self) -> String` | **pub** | racine | Encode les octets en base64 STANDARD et formate `data:<mime>;base64,<b64>`. |
| `can_preserve_source_bytes(format: ImageFormat) -> bool` | privé | racine | Retourne `true` pour PNG, JPEG, WebP (formats passables tels quels) ; `false` pour GIF et autres. |
| `encode_image(image: &DynamicImage, preferred_format: ImageFormat) -> Result<(Vec<u8>, ImageFormat), ImageProcessingError>` | privé | racine | Encode `image` dans le format cible (PNG RGBA8, JPEG qualité 85, WebP lossless). Normalise tout format inconnu en PNG. |
| `format_to_mime(format: ImageFormat) -> String` | privé | racine | Mappe `ImageFormat` → chaîne MIME (`"image/jpeg"`, `"image/gif"`, `"image/webp"`, sinon `"image/png"`). |
| `ImageProcessingError::decode_error(path: &Path, source: ImageError) -> Self` | **pub** | `error` | Si `source` est `ImageError::Decoding`, retourne `Decode { path, source }` ; sinon infère le MIME via `mime_guess` et retourne `UnsupportedImageFormat { mime }`. |
| `ImageProcessingError::is_invalid_image(&self) -> bool` | **pub** | `error` | Retourne `true` uniquement si la variante est `Decode { source: ImageError::Decoding(_), .. }`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `MAX_DIMENSION` | **pub** `const u32` | racine | `2048` — dimension maximale (largeur ou hauteur) avant redimensionnement. |
| `IMAGE_CACHE` | privé `static LazyLock<BlockingLruCache<ImageCacheKey, EncodedImage>>` | racine | Cache LRU global de 32 entrées. Initialisé paresseusement ; partagé entre tous les appels dans le processus. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `ImageProcessingError` | `crate::error::ImageProcessingError` |

> `pub mod error` est public mais `ImageProcessingError` est aussi réexporté
> à la racine pour éviter d'avoir à qualifier `error::ImageProcessingError`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_image"]
        subgraph librs["lib.rs (racine)"]
            LFP["load_for_prompt_bytes"]
            EI["EncodedImage\ninto_data_url"]
            PIM["PromptImageMode"]
            ICK["ImageCacheKey (privé)"]
            IC["IMAGE_CACHE (LazyLock, privé)"]
            CPB["can_preserve_source_bytes (privé)"]
            ENC["encode_image (privé)"]
            FTM["format_to_mime (privé)"]
        end
        subgraph moderr["pub mod error"]
            IPE["ImageProcessingError\ndecode_error\nis_invalid_image"]
        end
        REEXPORT["pub use error::ImageProcessingError"]
    end

    LFP --> IC
    LFP --> CPB
    LFP --> ENC
    LFP --> FTM
    LFP --> IPE
    ENC --> FTM
    ENC --> IPE
    EI -->|"base64::STANDARD.encode"| B64["base64"]
    LFP -->|"sha1_digest + BlockingLruCache"| CACHE["coder-utils-cache"]
    LFP -->|"image::load_from_memory\nimage::guess_format\nDynamicImage::resize"| IMG["image crate"]
    ENC --> IMG
    IPE -->|"mime_guess::from_path"| MIME["mime_guess"]
    REEXPORT --> IPE
```

## 6. Diagramme de flux (load_for_prompt_bytes)

```mermaid
flowchart TD
    A["load_for_prompt_bytes(path, file_bytes, mode)"] --> B["sha1_digest(file_bytes)\n→ ImageCacheKey"]
    B --> C{"Cache hit ?"}
    C -->|oui| Z1["retourne Ok(EncodedImage clonée)"]
    C -->|non| D["image::guess_format(file_bytes)\n→ Option format"]
    D --> E["image::load_from_memory(file_bytes)\n→ DynamicImage ou Err Decode/Unsupported"]
    E --> F["dynamic.dimensions()\n→ (width, height)"]
    F --> G{"mode == Original\nou width <= 2048\net height <= 2048 ?"}
    G -->|oui| H{"format\npassable ?"}
    H -->|"PNG/JPEG/WebP"| I["EncodedImage { bytes = file_bytes, mime, w, h }"]
    H -->|"autre (GIF...)"| J["encode_image(dynamic, PNG)\n→ (bytes, format)"]
    J --> K["EncodedImage { bytes, mime, w, h }"]
    G -->|non| L["dynamic.resize(2048, 2048, Triangle)\n→ resized"]
    L --> M{"format passable ?"}
    M -->|oui| N["encode_image(resized, format_orig)"]
    M -->|non| O["encode_image(resized, PNG)"]
    N --> P["EncodedImage { bytes, mime, w_r, h_r }"]
    O --> P
    I --> Q["stocke dans IMAGE_CACHE"]
    K --> Q
    P --> Q
    Q --> Z2["retourne Ok(EncodedImage)"]
```

## 7. Diagramme de séquence (cache miss puis cache hit)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (ex. coder-core)"
    participant LFP as "load_for_prompt_bytes"
    participant Cache as "IMAGE_CACHE (BlockingLruCache)"
    participant Img as "image crate"
    participant B64 as "base64"

    Note over Caller,B64: Premier appel (cache miss)
    Caller->>LFP: load_for_prompt_bytes(path, bytes, ResizeToFit)
    LFP->>Cache: get_or_try_insert_with(key, closure)
    Cache-->>LFP: miss — exécute la closure
    LFP->>Img: guess_format(bytes)
    Img-->>LFP: ImageFormat::Png
    LFP->>Img: load_from_memory(bytes)
    Img-->>LFP: DynamicImage
    LFP->>Img: dynamic.resize(2048, 2048, Triangle)
    Img-->>LFP: resized DynamicImage
    LFP->>Img: PngEncoder::write_image(rgba, w, h)
    Img-->>LFP: Vec u8 encodés
    LFP-->>Cache: Ok(EncodedImage)
    Cache-->>LFP: EncodedImage (stockée)
    LFP-->>Caller: Ok(EncodedImage)

    Note over Caller,B64: Deuxième appel, mêmes octets (cache hit)
    Caller->>LFP: load_for_prompt_bytes(path, bytes, ResizeToFit)
    LFP->>Cache: get_or_try_insert_with(key, closure)
    Cache-->>LFP: hit — retourne clone direct
    LFP-->>Caller: Ok(EncodedImage)

    Note over Caller,B64: Conversion en data URL
    Caller->>LFP: encoded.into_data_url()
    LFP->>B64: STANDARD.encode(bytes)
    B64-->>LFP: String base64
    LFP-->>Caller: "data:image/png;base64,..."
```

## 8. Points d'attention

- **`unwrap_or(NonZeroUsize::MIN)` dans l'initialisation du cache** : la
  valeur `NonZeroUsize::new(32)` ne peut pas retourner `None` (32 != 0), mais
  la branche `unwrap_or` est présente pour satisfaire la vérification de type.
  En pratique `NonZeroUsize::MIN` (= 1) ne serait jamais atteint.

- **GIF animé non supporté** : la crate `image` lit uniquement la première
  trame des GIF. Ce comportement est documenté en commentaire dans
  `can_preserve_source_bytes` : les GIF ne sont jamais passés en
  passe-travers et sont systématiquement réencodés en PNG.

- **Cache partagé entre threads** : `IMAGE_CACHE` est un `LazyLock` global.
  `BlockingLruCache` gère la synchronisation interne. Si le même digest est
  demandé concurremment (ex. deux tâches Tokio), une seule exécutera la
  closure d'encodage (selon l'implémentation de `BlockingLruCache`).

- **Qualité JPEG fixe à 85** : `JpegEncoder::new_with_quality(&mut buffer, 85)`.
  Ce choix est silencieux dans le code — un bon compromis taille/qualité pour
  les prompts, mais non configurable par l'appelant.

- **WebP lossless** : `WebPEncoder::new_lossless` est utilisé à la fois pour
  les WebP passables et les WebP réencodés. Les WebP animés ne sont pas pris
  en compte.

- **`path` dans `load_for_prompt_bytes` est utilisé uniquement pour les
  messages d'erreur** : la fonction accepte des octets bruts, pas un chemin
  de fichier. Le `path` sert exclusivement à alimenter `decode_error` et n'est
  pas lu depuis le disque.

- **Benchmarks dans `benches/prompt_images.rs`** : génèrent des fixtures
  synthétiques (screenshots UI et photos texturées) pour mesurer les chemins
  cache-miss et cache-hit. Le harness est `divan` (pas `criterion`).
  `CACHE_MISS_VARIANT_COUNT = 48` variantes sont créées en ajoutant un suffixe
  à chaque image pour garantir des cache misses distincts.
