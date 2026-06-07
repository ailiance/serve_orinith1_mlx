# coder-image-generation-extension

> Extension feature-gatée qui expose un outil de génération et d'édition
> d'images (`image_gen.imagegen`) au modèle, en s'appuyant sur le backend
> `coder-api` `ImagesClient` via le provider de modèles actif.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-image-generation-extension` ajoute la capacité de génération et
d'édition d'images en mode standalone (hors code-mode). Elle :

- S'enregistre comme `ThreadLifecycleContributor`, `ConfigContributor` et
  `ToolContributor` dans le framework d'extension.
- Évalue à chaque (re)configuration si la génération d'images est activée
  (feature flag `Feature::ImageGenExt` + provider OpenAI + auth backend Coder).
- Expose l'outil `image_gen.imagegen` (namespace Responses API) au modèle :
  l'outil accepte un `prompt` et une `action` (`generate` | `edit`).
- Pour l'action `edit`, reconstruit le contexte d'images à partir de
  l'historique de conversation (images utilisateur + images générées
  précédemment, avec une limite de `MAX_EDIT_IMAGES = 5`).
- Émet des `ExtensionTurnItem::ImageGeneration` (start/completed) pour le suivi
  temps-réel côté UI.

**Ce que la crate ne fait pas** : elle n'implémente pas de stockage local
d'images, ne gère pas le téléchargement, et ne contient aucune logique de
compression ou de redimensionnement. La description de l'outil est externalisée
dans `imagegen_description.md`.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-api` — `ImageGenerationRequest`, `ImageEditRequest`, `ImageResponse`,
    `ImagesClient`, `ReqwestTransport`, `ImageBackground`, `ImageQuality`, `ImageUrl`
  - `coder-core` — `Config`
  - `coder-extension-api` — traits framework (`ThreadLifecycleContributor`,
    `ConfigContributor`, `ToolContributor`, `ToolExecutor`, `ToolOutput`,
    `ToolSpec`, `ToolCall`, `ToolPayload`, `FunctionCallError`,
    `ExtensionTurnItem`, `parse_tool_input_schema`)
  - `coder-features` — `Feature::ImageGenExt`
  - `coder-login` — `AuthManager`, `build_reqwest_client`
  - `coder-model-provider` — `create_model_provider`, `SharedModelProvider`
  - `coder-model-provider-info` — `ModelProviderInfo`
  - `coder-protocol` — `ImageGenerationItem`, `ContentItem`, `ResponseItem`,
    `FunctionCallOutputPayload`, `FunctionCallOutputContentItem`,
    `FunctionCallOutputBody`, `ResponseInputItem`, `DEFAULT_IMAGE_DETAIL`
  - `coder-tools` — `ResponsesApiNamespace`, `ResponsesApiNamespaceTool`,
    `ResponsesApiTool`, `ToolExposure`, `default_namespace_description`
- **Dépendances externes notables** :
  - `async-trait`, `http`, `schemars`, `serde`, `serde_json`
  - `pretty_assertions` (dev)
