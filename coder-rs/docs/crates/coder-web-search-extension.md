# coder-web-search-extension

> Extension feature-gatée qui expose l'outil de recherche web standalone
> (`web.run`) au modèle via la Responses API, avec routage de la requête vers
> le `SearchClient` de `coder-api` et sortie chiffrée opaque.

| | |
|---|---|
| **Couche** | 15 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-web-search-extension` intègre la recherche web en mode standalone dans
le cycle de vie du framework d'extension. Elle :

- S'enregistre comme `ThreadLifecycleContributor`, `ConfigContributor` et
  `ToolContributor`.
- Évalue à chaque configuration si la recherche est activée : feature flag
  `Feature::StandaloneWebSearch` + provider OpenAI + mode non `Disabled`.
- Expose l'outil `web.run` (namespace Responses API) qui accepte des commandes
  JSON `SearchCommands` (recherche, image, ouverture de page, find, screenshot,
  finance, météo, sports, heure).
- Construit un contexte conversationnel réduit pour la requête (deux derniers
  messages utilisateur visibles + jusqu'à 1 000 tokens de réponse assistant).
- Retourne une sortie chiffrée opaque (`EncryptedSearchOutput`) directement
  réinjectée dans le contexte du modèle.
- Émet des `ExtensionTurnItem::WebSearch` (start/completed) pour le suivi UI.

**Ce que la crate ne fait pas** : elle ne décode pas le contenu chiffré, ne
stocke pas l'historique de recherche, et ne gère pas la pagination côté client.
La description de l'outil est externalisée dans `web_run_description.md`.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-api` — `SearchClient`, `SearchRequest`, `SearchInput`, `SearchCommands`,
    `SearchQuery`, `SearchSettings`, `SearchFilters`, `AllowedCaller`,
    `ApproximateLocation`, `LocationType`, `SearchContextSize`, `ReqwestTransport`
  - `coder-core` — `Config`, `parse_turn_item`, `web_search_action_detail`
  - `coder-extension-api` — traits framework + `ToolExecutor`, `ToolCall`,
    `ToolSpec`, `ToolOutput`, `ToolName`, `FunctionCallError`,
    `ExtensionTurnItem`, `ResponsesApiTool`,
    `parse_tool_input_schema_without_compaction`
  - `coder-features` — `Feature::StandaloneWebSearch`
  - `coder-login` — `AuthManager`, `build_reqwest_client`
  - `coder-model-provider` — `create_model_provider`, `SharedModelProvider`
  - `coder-model-provider-info` — `ModelProviderInfo`
  - `coder-protocol` — `WebSearchItem`, `WebSearchAction`,
    `WebSearchMode`, `WebSearchContextSize`, types de config
  - `coder-tools` — `ResponsesApiNamespace`, `ResponsesApiNamespaceTool`,
    `ToolExposure`, `default_namespace_description`,
    `retain_tail_from_last_n_user_messages`,
    `truncate_assistant_output_text_to_token_budget`
- **Dépendances externes notables** :
  - `async-trait`, `http`, `schemars`, `serde_json`, `url`
  - `pretty_assertions` (dev)
