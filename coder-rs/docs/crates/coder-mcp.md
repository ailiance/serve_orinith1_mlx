# coder-mcp

> Couche d'orchestration MCP (Model Context Protocol) côté agent : gère le
> cycle de vie des connexions vers les serveurs MCP, l'agrégation d'outils et
> de ressources, la normalisation des noms exposés au modèle, la politique
> d'élicitation, l'authentification OAuth des serveurs, et le cache disque des
> outils Coder Apps.

| | |
|---|---|
| **Couche** | 12 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-mcp` est la **façade MCP côté agent**. Elle assemble les clients RMCP
individuels (transport stdio ou Streamable HTTP) en un gestionnaire unique
(`McpConnectionManager`), expose une API homogène pour lister/appeler les
outils et lire des ressources, et prend en charge tous les aspects transverses :

- **Démarrage concurrent** : lance chaque serveur MCP en tâche Tokio parallèle
  et envoie des événements de progression (`McpStartupUpdate`, `McpStartupComplete`)
  dans la file EQ du protocole.
- **Normalisation des noms de tools** : `callable_namespace` / `callable_name`
  sont sanitisés (`^[a-zA-Z0-9_-]+$`), dédupliqués (suffixe SHA-1 en cas de
  collision), et tronqués à 64 caractères pour satisfaire l'API Responses.
- **Filtrage d'outils** : listes `enabled_tools` / `disabled_tools` par
  configuration ; filtrage spécifique des connecteurs Coder Apps (allow-list
  `is_connector_id_allowed`).
- **Politique d'élicitation** : `ElicitationRequestManager` décide en
  fonction de la `AskForApproval` et du `PermissionProfile` si une requête
  d'élicitation serveur est auto-acceptée, rejetée ou transmise comme événement
  de protocole.
- **Authentification OAuth** : découverte, résolution de portées, calcul du
  statut d'auth pour chaque serveur HTTP (Streamable HTTP + OAuth 2.0).
- **Cache disque Coder Apps** : snapshot JSON des tools scoped par utilisateur
  (SHA-1 de `account_id`/`chatgpt_user_id`) — évite de bloquer l'interface au
  démarrage quand le serveur `coder_apps` est lent.
- **Auth elicitation Coder Apps** : détection des échecs d'authentification
  de connecteurs dans les réponses d'outils, construction des charges
  `CoderAppsAuthElicitation` à renvoyer au client.
- **Snapshot de statut MCP** : `collect_mcp_server_status_snapshot_with_detail`
  produit un instantané complet (server infos, tools, resources, templates,
  auth statuses) utilisé par le TUI et l'API.

**Ce que la crate ne fait PAS** :

- Elle n'implémente pas le transport RMCP lui-même (délégué à `coder-rmcp-client`).
- Elle n'expose pas de serveur MCP — `coder-mcp-server` est la crate
  serveur ; `coder-mcp` est uniquement le côté **client/agent**.
- Elle ne contient pas de logique de session ni de boucle d'agent
  (dans `coder-core`).

---

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-api` — `SharedAuthProvider` (provider d'auth Coder pour les
    serveurs apps sans bearer token env var).
  - `coder-async-utils` — `CancelErr`, `OrCancelExt` (annulation des futures
    de démarrage).
  - `coder-config` — `McpServerConfig`, `McpServerTransportConfig`,
    `OAuthCredentialsStoreMode`, `Constrained`.
  - `coder-exec-server` — `Environment`, `EnvironmentManager`,
    `ExecutorStdioServerLauncher`, `HttpClient`.
  - `coder-login` — `CoderAuth` (accès Coder backend, account/chatgpt user id).
  - `coder-model-provider` — `auth_provider_from_auth` (token Coder pour
    le serveur apps).
  - `coder-otel` — `global()` pour émettre des métriques de durée.
  - `coder-plugin` — `PluginCapabilitySummary` (attribution des tools aux plugins).
  - `coder-protocol` — types de protocole partagés (événements, approbations,
    MCP, modèles, `AskForApproval`…).
  - `coder-rmcp-client` — `RmcpClient`, launchers stdio, OAuth helpers.
  - `coder-utils-plugins` — `is_connector_id_allowed`, `sanitize_name`.
- **Dépendances externes notables** :
  - `rmcp` (features `base64`, `macros`, `schemars`, `server`) — modèles MCP
    (tools, resources, elicitation, capabilities, pagination).
  - `async-channel` — file de messages EQ (Sender vers le protocole).
  - `futures` — `BoxFuture`, `Shared`, `FutureExt` pour les futures de
    démarrage partagées.
  - `sha1` — hachage des identités de tools pour la déduplication.
  - `regex-lite` — validation du nom de serveur MCP.
  - `tokio-util` — `CancellationToken`.
  - `url` — parsing d'URL pour `McpServerOrigin`.
  - `serde`, `serde_json`, `thiserror`, `tracing`.
- **Crates dépendantes** :
  - `coder-app-server`, `coder-cli`, `coder-core`, `coder-tui`.

---

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade `pub use` ; déclare tous les sous-modules `pub(crate)`. |
| `connection_manager` | `pub(crate)` | `McpConnectionManager` : agrégation des clients RMCP, cycle de vie startup/shutdown, API publique tools/resources/call. |
| `rmcp_client` | `pub(crate)` | `AsyncManagedClient` + `ManagedClient` : démarrage individuel d'un client RMCP, listing des tools, timeouts, snapshots cache. |
| `mcp/mod` | `pub(crate)` | Configuration effective (`McpConfig`, `ToolPluginProvenance`), helpers de serveurs, snapshot de statut, sanitisation des noms, helpers Coder Apps URL. |
| `mcp/auth` | `pub(crate)` | Auth statuses OAuth, discovery, résolution des portées, `McpAuthStatusEntry`. |
| `server` | `pub(crate)` | `EffectiveMcpServer` (stratégie de lancement), `McpServerMetadata`, `McpServerOrigin`. |
| `tools` | `pub(crate)` | `ToolInfo`, `ToolFilter`, normalisation/déduplication des noms modèle, masquage des schémas pour file params. |
| `elicitation` | `pub(crate)` | `ElicitationRequestManager` : politique auto-accept/reject, envoi d'événements, résolution via oneshot. |
| `auth_elicitation` | `pub(crate)` | Parsing des échecs d'auth connecteur dans les résultats d'outils, construction des payloads `CoderAppsAuthElicitation`. |
| `coder_apps` | `pub(crate)` | Cache disque tools/server_info Coder Apps, normalisation callable name/namespace/title, filtrage connecteurs. |
| `runtime` | `pub(crate)` | `McpRuntimeContext`, `SandboxState`, résolution d'environnement par serveur, helper `emit_duration`. |
| `connection_manager_tests` | privé (`#[cfg(test)]`) | Tests du `McpConnectionManager`. |
| `mcp/mod_tests` | privé (`#[cfg(test)]`) | Tests des helpers de `mcp/mod`. |