- **Crates dépendantes** : `coder-app-server`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les modules, réexporte `install`, déclare `IMAGE_GEN_NAMESPACE` et `IMAGEGEN_TOOL_NAME`. |
| `extension` | privé | Struct `ImageGenerationExtension` + `ImageGenerationExtensionConfig` ; implémentation des trois traits framework ; fonction `install`. |
| `backend` | privé | `CoderImagesBackend` : pont vers `ImagesClient` (résolution provider/auth, appels `generate` et `edit`). |
| `tool` | privé | `ImageGenerationTool` : `ToolExecutor`, spec JSON Schema, parsing des args, logique `edit_images`, `truncate_images`, `GeneratedImageOutput`. |
| `tests` (`#[path = "tests.rs"]`) | privé (`cfg(test)`) | Tests unitaires : spec namespace, defaults generate, output response item, sélection et troncature des images d'édition. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct ImageGenerationExtension` | privé | `extension` | Tient `auth_manager`. Implémente `ThreadLifecycleContributor`, `ConfigContributor`, `ToolContributor`. |
| `struct ImageGenerationExtensionConfig` | privé | `extension` | Config dérivée : `enabled: bool`, `provider: ModelProviderInfo`. |
| `impl From<&Config> for ImageGenerationExtensionConfig` | privé | `extension` | Évalue `Feature::ImageGenExt && provider.is_openai()`. |
| `struct CoderImagesBackend` | `pub(crate)` | `backend` | Wraps `SharedModelProvider` ; construit `ImagesClient` à la demande. |
| `struct ImageGenerationTool` | `pub(crate)` | `tool` | `ToolExecutor<ToolCall>` : `tool_name`, `spec`, `exposure`, `handle`. |
| `struct ImagegenArgs` | privé | `tool` | Args désérialisés depuis le JSON de l'appel : `prompt: String`, `action: ImagegenAction`. |
| `enum ImagegenAction` | privé | `tool` | `Generate` \| `Edit`. Serde : `lowercase`. |
| `enum ImageRequest` | privé | `tool` | `Generate(ImageGenerationRequest)` \| `Edit(ImageEditRequest)`. |
| `struct GeneratedImageOutput` | privé | `tool` | Implémente `ToolOutput` : `log_preview`, `success_for_logging`, `to_response_item`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `install(registry: &mut ExtensionRegistryBuilder<Config>, auth_manager: Arc<AuthManager>)` | **pub** | `extension` | Enregistre les trois contributors. |
| `CoderImagesBackend::new(provider: SharedModelProvider) -> Self` | `pub(crate)` | `backend` | Constructeur. |
| `CoderImagesBackend::client(&self) -> Result<ImagesClient<ReqwestTransport>, String>` | privé | `backend` | Résout provider + auth et construit le client. |
| `CoderImagesBackend::generate(&self, request: ImageGenerationRequest) -> Result<ImageResponse, String>` | `pub(crate)` | `backend` | Appel de génération. |
| `CoderImagesBackend::edit(&self, request: ImageEditRequest) -> Result<ImageResponse, String>` | `pub(crate)` | `backend` | Appel d'édition. |
| `ImageGenerationTool::new(backend: CoderImagesBackend) -> Self` | `pub(crate)` | `tool` | Constructeur. |
| `request_for_action(args: &ImagegenArgs, history: &[ResponseItem]) -> Result<ImageRequest, FunctionCallError>` | privé | `tool` | Construit la requête API selon l'action ; pour `Edit`, appelle `edit_images`. |
| `edit_images(history: &[ResponseItem]) -> Vec<ImageUrl>` | privé | `tool` | Sélectionne les images d'édition depuis l'historique (anchor utilisateur + générées après). |
| `truncate_images(user_images: Vec<ImageUrl>, generated_images: Vec<ImageUrl>) -> Vec<ImageUrl>` | privé | `tool` | Tronque à `MAX_EDIT_IMAGES` en préservant au minimum une image générée. |
| `parse_args(call: &ToolCall) -> Result<ImagegenArgs, FunctionCallError>` | privé | `tool` | Désérialise les arguments JSON. |
| `imagegen_tool_spec() -> ToolSpec` | privé | `tool` | Construit la `ToolSpec::Namespace` avec le JSON Schema dérivé de `ImagegenArgs`. |
| `GeneratedImageOutput::log_preview(&self) -> String` | privé (trait) | `tool` | `"[generated image]"`. |
| `GeneratedImageOutput::to_response_item(&self, call_id: &str, _payload: &ToolPayload) -> ResponseInputItem` | privé (trait) | `tool` | Emballe les bytes en `FunctionCallOutput` avec `InputImage` base64. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `IMAGE_GEN_NAMESPACE` | `pub(crate) const &str` | `lib.rs` | `"image_gen"` — nom du namespace Responses API. |
| `IMAGEGEN_TOOL_NAME` | `pub(crate) const &str` | `lib.rs` | `"imagegen"` — nom de l'outil. |
| `IMAGE_MODEL` | privé `const &str` | `tool` | `"gpt-image-2"` — modèle d'image fixe. |
| `MAX_EDIT_IMAGES` | privé `const usize` | `tool` | `5` — nombre maximal d'images en contexte d'édition. |
| `IMAGEGEN_DESCRIPTION` | privé `const &str` | `tool` | `include_str!("../imagegen_description.md")` — description de l'outil. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `install` | `extension::install` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_image_generation_extension"]
        LIB["lib.rs\nIMAGE_GEN_NAMESPACE\nIMAGEGEN_TOOL_NAME\npub use install"]
        EXT["mod extension (privé)\nImageGenerationExtension\nImageGenerationExtensionConfig\ninstall"]
        BE["mod backend (privé)\nCoderImagesBackend"]
        TOOL["mod tool (privé)\nImageGenerationTool\nImagegenArgs / Action\nGeneratedImageOutput\nimagegen_tool_spec\nedit_images / truncate_images"]
    end

    EXT --> BE
    EXT --> TOOL
    LIB --> EXT

    EXT -.->|"Config / Feature"| CCORE["coder-core\ncoder-features"]
    EXT -.->|"AuthManager"| CLOGIN["coder-login"]
    EXT -.->|"ModelProviderInfo\ncreate_model_provider"| CMP["coder-model-provider\ncoder-model-provider-info"]
    EXT -.->|"ToolContributor"| CEXTAPI["coder-extension-api"]
    BE -.->|"ImagesClient\nImageGenerationRequest\nImageEditRequest"| CAPI["coder-api"]
    TOOL -.->|"ToolSpec / ToolOutput\nResponsesApiNamespace"| CTOOLS["coder-tools"]
    TOOL -.->|"ResponseItem\nFunctionCallOutputPayload"| CPROT["coder-protocol"]