- **Crates dépendantes** : `coder-app-server`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les modules (tous privés), réexporte `install`. |
| `extension` | privé | `WebSearchExtension` + `WebSearchExtensionConfig` ; implémentation des trois traits ; `search_settings` ; tests inline. |
| `history` | privé | `recent_input` : sélection des messages récents (2 turns user + assistant tronqué) pour le contexte de recherche. Tests inline. |
| `output` | privé | `EncryptedSearchOutput` : implémente `ToolOutput`, wraps la chaîne chiffrée. Tests inline. |
| `schema` | privé | `commands_schema` : génère le JSON Schema de `SearchCommands` via `schemars`. |
| `tool` | privé | `WebSearchTool` : `ToolExecutor<ToolCall>`, `spec`, `handle`, `parse_commands`, `command_action`, `query_action`, `literal_url`, `web_search_item`. Tests inline. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct WebSearchExtension` | privé | `extension` | Tient `auth_manager`. Implémente `ThreadLifecycleContributor`, `ConfigContributor`, `ToolContributor`. |
| `struct WebSearchExtensionConfig` | privé | `extension` | Config dérivée : `enabled: bool`, `provider: ModelProviderInfo`, `settings: SearchSettings`. |
| `impl From<&Config> for WebSearchExtensionConfig` | privé | `extension` | Calcule `enabled`, mappe les settings de localisation/taille/filtres. |
| `struct WebSearchTool` | `pub(crate)` | `tool` | `ToolExecutor<ToolCall>` ; champs : `session_id`, `provider`, `settings`. |
| `struct EncryptedSearchOutput` | `pub(crate)` | `output` | Wraps `encrypted_output: String`. Implémente `ToolOutput`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `install(registry: &mut ExtensionRegistryBuilder<Config>, auth_manager: Arc<AuthManager>)` | **pub** | `extension` | Enregistre les trois contributors. |
| `search_settings(config: &Config, web_search_mode: WebSearchMode) -> SearchSettings` | privé | `extension` | Projette la config utilisateur en `SearchSettings` (localisation, taille contexte, filtres, `allowed_callers`, `external_web_access`). |
| `recent_input(items: &[ResponseItem]) -> Option<SearchInput>` | `pub(crate)` | `history` | Construit le contexte conversationnel (2 derniers turns user + 1 000 tokens assistant). |
| `push_visible_message(messages: &mut Vec<ResponseItem>, item: &ResponseItem)` | privé | `history` | Filtre et pousse les messages visibles (assistant complet, user texte-seul). |
| `commands_schema() -> Value` | `pub(crate)` | `schema` | Génère le JSON Schema de `SearchCommands` (draft 2019-09, inline subschemas). |
| `EncryptedSearchOutput::new(encrypted_output: String) -> Self` | `pub(crate)` | `output` | Constructeur. |
| `EncryptedSearchOutput::to_response_item(&self, call_id: &str, _payload: &ToolPayload) -> ResponseInputItem` | privé (trait) | `output` | Emballe en `FunctionCallOutput` avec `EncryptedContent`. |
| `WebSearchTool::tool_name(&self) -> ToolName` | privé (trait) | `tool` | `ToolName::namespaced("web", "run")`. |
| `WebSearchTool::spec(&self) -> ToolSpec` | privé (trait) | `tool` | Construit `ToolSpec::Namespace` avec le schema `SearchCommands` (sans compaction). |
| `WebSearchTool::exposure(&self) -> ToolExposure` | privé (trait) | `tool` | `ToolExposure::DirectModelOnly`. |
| `WebSearchTool::supports_parallel_tool_calls(&self) -> bool` | privé (trait) | `tool` | `true`. |
| `WebSearchTool::handle(&self, call: ToolCall) -> Result<Box<dyn ToolOutput>, FunctionCallError>` | privé (trait) | `tool` | Résout provider/auth, construit `SearchRequest`, appelle `SearchClient`, retourne `EncryptedSearchOutput`. |
| `parse_commands(call: &ToolCall) -> Result<SearchCommands, FunctionCallError>` | privé | `tool` | Désérialise les arguments JSON (vide → defaults). |
| `command_action(commands: &SearchCommands) -> WebSearchAction` | privé | `tool` | Dérive l'action UI (Search, OpenPage, FindInPage, Other) pour le suivi. |
| `query_action(queries: &[SearchQuery]) -> Option<WebSearchAction>` | privé | `tool` | Un seul query → `Search { query }` ; plusieurs → `Search { queries }`. |
| `literal_url(ref_id: &str) -> Option<String>` | privé | `tool` | Renvoie `Some(ref_id)` si parseable comme URL absolue. |
| `web_search_item(call_id: &str, action: WebSearchAction) -> ExtensionTurnItem` | privé | `tool` | Construit `ExtensionTurnItem::WebSearch`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `WEB_NAMESPACE` | `pub(crate) const &str` | `tool` | `"web"` — namespace Responses API. |
| `RUN_TOOL_NAME` | `pub(crate) const &str` | `tool` | `"run"` — nom de l'outil. |
| `WEB_RUN_DESCRIPTION` | privé `const &str` | `tool` | `include_str!("../web_run_description.md")` — description de l'outil. |
| `ASSISTANT_CONTEXT_TOKEN_LIMIT` | privé `const usize` | `history` | `1_000` — budget tokens pour le contexte assistant. |
| `ASSISTANT_ROLE` | privé `const &str` | `history` | `"assistant"`. |
| `USER_ROLE` | privé `const &str` | `history` | `"user"`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `install` | `extension::install` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_web_search_extension"]
        LIB["lib.rs\npub use install"]
        EXT["mod extension (privé)\nWebSearchExtension\nWebSearchExtensionConfig\ninstall\nsearch_settings"]
        TOOL["mod tool (privé)\nWebSearchTool\nparse_commands\ncommand_action"]
        HIST["mod history (privé)\nrecent_input"]
        OUT["mod output (privé)\nEncryptedSearchOutput"]
        SCH["mod schema (privé)\ncommands_schema"]
    end

    LIB --> EXT
    EXT --> TOOL
    TOOL --> HIST
    TOOL --> OUT
    TOOL --> SCH

    EXT -.->|"Config / Feature"| CCORE["coder-core\ncoder-features"]
    EXT -.->|"AuthManager"| CLOGIN["coder-login"]
    EXT -.->|"ModelProviderInfo"| CMP["coder-model-provider\ncoder-model-provider-info"]
    EXT -.->|"ToolContributor"| CEXTAPI["coder-extension-api"]
    TOOL -.->|"SearchClient\nSearchRequest"| CAPI["coder-api"]
    TOOL -.->|"ToolSpec / ToolOutput\nResponsesApiNamespace"| CTOOLS["coder-tools"]
    TOOL -.->|"WebSearchItem\nWebSearchAction"| CPROT["coder-protocol"]
    SCH -.->|"SearchCommands"| CAPI
```