---

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits)

**`connection_manager`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct McpConnectionManager` | pub | Agrège les `AsyncManagedClient` par nom de serveur. Possède le `ElicitationRequestManager`, les métadonnées de serveur, la `ToolPluginProvenance`, et le `CancellationToken` de startup. |

**`rmcp_client`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ManagedClient` | pub(crate) | Client démarré : `client: Arc<RmcpClient>`, `server_info`, `tools`, `tool_filter`, `tool_timeout`, `server_instructions`, `server_supports_sandbox_state_meta_capability`, `coder_apps_tools_cache_context`. |
| `struct AsyncManagedClient` | pub(crate) | Wrapper autour d'un `Shared<BoxFuture<ManagedClient>>` ; préserve le snapshot cache pendant le démarrage. Champs : `client` (future partagée), `cached_tool_info_snapshot`, `cached_server_info`, `startup_complete: Arc<AtomicBool>`, `tool_plugin_provenance`, `cancel_token`. |
| `enum StartupOutcomeError` | pub(crate) | `Cancelled` \| `Failed { error: String }` — clone-able (pas d'`anyhow::Error` direct). |
| `struct StartServerTaskParams` | privé | Paramètres internes de `start_server_task` (timeouts, filter, tx_event, elicitation, etc.). |

**`mcp/mod`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct McpConfig` | pub | Configuration MCP long-lived : URL apps, `coder_home`, `approval_policy`, `client_elicitation_capability`, `configured_mcp_servers`, `plugin_capability_summaries`, etc. (17 champs). |
| `struct ToolPluginProvenance` | pub | Attribution des tools MCP aux plugins : maps `connector_id → Vec<display_name>`, `server_name → Vec<display_name>`, `server_name → plugin_id`. |
| `struct McpServerStatusSnapshot` | pub | Snapshot complet : `server_infos`, `tools_by_server`, `resources`, `resource_templates`, `auth_statuses`, `server_names`. |
| `enum McpSnapshotDetail` | pub | `Full` (tools + resources) \| `ToolsAndAuthOnly`. |
| `struct McpPermissionPromptAutoApproveContext` | pub | `tool_approval_mode: Option<AppToolApproval>` — contexte pour décision d'auto-approbation. |

**`mcp/auth`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct McpAuthStatusEntry` | pub | `config: Option<McpServerConfig>`, `auth_status: McpAuthStatus`. |
| `struct McpOAuthLoginConfig` | pub | `url`, `http_headers`, `env_http_headers`, `discovered_scopes`. |
| `enum McpOAuthLoginSupport` | pub | `Supported(McpOAuthLoginConfig)` \| `Unsupported` \| `Unknown(anyhow::Error)`. |
| `enum McpOAuthScopesSource` | pub | `Explicit` \| `Configured` \| `Discovered` \| `Empty`. |
| `struct ResolvedMcpOAuthScopes` | pub | `scopes: Vec<String>`, `source: McpOAuthScopesSource`. |

**`server`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct EffectiveMcpServer` | pub | Serveur MCP après application des additions runtime. Contient un `McpServerLaunch`. |
| `enum McpServerLaunch` | pub(crate) | `Configured(Box<McpServerConfig>)` — stratégie de lancement. |
| `enum McpServerOrigin` | pub(crate) | `Stdio` \| `StreamableHttp(String)` — origine transport pour métriques. |
| `struct McpServerMetadata` | pub(crate) | `pollutes_memory`, `origin`, `supports_parallel_tool_calls` — métadonnées post-lancement. |

**`tools`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ToolInfo` | pub | Métadonnées d'un outil MCP : `server_name`, `callable_name`, `callable_namespace`, `namespace_description`, `tool: rmcp::model::Tool`, `connector_id`, `connector_name`, `plugin_display_names`, `supports_parallel_tool_calls`, `server_origin`. Sérialisable (cache disque). |
| `struct ToolFilter` | pub(crate) | `enabled: Option<HashSet<String>>`, `disabled: HashSet<String>`. |
| `struct CallableToolCandidate` | privé | Candidat intermédiaire pendant la normalisation des noms (namespace/name sanitisés, identités brutes). |

**`elicitation`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct ElicitationReviewRequest` | pub | `server_name`, `request_id`, `elicitation: CreateElicitationRequestParams` — passé au `ElicitationReviewer`. |
| `trait ElicitationReviewer` | pub | `review(&self, request) -> BoxFuture<Result<Option<ElicitationResponse>>>` — hook externe de revue. |
| `type ElicitationReviewerHandle` | pub | `Arc<dyn ElicitationReviewer>`. |
| `struct ElicitationRequestManager` | pub(crate) | `requests: Arc<Mutex<ResponderMap>>`, `approval_policy`, `permission_profile`, `auto_deny`, `reviewer`. Clonable (Arc internes). |
| `type ResponderMap` | privé | `HashMap<(String, RequestId), oneshot::Sender<ElicitationResponse>>`. |

**`auth_elicitation`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct CoderAppsConnectorAuthFailure` | pub | Échec d'auth connecteur : `connector_id`, `connector_name`, `install_url`, `auth_reason?`, `link_id?`, `error_code?`, `error_http_status_code?`, `error_action?`. |
| `struct CoderAppsAuthElicitation` | pub | Payload d'élicitation d'auth : `meta` (JSON), `message`, `url`, `elicitation_id`. |
| `struct CoderAppsAuthElicitationPlan` | pub | `auth_failure + elicitation` — plan complet à exécuter. |
| `struct CoderAppsConnectorAuthFailureMeta` | privé | Helper de sérialisation JSON du bloc meta `_coder_apps`. |

**`coder_apps`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct CoderAppsToolsCacheKey` | pub | Clé de cache scoped par utilisateur : `account_id?`, `chatgpt_user_id?`, `is_workspace_account`. |
| `struct CoderAppsToolsCacheContext` | pub(crate) | `coder_home + user_key` — contexte pour dériver les chemins de cache. |
| `enum CachedCodexAppsToolsLoad` | pub(crate) | `Hit(Vec<ToolInfo>)` \| `Missing` \| `Invalid`. |
| `struct CoderAppsToolsDiskCache` | privé | `schema_version: u8`, `tools: Vec<ToolInfo>` — format JSON sur disque. |
| `struct CoderAppsServerInfoDiskCache` | privé | `schema_version: u8`, `server_info: McpServerInfo`. |

**`runtime`**

| Symbole | Visibilité | Rôle |
|---------|-----------|------|
| `struct SandboxState` | pub | Payload sandbox envoyé dans `_meta` aux serveurs MCP capables : `permission_profile?`, `sandbox_policy`, `coder_linux_sandbox_exe?`, `sandbox_cwd`, `use_legacy_landlock`. |
| `struct McpRuntimeContext` | pub | Contexte runtime : `environment_manager: Arc<EnvironmentManager>`, `local_stdio_fallback_cwd`. |

---

### 4.2 Fonctions et méthodes

**`McpConnectionManager`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `new_uninitialized(approval_policy, permission_profile, prefix_mcp_tool_names) -> Self` | pub | Crée un manager vide (sans démarrer de clients). |
| `new_uninitialized_with_permission_profile(…) -> Self` | pub | Variante avec `PermissionProfile` directe (pas de `Constrained`). |
| `async new(mcp_servers, store_mode, auth_entries, approval_policy, submit_id, tx_event, initial_permission_profile, runtime_context, coder_home, coder_apps_tools_cache_key, host_owned_coder_apps_enabled, prefix_mcp_tool_names, client_elicitation_capability, tool_plugin_provenance, auth, elicitation_reviewer) -> (Self, CancellationToken)` | pub | Lance tous les serveurs en parallèle, émet les événements de startup, retourne le manager et le token d'annulation. |
| `begin_shutdown(&mut self) -> impl Future<Output=()>` | pub | Vide les clients et retourne une future qui les arrête. |
| `async shutdown(&mut self)` | pub | Arrête tous les clients. |
| `has_servers(&self) -> bool` | pub | Vrai si au moins un serveur est géré. |
| `server_origin(&self, server_name) -> Option<&str>` | pub | Origine transport du serveur (pour métriques). |
| `server_pollutes_memory(&self, server_name) -> bool` | pub | Vrai si le serveur peut polluer la mémoire de contexte. |
| `plugin_id_for_mcp_server_name(&self, server_name) -> Option<&str>` | pub | ID de plugin propriétaire du serveur. |
| `is_host_owned_coder_apps_server(&self, server_name) -> bool` | pub | Vrai pour le serveur `coder_apps` en mode host-owned. |
| `set_approval_policy(&self, policy)` | pub | Met à jour la politique d'approbation (lock sync). |
| `set_permission_profile(&self, profile)` | pub | Met à jour le `PermissionProfile` (lock sync). |
| `elicitations_auto_deny(&self) -> bool` | pub | Retourne le flag auto-deny actuel. |
| `set_elicitations_auto_deny(&self, auto_deny)` | pub | Active/désactive le rejet automatique des élicitations. |
| `async resolve_elicitation(server_name, id, response) -> Result<()>` | pub | Résout une élicitation en attente. |
| `async wait_for_server_ready(server_name, timeout) -> bool` | pub | Attend (avec timeout) que le serveur soit prêt. |
| `async required_startup_failures(required_servers) -> Vec<McpStartupFailure>` | pub | Retourne les échecs pour les serveurs marqués `required`. |
| `async list_all_tools(&self) -> Vec<ToolInfo>` | pub | Liste et normalise les tools de tous les serveurs. |
| `async list_available_server_infos(&self) -> HashMap<String, McpServerInfo>` | pub | Infos de présentation sans bloquer sur les serveurs en cours d'init. |
| `async hard_refresh_coder_apps_tools_cache(&self) -> Result<Vec<ToolInfo>>` | pub | Force un re-fetch des tools Coder Apps et met à jour le cache. |
| `async list_all_resources(&self) -> HashMap<String, Vec<Resource>>` | pub | Liste les ressources de tous les serveurs (pagination automatique). |
| `async list_all_resource_templates(&self) -> HashMap<String, Vec<ResourceTemplate>>` | pub | Liste les templates de ressources de tous les serveurs. |
| `async call_tool(server, tool, arguments, meta) -> Result<CallToolResult>` | pub | Route un appel d'outil vers le client approprié après vérification du filtre. |
| `async server_supports_sandbox_state_meta_capability(server) -> Result<bool>` | pub | Vérifie si le serveur supporte la capability `coder/sandbox-state-meta`. |
| `async list_resources(server, params) -> Result<ListResourcesResult>` | pub | Liste les ressources d'un serveur précis. |
| `async list_resource_templates(server, params) -> Result<ListResourceTemplatesResult>` | pub | Liste les templates de ressources d'un serveur précis. |
| `async read_resource(server, params) -> Result<ReadResourceResult>` | pub | Lit une ressource d'un serveur précis. |
| `async client_by_name(&self, name) -> Result<ManagedClient>` | privé | Résout le client par nom ou retourne une erreur. |
| `with_server_metadata(&self, tool) -> ToolInfo` | privé | Enrichit un `ToolInfo` avec les métadonnées du serveur (origin, parallel). |

**`AsyncManagedClient`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `new(server_name, server, store_mode, cancel_token, tx_event, elicitation_requests, coder_apps_tools_cache_context, tool_plugin_provenance, runtime_context, runtime_auth_provider, client_elicitation_capability) -> Self` | pub(crate) | Construit la future de démarrage partagée ; charge le cache si disponible et lance la tâche en arrière-plan. |
| `async client(&self) -> Result<ManagedClient, StartupOutcomeError>` | pub(crate) | Attend la résolution de la future de démarrage. |
| `async shutdown(&self)` | pub(crate) | Annule le token puis ferme le client RPC si prêt. |
| `async listed_tools(&self) -> Option<Vec<ToolInfo>>` | pub(crate) | Retourne les tools annotés (provenance plugin, schema file params). |
| `cached_tool_info_snapshot_while_initializing(&self) -> Option<Vec<ToolInfo>>` | privé | Retourne le snapshot cache uniquement si le démarrage n'est pas terminé. |

**`ManagedClient`**

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `listed_tools(&self) -> Vec<ToolInfo>` | privé | Retourne les tools depuis le cache in-process (avec métriques) ou depuis la liste startée. |

**`mcp/mod`** (fonctions libres)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `qualified_mcp_tool_name_prefix(server_name) -> String` | pub | Construit le préfixe `mcp__<server_name>__` (sanitisé). |
| `mcp_permission_prompt_is_auto_approved(approval_policy, permission_profile, context) -> bool` | pub | Décide si un prompt de permission MCP est auto-approuvé. |
| `with_coder_apps_mcp(servers, auth, config) -> HashMap<…>` | pub | Ajoute ou retire le serveur `coder_apps` dans la map selon l'état d'auth. |
| `host_owned_coder_apps_enabled(config, auth) -> bool` | pub | Vrai si apps activées ET auth Coder backend présente. |
| `configured_mcp_servers(config) -> HashMap<String, McpServerConfig>` | pub | Clone la map de serveurs configurés. |
| `effective_mcp_servers(config, auth) -> HashMap<String, EffectiveMcpServer>` | pub | Serveurs effectifs = configurés + `coder_apps` si applicable. |
| `effective_mcp_servers_from_configured(configured_servers, config, auth) -> HashMap<…>` | pub | Variante acceptant une map déjà construite. |
| `tool_plugin_provenance(config) -> ToolPluginProvenance` | pub | Construit la provenance depuis les `plugin_capability_summaries`. |
| `async read_mcp_resource(config, auth, runtime_context, server, uri) -> anyhow::Result<ReadResourceResult>` | pub | Ouvre une connexion éphémère au serveur et lit la ressource. |
| `async collect_mcp_server_status_snapshot_with_detail(config, auth, submit_id, runtime_context, detail) -> McpServerStatusSnapshot` | pub | Collecte un snapshot complet (tools + optionnellement ressources). |
| `sanitize_responses_api_tool_name(name) -> String` | pub(crate) | Remplace les caractères invalides par `_`; retourne `"_"` si résultat vide. |
| `coder_apps_mcp_url(config) -> String` | pub(crate) | Calcule l'URL du serveur Coder Apps depuis la config. |
| `coder_apps_mcp_bearer_token_env_var() -> Option<String>` | privé | Retourne `AILIANCE_CODER_CONNECTORS_TOKEN` si non vide. |
| `normalize_coder_apps_base_url(base_url) -> String` | privé | Ajoute `/backend-api` pour les URLs chatgpt.com/chat.openai.com. |
| `coder_apps_mcp_url_for_base_url(base_url, override) -> String` | privé | Construit l'URL finale avec chemin `wham/apps` ou `apps` selon le format. |
| `coder_apps_mcp_server_config(config) -> McpServerConfig` | privé | Crée la `McpServerConfig` pour `coder_apps`. |
| `protocol_tool_from_rmcp_tool(name, tool) -> Option<Tool>` | privé | Convertit un `rmcp::model::Tool` en `coder_protocol::mcp::Tool`. |
| `auth_statuses_from_entries(entries) -> HashMap<…>` | privé | Extrait les `McpAuthStatus` des entrées. |
| `convert_mcp_resources(resources) -> HashMap<…>` | privé | Convertit les ressources rmcp en types protocole. |
| `convert_mcp_resource_templates(templates) -> HashMap<…>` | privé | Idem pour les templates. |
| `collect_mcp_server_status_snapshot_from_manager(…) -> McpServerStatusSnapshot` | privé (async) | Implémentation interne du snapshot. |

**`mcp/auth`** (fonctions libres)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `async oauth_login_support(transport) -> McpOAuthLoginSupport` | pub | Découverte OAuth sur transport StreamableHttp (retourne `Unsupported` pour stdio ou bearer token env var). |
| `async discover_supported_scopes(transport) -> Option<Vec<String>>` | pub | Scopes supportées découvertes ou `None`. |
| `resolve_oauth_scopes(explicit, configured, discovered) -> ResolvedMcpOAuthScopes` | pub | Résout les scopes OAuth par priorité : explicit > configured > discovered > empty. |
| `should_retry_without_scopes(scopes, error) -> bool` | pub | Vrai si les scopes viennent de la découverte et que l'erreur est un `OAuthProviderError`. |
| `async compute_auth_statuses(servers, store_mode, auth) -> HashMap<String, McpAuthStatusEntry>` | pub | Calcule le statut d'auth de chaque serveur en parallèle (`join_all`). |
| `async compute_auth_status(server_name, config, store_mode, has_runtime_auth) -> Result<McpAuthStatus>` | privé | Statut pour un serveur : `BearerToken`, `Unsupported`, ou délégation à `determine_streamable_http_auth_status`. |

**`server`** (méthodes `EffectiveMcpServer`)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `configured(config: McpServerConfig) -> Self` | pub | Constructeur standard. |
| `configured_config(&self) -> Option<&McpServerConfig>` | pub | Accès à la config (toujours `Some` actuellement). |
| `enabled(&self) -> bool` | pub | Délègue à `config.enabled`. |
| `required(&self) -> bool` | pub | Délègue à `config.required`. |
| `launch(&self) -> &McpServerLaunch` | pub(crate) | Accès à la stratégie de lancement. |

**`tools`** (fonctions libres)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `declared_openai_file_input_param_names(meta) -> Vec<String>` | pub | Extrait les noms de paramètres fichier depuis `meta["openai/fileParams"]`. |
| `ToolInfo::canonical_tool_name(&self) -> ToolName` | pub | Construit un `ToolName` namespaced depuis `callable_namespace`/`callable_name`. |
| `ToolFilter::from_config(cfg) -> Self` | pub(crate) | Construit le filtre depuis `enabled_tools`/`disabled_tools` de la config. |
| `ToolFilter::allows(&self, tool_name) -> bool` | pub(crate) | Vrai si l'outil est dans la liste activée (ou pas de liste) et pas désactivé. |
| `tool_with_model_visible_input_schema(tool) -> Tool` | pub(crate) | Clone le tool en masquant les paramètres fichier dans le schéma d'entrée. |
| `filter_tools(tools, filter) -> Vec<ToolInfo>` | pub(crate) | Filtre une liste de `ToolInfo` via un `ToolFilter`. |
| `normalize_tools_for_model_with_prefix(tools, prefix) -> Vec<ToolInfo>` | pub(crate) | Normalisation complète : sanitise, déduplique (hash SHA-1), tronque à 64 chars, tri stable. |
| `callable_namespace_with_prefix(namespace, prefix) -> String` | privé | Ajoute le préfixe `mcp__` si `prefix_mcp_tool_names` actif. |
| `mask_input_schema_for_file_path_params(schema, file_params)` | privé | Remplace les propriétés fichier dans le JSON schema. |
| `mask_input_property_schema(schema)` | privé | Remplace un schéma de propriété par `{type: string, description: "...file path..."}`. |
| `sha1_hex(s) -> String` | privé | SHA-1 hexadécimal d'une chaîne. |
| `callable_name_hash_suffix(raw_identity) -> String` | privé | Suffixe `_<12 chars SHA-1>`. |
| `append_hash_suffix(value, raw_identity) -> String` | privé | Concatène value + suffix. |
| `append_namespace_hash_suffix(namespace, raw_identity) -> String` | privé | Insère le hash avant le délimiteur final `__` si présent. |
| `truncate_name(value, max_len) -> String` | privé | Tronque à max_len caractères Unicode. |
| `fit_callable_parts_with_hash(namespace, tool_name, raw_identity, reserved_len) -> (String, String)` | privé | Ajuste namespace + tool_name pour tenir dans 64 chars avec un hash. |
| `unique_callable_parts(namespace, tool_name, raw_identity, used_names, reserved_len) -> (String, String)` | privé | Garantit l'unicité dans `used_names` en itérant sur des hash d'identité. |

**`elicitation`** (fonctions/méthodes)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `ElicitationRequestManager::new(approval_policy, permission_profile, reviewer) -> Self` | pub(crate) | Constructeur. |
| `ElicitationRequestManager::auto_deny(&self) -> bool` | pub(crate) | Lit le flag auto-deny. |
| `ElicitationRequestManager::set_auto_deny(&self, bool)` | pub(crate) | Met à jour le flag. |
| `ElicitationRequestManager::async resolve(server_name, id, response) -> Result<()>` | pub(crate) | Envoie la réponse dans le oneshot correspondant. |
| `ElicitationRequestManager::make_sender(server_name, tx_event) -> SendElicitation` | pub(crate) | Crée la closure `SendElicitation` injectée dans le client RMCP. |
| `elicitation_is_rejected_by_policy(approval_policy) -> bool` | pub(crate) | Vrai si la politique interdit les élicitations (`Never` ou `Granular` sans `mcp_elicitations`). |
| `can_auto_accept_elicitation(elicitation) -> bool` | privé | Vrai pour les `FormElicitationParams` sans propriétés de schéma (confirmations simples). |

**`auth_elicitation`** (fonctions libres)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `connector_auth_failure_from_tool_result(result, connector_id, connector_name, install_url) -> Option<CoderAppsConnectorAuthFailure>` | pub | Parse un `CallToolResult` pour extraire un échec d'auth connecteur. |
| `build_auth_elicitation_plan(call_id, result, connector_id, connector_name, install_url) -> Option<CoderAppsAuthElicitationPlan>` | pub | Combine parsing + construction du payload. |
| `build_auth_elicitation(call_id, auth_failure) -> CoderAppsAuthElicitation` | pub | Construit le payload d'élicitation URL avec meta JSON. |
| `auth_elicitation_completed_result(auth_failure, meta) -> CallToolResult` | pub | Crée un `CallToolResult` signalant que l'auth a été acceptée (demande retry). |
| `auth_elicitation_id(call_id) -> String` | pub | Retourne `"coder_apps_auth_{call_id}"`. |
| `string_auth_failure_field(map, key) -> Option<String>` | privé | Extrait un champ String non vide d'un objet JSON. |
| `auth_elicitation_message(auth_failure) -> String` | privé | Message i18n basé sur `auth_reason`. |

**`coder_apps`** (fonctions libres)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `coder_apps_tools_cache_key(auth) -> CoderAppsToolsCacheKey` | pub | Construit la clé depuis le `CoderAuth`. |
| `normalize_coder_apps_tool_title(server_name, connector_name, value) -> String` | pub(crate) | Supprime le préfixe `<connector_name>_` du titre. |
| `normalize_coder_apps_callable_name(server_name, tool_name, connector_id, connector_name) -> String` | pub(crate) | Supprime le préfixe connecteur du nom d'outil. |
| `normalize_coder_apps_callable_namespace(server_name, connector_name) -> String` | pub(crate) | `coder_apps__<connector>` si Coder Apps, sinon `server_name`. |
| `write_cached_coder_apps_tools_if_needed(server_name, cache_context, server_info, tools)` | pub(crate) | Écrit les caches tools + server_info si serveur = `coder_apps`. |
| `load_startup_cached_coder_apps_tools_snapshot(server_name, cache_context) -> Option<Vec<ToolInfo>>` | pub(crate) | Charge le snapshot cache au démarrage. |
| `load_startup_cached_coder_apps_server_info(server_name, cache_context) -> Option<McpServerInfo>` | pub(crate) | Charge le server_info en cache au démarrage. |
| `load_cached_coder_apps_tools(cache_context) -> CachedCodexAppsToolsLoad` | pub(crate) | Lecture + désérialisation + vérification schema_version. |
| `write_cached_coder_apps_tools(cache_context, tools)` | pub(crate) | Écriture JSON (pretty) des tools sur disque. |
| `load_cached_coder_apps_server_info(cache_context) -> Option<McpServerInfo>` | pub(crate) | Lecture + désérialisation du server_info. |
| `filter_disallowed_coder_apps_tools(tools) -> Vec<ToolInfo>` | pub(crate) | Filtre les outils dont le `connector_id` n'est pas dans la allow-list. |
| `write_cached_coder_apps_server_info(cache_context, server_info) -> anyhow::Result<()>` | privé | Écriture JSON du server_info. |
| `sha1_hex(s) -> String` | privé | SHA-1 pour le chemin de cache par utilisateur. |

**`runtime`** (méthodes/fonctions libres)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `McpRuntimeContext::new(environment_manager, local_stdio_fallback_cwd) -> Self` | pub | Constructeur. |
| `McpRuntimeContext::resolve_server_environment(server_name, config) -> Result<Option<Arc<Environment>>, String>` | pub(crate) | Résout l'environnement d'exécution (local stdio exige un env local ; HTTP local OK sans env ; remote exige un `environment_id` connu). |
| `McpRuntimeContext::local_stdio_fallback_cwd(&self) -> PathBuf` | pub(crate) | Accès au cwd de fallback. |
| `emit_duration(metric, duration, tags)` | pub(crate) | Enregistre une durée via `coder_otel::global()` (no-op si absent). |
| `ensure_remote_stdio_cwd(server_name, config) -> Result<(), String>` | privé | Valide que le cwd d'un serveur stdio distant est absolu. |

**`rmcp_client`** (fonctions libres)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `async list_tools_for_client_uncached(server_name, client, timeout, server_instructions) -> Result<Vec<ToolInfo>>` | pub(crate) | Appelle `list_tools_with_connector_ids`, sanitise les métadonnées connecteur, normalise les noms Coder Apps, filtre les outils non-autorisés. |
| `async start_server_task(server_name, client, params) -> Result<ManagedClient, StartupOutcomeError>` | privé | Initialise le serveur (capabilities + tools list), construit le `ManagedClient`. |
| `async make_rmcp_client(server_name, server, store_mode, runtime_context, runtime_auth_provider) -> Result<RmcpClient, StartupOutcomeError>` | privé | Construit le `RmcpClient` stdio ou HTTP selon le transport. |
| `sanitize_tool_connector_metadata(server_name, tool, connector_id, connector_name, connector_description) -> (…)` | privé | Préserve les métadonnées connecteur pour `coder_apps`, les supprime pour les autres. |
| `strip_untrusted_connector_meta(tool)` | privé | Supprime les clés `connector_*` non fiables du meta rmcp. |
| `is_untrusted_connector_meta_key(key) -> bool` | privé | Vrai pour les 5 clés dans `UNTRUSTED_CONNECTOR_META_KEYS`. |
| `resolve_bearer_token(server_name, bearer_token_env_var) -> Result<Option<String>>` | privé | Lit la variable d'env du bearer token (erreur si vide ou absente). |
| `validate_mcp_server_name(server_name) -> Result<()>` | privé | Valide `^[a-zA-Z0-9_-]+$`. |

---

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `MCP_SANDBOX_STATE_META_CAPABILITY` | pub `const &str` | `rmcp_client` | `"coder/sandbox-state-meta"` — capability expérimentale. |
| `MCP_TOOLS_LIST_DURATION_METRIC` | pub(crate) `const &str` | `rmcp_client` | `"coder.mcp.tools.list.duration_ms"` |
| `MCP_TOOLS_FETCH_UNCACHED_DURATION_METRIC` | pub(crate) `const &str` | `rmcp_client` | `"coder.mcp.tools.fetch_uncached.duration_ms"` |
| `DEFAULT_STARTUP_TIMEOUT` | pub(crate) `const Duration` | `rmcp_client` | `30s` |
| `DEFAULT_TOOL_TIMEOUT` | pub(crate) `const Duration` | `rmcp_client` | `120s` |
| `UNTRUSTED_CONNECTOR_META_KEYS` | privé `const &[&str]` | `rmcp_client` | `["connector_id", "connector_name", "connector_display_name", "connector_description", "connectorDescription"]` |
| `AILIANCE_CODER_APPS_MCP_SERVER_NAME` | pub `const &str` | `mcp/mod` | `"coder_apps"` |
| `MCP_TOOL_NAME_PREFIX` | privé `const &str` | `mcp/mod` | `"mcp"` |
| `MCP_TOOL_NAME_DELIMITER` | privé `const &str` | `mcp/mod` (et `tools`) | `"__"` |
| `AILIANCE_CODER_CONNECTORS_TOKEN_ENV_VAR` | privé `const &str` | `mcp/mod` | `"AILIANCE_CODER_CONNECTORS_TOKEN"` |
| `MCP_UI_META_KEY` | privé `const &str` | `connection_manager` | `"ui"` |
| `MCP_UI_VISIBILITY_META_KEY` | privé `const &str` | `connection_manager` | `"visibility"` |
| `MCP_UI_MODEL_VISIBILITY` | privé `const &str` | `connection_manager` | `"model"` |
| `MCP_TOOLS_CACHE_WRITE_DURATION_METRIC` | pub(crate) `const &str` | `tools` | `"coder.mcp.tools.cache_write.duration_ms"` |
| `LEGACY_MCP_TOOL_NAME_PREFIX` | privé `const &str` | `tools` | `"mcp__"` |
| `MAX_TOOL_NAME_LENGTH` | privé `const usize` | `tools` | `64` |
| `CALLABLE_NAME_HASH_LEN` | privé `const usize` | `tools` | `12` |
| `META_OPENAI_FILE_PARAMS` | privé `const &str` | `tools` | `"openai/fileParams"` |
| `MCP_TOOL_AILIANCE_CODER_APPS_META_KEY` | pub `const &str` | `auth_elicitation` | `"_coder_apps"` |
| `CONNECTOR_AUTH_FAILURE_META_KEY` | pub `const &str` | `auth_elicitation` | `"connector_auth_failure"` |
| `CONNECTOR_AUTH_FAILURE_IS_AUTH_FAILURE_KEY` | pub `const &str` | `auth_elicitation` | `"is_auth_failure"` |
| `CONNECTOR_AUTH_FAILURE_AUTH_REASON_KEY` | pub `const &str` | `auth_elicitation` | `"auth_reason"` |
| `CONNECTOR_AUTH_FAILURE_CONNECTOR_ID_KEY` | pub `const &str` | `auth_elicitation` | `"connector_id"` |
| `CONNECTOR_AUTH_FAILURE_LINK_ID_KEY` | pub `const &str` | `auth_elicitation` | `"link_id"` |
| `CONNECTOR_AUTH_FAILURE_ERROR_CODE_KEY` | pub `const &str` | `auth_elicitation` | `"error_code"` |
| `CONNECTOR_AUTH_FAILURE_ERROR_HTTP_STATUS_CODE_KEY` | pub `const &str` | `auth_elicitation` | `"error_http_status_code"` |
| `CONNECTOR_AUTH_FAILURE_ERROR_ACTION_KEY` | pub `const &str` | `auth_elicitation` | `"error_action"` |
| `AILIANCE_CODER_APPS_TOOLS_CACHE_DIR` | privé `const &str` | `coder_apps` | `"cache/coder_apps_tools"` |
| `AILIANCE_CODER_APPS_TOOLS_CACHE_SCHEMA_VERSION` | pub(crate) `const u8` | `coder_apps` | `3` |
| `AILIANCE_CODER_APPS_SERVER_INFO_CACHE_DIR` | privé `const &str` | `coder_apps` | `"cache/coder_apps_server_info"` |
| `AILIANCE_CODER_APPS_SERVER_INFO_CACHE_SCHEMA_VERSION` | privé `const u8` | `coder_apps` | `1` |

---

### 4.4 API publique exportée (`pub use` depuis `lib.rs`)

| Réexport | Source |
|----------|--------|
| `McpConnectionManager` | `connection_manager` |
| `tool_is_model_visible` | `connection_manager` |
| `ElicitationReviewRequest` | `elicitation` |
| `ElicitationReviewer` | `elicitation` |
| `ElicitationReviewerHandle` | `elicitation` |
| `MCP_SANDBOX_STATE_META_CAPABILITY` | `rmcp_client` |
| `McpRuntimeContext` | `runtime` |
| `SandboxState` | `runtime` |
| `ToolInfo` | `tools` |
| `AILIANCE_CODER_APPS_MCP_SERVER_NAME` | `mcp` |
| `McpConfig` | `mcp` |
| `ToolPluginProvenance` | `mcp` |
| `EffectiveMcpServer` | `server` |
| `CoderAppsAuthElicitation` | `auth_elicitation` |
| `CoderAppsAuthElicitationPlan` | `auth_elicitation` |
| `CoderAppsConnectorAuthFailure` | `auth_elicitation` |
| `MCP_TOOL_AILIANCE_CODER_APPS_META_KEY` | `auth_elicitation` |
| `auth_elicitation_completed_result` | `auth_elicitation` |
| `auth_elicitation_id` | `auth_elicitation` |
| `build_auth_elicitation` | `auth_elicitation` |
| `build_auth_elicitation_plan` | `auth_elicitation` |
| `connector_auth_failure_from_tool_result` | `auth_elicitation` |
| `CoderAppsToolsCacheKey` | `coder_apps` |
| `coder_apps_tools_cache_key` | `coder_apps` |
| `configured_mcp_servers` | `mcp` |
| `effective_mcp_servers` | `mcp` |
| `effective_mcp_servers_from_configured` | `mcp` |
| `host_owned_coder_apps_enabled` | `mcp` |
| `tool_plugin_provenance` | `mcp` |
| `with_coder_apps_mcp` | `mcp` |
| `McpServerStatusSnapshot` | `mcp` |
| `McpSnapshotDetail` | `mcp` |
| `collect_mcp_server_status_snapshot_with_detail` | `mcp` |
| `read_mcp_resource` | `mcp` |
| `McpAuthStatusEntry` | `mcp` |
| `McpOAuthLoginConfig` | `mcp` |
| `McpOAuthLoginSupport` | `mcp` |
| `McpOAuthScopesSource` | `mcp` |
| `ResolvedMcpOAuthScopes` | `mcp` |
| `compute_auth_statuses` | `mcp` |
| `discover_supported_scopes` | `mcp` |
| `oauth_login_support` | `mcp` |
| `resolve_oauth_scopes` | `mcp` |
| `should_retry_without_scopes` | `mcp` |
| `McpPermissionPromptAutoApproveContext` | `mcp` |
| `mcp_permission_prompt_is_auto_approved` | `mcp` |
| `qualified_mcp_tool_name_prefix` | `mcp` |
| `declared_openai_file_input_param_names` | `tools` |

---

## 5. Diagramme d'architecture (modules et relations)

```mermaid
graph TD
    subgraph crate["crate coder_mcp"]
        LIB["lib.rs\n(facade pub use)"]

        subgraph orchestration["Orchestration"]
            CM["connection_manager\nMcpConnectionManager\ntool_is_model_visible"]
            RC["rmcp_client\nAsyncManagedClient\nManagedClient\nStartupOutcomeError"]
        end

        subgraph config["Configuration et serveurs"]
            MCP["mcp/mod\nMcpConfig · ToolPluginProvenance\nMcpServerStatusSnapshot\neffective_mcp_servers\ncollect_snapshot\nread_mcp_resource"]
            AUTH["mcp/auth\nMcpAuthStatusEntry\ncompute_auth_statuses\nresolve_oauth_scopes"]
            SRV["server\nEffectiveMcpServer\nMcpServerMetadata\nMcpServerOrigin"]
        end

        subgraph tools_mod["Outils"]
            TOOLS["tools\nToolInfo · ToolFilter\nnormalize_tools_for_model\ntool_with_model_visible_input_schema"]
        end

        subgraph elicit["Elicitation"]
            ELIC["elicitation\nElicitationRequestManager\nElicitationReviewer\nelicitation_is_rejected_by_policy"]
            AEIC["auth_elicitation\nCoderAppsConnectorAuthFailure\nbuild_auth_elicitation_plan"]
        end

        subgraph apps["Coder Apps"]
            CA["coder_apps\nCoderAppsToolsCacheKey\nnormalize_callable_name\nload/write cache disque"]
        end

        subgraph runtime_mod["Runtime"]
            RT["runtime\nMcpRuntimeContext\nSandboxState\nemit_duration"]
        end
    end

    LIB --> CM & MCP & AUTH & SRV & TOOLS & ELIC & AEIC & CA & RT & RC

    CM -->|"cree et gere"| RC
    CM -->|"utilise"| TOOLS
    CM -->|"utilise"| ELIC
    CM -->|"utilise"| CA
    CM -->|"lit metadata"| SRV

    RC -->|"normalise noms"| CA
    RC -->|"filtre tools"| TOOLS
    RC -->|"injecte SendElicitation"| ELIC
    RC -->|"resout env"| RT

    MCP -->|"construit"| CM
    MCP -->|"calcule statuts"| AUTH
    MCP -->|"cree config"| SRV
    MCP -->|"cle cache"| CA

    crate -.->|"rmcp models"| RMCP["rmcp (extern)"]
    crate -.->|"RmcpClient"| RRC["coder-rmcp-client"]
    crate -.->|"protocole EQ"| PROTO["coder-protocol"]
    crate -.->|"config serveurs"| CONF["coder-config"]
    crate -.->|"environnements"| EXEC["coder-exec-server"]
```

---

## 6. Diagramme de flux (démarrage d'un serveur MCP)

```mermaid
flowchart TD
    A["McpConnectionManager::new()"] -->|"pour chaque serveur active"| B["emit McpStartupUpdate\nstatus=Starting"]
    B --> C["AsyncManagedClient::new()"]
    C --> D{"Cache disque\ndisponible ?"}
    D -->|"oui"| E["cached_tool_info_snapshot\ncached_server_info\n→ UI reponse immediate"]
    D -->|"non"| F["Pas de snapshot cache"]
    E --> G["tokio::spawn startup_task\nen arriere-plan"]
    F --> G

    G --> H["validate_mcp_server_name"]
    H --> I["make_rmcp_client\n(stdio ou HTTP)"]
    I --> J["start_server_task\nRmcpClient::initialize\n(envoie SendElicitation)"]
    J --> K["list_tools_for_client_uncached\n→ normalisation noms Coder Apps\n→ strip untrusted meta"]
    K --> L["write_cached_coder_apps_tools_if_needed"]
    L --> M["filter_tools via ToolFilter"]
    M --> N["ManagedClient construit\nstartup_complete = true"]

    N --> O{"Startup OK ?"}
    O -->|"oui"| P["emit McpStartupUpdate\nstatus=Ready"]
    O -->|"echec"| Q["emit McpStartupUpdate\nstatus=Failed\nmcp_init_error_display"]
    O -->|"annule"| R["emit McpStartupUpdate\nstatus=Cancelled"]

    P & Q & R --> S["join_set attend tous\nles serveurs"]
    S --> T["emit McpStartupComplete\n(ready / failed / cancelled lists)"]
```

---

## 7. Diagramme de séquence (appel d'outil avec élicitation)

```mermaid
sequenceDiagram
    participant Core as "coder-core (agent)"
    participant Mgr as "McpConnectionManager"
    participant RC as "AsyncManagedClient"
    participant Rmcp as "RmcpClient"
    participant Elic as "ElicitationRequestManager"
    participant Client as "Client (EQ)"

    Core->>Mgr: call_tool(server, tool, args, meta)
    Mgr->>Mgr: client_by_name(server)
    Mgr->>RC: client().await
    RC-->>Mgr: ManagedClient

    Mgr->>Mgr: tool_filter.allows(tool) ?
    alt "outil desactive"
        Mgr-->>Core: Err("tool disabled")
    end

    Mgr->>Rmcp: call_tool(tool, args, meta, timeout)

    Note over Rmcp: Le serveur MCP envoie\nune requete d'elicitation

    Rmcp->>Elic: SendElicitation(id, params)
    Elic->>Elic: auto_deny ? → Decline immediate
    Elic->>Elic: mcp_permission_prompt_is_auto_approved ?
    alt "auto-approuve (sans schema)"
        Elic-->>Rmcp: ElicitationResponse Accept
    else "rejete par politique (Never)"
        Elic-->>Rmcp: ElicitationResponse Decline
    else "reviewer externe"
        Elic->>Core: ElicitationReviewer::review(request)
        Core-->>Elic: Option(ElicitationResponse)
    else "transmis au client"
        Elic->>Client: Event ElicitationRequest
        Client-->>Elic: Op ResolveElicitation via resolve()
        Elic-->>Rmcp: ElicitationResponse
    end

    Rmcp-->>Mgr: rmcp::model::CallToolResult
    Mgr->>Mgr: convertit en coder_protocol::mcp::CallToolResult
    Mgr-->>Core: Ok(CallToolResult)
```

---

## 8. Points d'attention

- **`AsyncManagedClient` utilise une `Shared<BoxFuture>`** : la future de
  démarrage est partagée entre le `JoinSet` de startup et les appels ultérieurs
  à `client().await`. Si le cache disque est disponible, la tâche est également
  lancée en arrière-plan immédiatement pour pré-chauffer le client sans bloquer
  l'interface.

- **Deux chemins de noms de tools coexistent** : `callable_name` /
  `callable_namespace` sur `ToolInfo` (noms modèle sanitisés + dédupliqués) vs
  `tool.name` (nom brut renvoyé au serveur MCP pour le routage). La séparation
  est critique : ne jamais envoyer `callable_name` dans un `call_tool`.

- **Normalisation des noms à 64 chars maximum** : la contrainte vient de
  l'API Responses OpenAI. En cas de collision de namespace (deux serveurs avec
  le même nom sanitisé), un suffixe SHA-1 de 12 chars est inséré avant le
  délimiteur `__`. En cas de collision de tool name, le suffixe est ajouté après
  le nom tronqué. La boucle de déduplication est théoriquement infinie mais
  converge en pratique via l'incrément du salt.

- **`tool_is_model_visible`** : respect de la spécification MCP Apps Extension
  (`ui.visibility` doit contenir `"model"` pour être visible). Les tools sans
  metadata restent visibles — comportement inclusif par défaut.

- **Métadonnées connecteur non fiables** : pour tout serveur MCP qui n'est pas
  `coder_apps`, les clés `connector_id`, `connector_name`, `connector_display_name`,
  `connector_description`, `connectorDescription` sont supprimées du `meta` des
  tools pour éviter l'usurpation d'identité de connecteur.

- **Cache Coder Apps scoped par utilisateur** : le chemin de cache est
  `coder_home/cache/coder_apps_tools/<SHA1(user_key_json)>.json`. Le
  `schema_version` (actuellement `3`) invalide les caches d'une version
  précédente sans nettoyage actif. Les caches orphelins ne sont jamais supprimés.

- **`SandboxState`** est sérialisé en JSON et injecté dans le `_meta` des
  appels d'outils pour les serveurs qui annoncent la capability
  `coder/sandbox-state-meta`. C'est le mécanisme permettant aux serveurs MCP
  de connaître la politique sandbox courante sans couplage direct avec
  `coder-core`.

- **Protocol version fixée** : `ProtocolVersion::V_2025_06_18` est envoyée
  lors du `InitializeRequestParams`. À mettre à jour lors de migrations MCP.

- **Gestion d'erreur de démarrage GitHub MCP** : `mcp_init_error_display`
  contient une heuristique spécifique à `api.githubcopilot.com/mcp/` pour
  orienter l'utilisateur vers la configuration d'un PAT.

- **`Drop` de `McpConnectionManager`** annule le token de startup : les
  clients dont la future de démarrage est encore en cours sont avortés
  proprement, même en cas de panique du code appelant.

- **`elicitation_is_rejected_by_policy`** traite `AskForApproval::Never`
  comme un rejet automatique des élicitations, mais
  `mcp_permission_prompt_is_auto_approved` avec `Never` et accès disque total
  produit un _accept_ automatique — la combinaison exacte de conditions qui
  mène à l'auto-accept vs auto-reject mérite attention lors de changements de
  politique.