```

## 6. Diagramme de flux (exécution de l'outil imagegen)

```mermaid
flowchart TD
    A["ToolExecutor::handle(call)"] --> B["parse_args(call)\n→ ImagegenArgs"]
    B --> C["request_for_action(args, history)"]
    C --> D{"action ?"}
    D -->|"Generate"| E["ImageRequest::Generate\n(prompt, model=gpt-image-2,\nbackground=auto, quality=auto)"]
    D -->|"Edit"| F["edit_images(history)\n→ Vec images"]
    F --> G{"images vides ?"}
    G -->|"oui"| ERR["FunctionCallError::RespondToModel\n'no usable image in history'"]
    G -->|"non"| H["ImageRequest::Edit\n(images tronquées, prompt, ...)"]
    E --> I["emit_started(ImageGenerationItem in_progress)"]
    H --> I
    I --> J{"action ?"}
    J -->|"Generate"| K["backend.generate(request)"]
    J -->|"Edit"| L["backend.edit(request)"]
    K --> M["response.data[0].b64_json"]
    L --> M
    M --> N["emit_completed(ImageGenerationItem completed)"]
    N --> O["GeneratedImageOutput { result }"]
    O --> P["to_response_item → FunctionCallOutput\nInputImage base64 PNG"]
```

## 7. Diagramme de séquence (sélection des images pour l'édition)

```mermaid
sequenceDiagram
    participant T as "ImageGenerationTool::handle"
    participant EI as "edit_images(history)"
    participant TI as "truncate_images"
    participant BE as "CoderImagesBackend"

    T->>EI: edit_images(history)
    EI->>EI: trouver le dernier message user\ncontenant des InputImage (anchor)
    EI->>EI: collecter les ImageGenerationCall\naprès l'anchor
    EI->>EI: collecter les FunctionCallOutput\nde calls imagegen après l'anchor
    EI->>TI: truncate_images(user_images, generated_images)
    TI->>TI: excess = (user+gen).saturating_sub(5)
    TI->>TI: drainer generated[..drop_generated]\n(conserver au moins 1)
    TI->>TI: drainer user[..drop_user]
    TI->>TI: drainer generated restant si encore excess
    TI-->>EI: Vec images (max 5)
    EI-->>T: Vec<ImageUrl>
    T->>T: ImageRequest::Edit { images, prompt, ... }
    T->>BE: backend.edit(request)
    BE-->>T: Ok(ImageResponse)
```

## 8. Points d'attention

- **Feature gate double** : l'outil n'est exposé que si `Feature::ImageGenExt`
  est activé **et** que le provider est OpenAI **et** que l'auth utilise le
  backend Coder (`current_auth_uses_coder_backend`). Ces trois conditions sont
  évaluées à chaque reconfiguration via `From<&Config>`.
- **Modèle fixe** : `IMAGE_MODEL = "gpt-image-2"` est câblé en dur. Toute
  évolution du modèle d'image nécessite une modification de la constante.
- **Troncature d'images d'édition** : l'algorithme de `truncate_images` préserve
  en priorité la **dernière image générée** plutôt que les images utilisateur.
  Les images les plus anciennes (générées puis utilisateur) sont éliminées en
  premier.
- **Bytes encodés base64 non journalisés** : `GeneratedImageOutput::log_preview`
  retourne `"[generated image]"` pour éviter de polluer la télémétrie avec
  des MB de données.
- **`unwrap_or_else(|err| panic!(...))` dans `imagegen_tool_spec`** : justifié
  car la sérialisation du schéma JSON d'un type statique ne peut échouer qu'en
  cas de bug de programmation ; la panique est documentée dans le commentaire.
- **TODO dans `output.rs`** : la sortie de recherche chiffrée ne respecte pas
  encore `memories.disable_on_external_context` — dette signalée par un commentaire
  `// TODO`.
- **Pas de doctests** (`doctest = false`). Les tests unitaires couvrent la
  construction de spec, les defaults de `generate`, la sortie `to_response_item`,
  et les six scénarios de sélection/troncature d'images pour l'édition.