## 6. Diagramme de flux (exécution du web.run)

```mermaid
flowchart TD
    A["ToolExecutor::handle(call)"] --> B["parse_commands(call)\n→ SearchCommands"]
    B --> C["command_action(commands)\n→ WebSearchAction (pour UI)"]
    C --> D["provider.api_provider() + api_auth()\n→ provider, auth"]
    D --> E["SearchClient::new(transport, provider, auth)"]
    E --> F["recent_input(history)\n→ Option SearchInput\n(2 turns user + 1k tokens assistant)"]
    F --> G["SearchRequest {\nid=session_id, model,\ninput, commands,\nsettings, max_output_tokens\n}"]
    G --> H["emit_started(WebSearch Other)"]
    H --> I["client.search(request, headers)\n→ SearchResponse"]
    I --> J["emit_completed(WebSearch action)"]
    J --> K["EncryptedSearchOutput(response.encrypted_output)"]
    K --> L["to_response_item\n→ FunctionCallOutput\nEncryptedContent"]
```

## 7. Diagramme de séquence (construction du contexte conversationnel)

```mermaid
sequenceDiagram
    participant T as "WebSearchTool::handle"
    participant H as "recent_input(items)"
    participant RT as "retain_tail_from_last_n_user_messages"
    participant TR as "truncate_assistant_output_text_to_token_budget"

    T->>H: recent_input(call.conversation_history.items())
    loop pour chaque ResponseItem
        H->>H: push_visible_message\n(filtre: assistant complet,\nuser texte seul hors context-fragments)
    end
    H->>RT: retain_tail(messages, 2)
    Note over RT: garde les 2 derniers messages\nutilisateur et tout ce qui suit
    RT-->>H: messages réduits
    H->>TR: truncate_assistant_output_text(messages, 1000 tokens)
    Note over TR: tronque le texte assistant\nau budget de tokens
    TR-->>H: messages finaux
    H-->>T: Some(SearchInput::Items(messages))
```

## 8. Points d'attention

- **Sortie chiffrée opaque** : `EncryptedSearchOutput` passe directement la
  valeur `encrypted_output` du serveur au modèle sans décodage côté client.
  Le contenu réel des résultats de recherche n'est jamais disponible en clair
  dans cette crate.
- **TODO non résolu** : `output.rs` contient un commentaire `// TODO: Make
  standalone search honor memories.disable_on_external_context, as hosted web
  search does.` — les préférences de mémoire ne sont pas encore appliquées à
  la recherche web standalone.
- **`parse_tool_input_schema_without_compaction`** : contrairement à l'outil
  imagegen qui utilise `parse_tool_input_schema`, le web search utilise la
  variante sans compaction pour conserver les descriptions de champs dans le
  schéma (important pour le fonctionnement correct de l'outil).
- **`ToolExposure::DirectModelOnly`** : l'outil n'est exposé qu'au modèle, pas
  à l'interface utilisateur directement.
- **`supports_parallel_tool_calls → true`** : le modèle peut émettre plusieurs
  appels `web.run` en parallèle dans un même tour.
- **Mode `WebSearchMode::Cached`** : quand le mode est `Cached`, l'extension
  est activée mais `external_web_access` est mis à `false`, signalant au serveur
  de ne servir que des résultats en cache.
- **Filtrage des messages contextuels** : `push_visible_message` exclut les
  messages user qui sont des fragments contextuels (détectés via
  `parse_turn_item` / `TurnItem::UserMessage`) pour éviter de polluer le
  contexte de recherche avec des injections d'environnement.
