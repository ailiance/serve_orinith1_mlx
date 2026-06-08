# Spécification du protocole d'échange `ailiance-coder` ↔ `ailiance-gateway`

> **Type : spécification (prescriptive) pilotée par le client.**
> Ce document décrit **le contrat que la gateway doit honorer** pour servir
> l'agent `ailiance-coder`, **déduit uniquement de ce que le client émet et attend
> réellement** dans le code (crate `coder-api` + `coder-core`). Aucun appel n'a été
> inventé : chaque endpoint, en-tête, champ de payload et événement SSE listé ici
> est tracé jusqu'à une ligne de code (`fichier:ligne`).
>
> Documents complémentaires :
> - [gateway-ailiance-api.md](gateway-ailiance-api.md) — **descriptif** : état observé
>   de la gateway en production (Chat Completions seulement, `/responses` → 404,
>   système d'alias, en-têtes `x-ailiance-*`).
> - [gateway-models-metadata-spec.md](gateway-models-metadata-spec.md) — contrat de
>   `GET /models` (métadonnées de capacité enrichies).
> - [coder-client.md](coder-client.md), [coder-model-provider-info.md](coder-model-provider-info.md) — crates d'intégration.
>
> Les mots-clés **DOIT / NE DOIT PAS / DEVRAIT / PEUT** sont au sens RFC 2119.
> Sections **« à compléter »** : à raccorder avec l'existant de la gateway.

---

## 0. Constat de départ : un décalage de protocole assumé

Le client parle **exclusivement l'API Responses** d'OpenAI, sur l'endpoint
`/responses` :

- L'enum [`WireApi`](../../coder-rs/model-provider-info/src/lib.rs#L53) ne contient
  **plus** que la variante `Responses` ; `wire_api = "chat"` échoue au chargement de
  la config (le fork a retiré le wire Chat).
- L'endpoint est codé en dur :
  `RESPONSES_ENDPOINT = "/responses"`
  ([client.rs:147](../../coder-rs/core/src/client.rs#L147)).

Or la gateway, telle qu'observée, **ne parle que Chat Completions**
(`/responses` → 404, cf. [gateway-ailiance-api.md](gateway-ailiance-api.md#endpoints)).

**Conséquence pour cette spécification** : le serveur cible **DOIT exposer une API
Responses** conforme au présent contrat. La voie recommandée (cf. §7) est un
**adaptateur Responses → Chat Completions** côté gateway, qui réutilise le pipeline
d'alias/LoRA existant sans toucher au client.

---

## 1. Inventaire des appels du client

Tous les chemins sont **relatifs à `base_url`** du provider (`base_url` =
`https://gateway.ailiance.fr/v1` pour le provider `ailiance`). La composition d'URL
se fait via
[`url_for_path`](../../coder-rs/coder-api/src/provider.rs#L53) :
`base_url` (sans `/` final) + `/` + chemin (sans `/` initial), puis `query_params`
éventuels en `?k=v`.

| # | Méthode | Chemin | Transport | Rôle | Statut | Source |
|---|---|---|---|---|---|---|
| 1 | `POST` | `/responses` | **SSE** (`text/event-stream`) | Turn d'inférence (le cœur) | **REQUIS** | [responses.rs](../../coder-rs/coder-api/src/endpoint/responses.rs), [client.rs:147](../../coder-rs/core/src/client.rs#L147) |
| 2 | `POST` | `/responses/compact` | unaire (JSON) | Compaction d'historique | Optionnel (feature compaction) | [compact.rs](../../coder-rs/coder-api/src/endpoint/compact.rs#L33), [client.rs:148](../../coder-rs/core/src/client.rs#L148) |
| 3 | `GET` | `/models?client_version=X.Y.Z` | unaire (JSON) | Catalogue + métadonnées de modèles | Optionnel (conditionné, cf. §5) | [models.rs:31-53](../../coder-rs/coder-api/src/endpoint/models.rs#L31-L53) |

> **Endpoints présents dans le client mais hors périmètre de la gateway**
> (réservés au backend ChatGPT/coder, jamais appelés par un provider à simple clé
> statique) : `images`, `memories` (summarize), `search`, `realtime` (call +
> websocket), et le transport **Responses-over-WebSocket**. Voir §6.

Le client **n'émet aucun autre appel** vers `base_url`. En particulier : pas de
`/chat/completions`, pas de `/completions`, pas d'`/embeddings`.

---

## 2. Conventions de transport communes

### 2.1 Authentification

- Le client pose `Authorization: Bearer <token>` via l'`AuthProvider`
  ([auth.rs:35](../../coder-rs/coder-api/src/auth.rs#L35)). Le token provient de la
  variable d'environnement `env_key` du provider — ici **`AILIANCE_CODER_API_KEY`**.
- La gateway **PEUT** ignorer ce jeton (état actuel : aucune auth, cf.
  [gateway-ailiance-api.md](gateway-ailiance-api.md#authentification)). Si une auth
  est ajoutée, elle **DOIT** accepter le schéma `Bearer`.

### 2.2 En-têtes de requête communs

| En-tête | Valeur | Quand | Source |
|---|---|---|---|
| `Authorization` | `Bearer <AILIANCE_CODER_API_KEY>` | si clé résolue | auth provider |
| `Accept` | `text/event-stream` | sur `/responses` | [responses.rs:139](../../coder-rs/coder-api/src/endpoint/responses.rs#L139) |
| `Content-Type` | `application/json` | corps JSON | transport |
| `session-id` | UUID de session | toujours | [headers.rs:5-14](../../coder-rs/coder-api/src/requests/headers.rs#L5-L14) |
| `thread-id` | id du thread courant | si présent | idem |
| `x-client-request-id` | = `thread-id` | si présent | [responses.rs:92](../../coder-rs/coder-api/src/endpoint/responses.rs#L92) |
| `x-openai-subagent` | `review` / `compact` / `memory_consolidation` / `collab_spawn` / … | turns d'agents secondaires | [headers.rs:16](../../coder-rs/coder-api/src/requests/headers.rs#L16), [responses.rs:96](../../coder-rs/coder-api/src/endpoint/responses.rs#L96) |
| `x-coder-installation-id` | id d'installation | toujours | [client.rs:135](../../coder-rs/core/src/client.rs#L135) |
| *(http_headers)* | en-têtes statiques du provider | si configurés | `ModelProviderInfo.http_headers` |
| *(env_http_headers)* | en-têtes depuis variables d'env | si configurés et non vides | `ModelProviderInfo.env_http_headers` |

La gateway **DEVRAIT** tolérer (ignorer sans erreur) tout en-tête `x-coder-*` /
`x-openai-*` qu'elle ne consomme pas.

### 2.3 Retries & délais (côté client, à titre informatif pour dimensionner le serveur)

| Paramètre | Défaut | Source |
|---|---|---|
| `request_max_retries` (HTTP unaire) | **4** | [lib.rs:28,292](../../coder-rs/model-provider-info/src/lib.rs#L28) |
| `stream_max_retries` (reconnexion d'un flux coupé) | **5** | [lib.rs:27,301](../../coder-rs/model-provider-info/src/lib.rs#L27) |
| `stream_idle_timeout_ms` (silence max entre deux events SSE) | configurable | [lib.rs:124,306](../../coder-rs/model-provider-info/src/lib.rs#L124) |

> **Implication serveur** : sur `/responses`, la gateway **NE DOIT PAS** rester
> silencieuse plus longtemps que `stream_idle_timeout` entre deux événements SSE,
> sinon le client abandonne (`idle timeout waiting for SSE`,
> [responses.rs:431](../../coder-rs/coder-api/src/sse/responses.rs#L431)). En cas
> de latence amont, émettre un événement tenu en vie (ex. `response.created` tôt,
> puis des deltas).

### 2.4 En-têtes de **réponse** lus par le client

Le client lit ces en-têtes HTTP **avant** de parser le corps SSE
([responses.rs:35-62](../../coder-rs/coder-api/src/sse/responses.rs#L35-L62)) :

| En-tête de réponse | Effet client | Niveau |
|---|---|---|
| `openai-model` | Modèle réellement servi (`ResponseEvent::ServerModel`) — peut différer de l'alias demandé | DEVRAIT |
| `x-reasoning-included` | Si présent → le serveur a déjà compté les tokens de raisonnement (`ServerReasoningIncluded`) | PEUT |
| `x-request-id` | Conservé pour la corrélation/log (`upstream_request_id`) | DEVRAIT |
| `X-Models-Etag` | Empreinte du catalogue → invalide le cache `/models` (`ModelsEtag`) | PEUT |
| `x-coder-turn-state` | Jeton de continuité de tour, renvoyé tel quel au tour suivant | PEUT |
| `x-ratelimit-*` (famille) | Snapshot de quotas (`RateLimits`) — cf. [rate_limits.rs](../../coder-rs/coder-api/src/rate_limits.rs) | PEUT |

---

## 3. `POST /responses` — appel d'inférence principal (REQUIS)

### 3.1 Requête HTTP

- **Méthode** : `POST` ([responses.rs:132](../../coder-rs/coder-api/src/endpoint/responses.rs#L132)).
- **URL** : `{base_url}/responses` (+ `query_params`).
- **En-têtes** : §2.2, dont `Accept: text/event-stream`.
- **Corps** : JSON, structure `ResponsesApiRequest` (§3.2).

### 3.2 Payload `ResponsesApiRequest`

Définition : [common.rs:169-190](../../coder-rs/coder-api/src/common.rs#L169-L190).
Valeurs **effectivement posées** par le client :
[client.rs:773-792](../../coder-rs/core/src/client.rs#L773-L792).

| Champ JSON | Type | Présence | Valeur posée par `ailiance-coder` |
|---|---|---|---|
| `model` | string | toujours | `slug` du modèle = l'alias (ex. `ailiance-coder-next`) |
| `instructions` | string | omis si vide | **prompt système de base** du modèle |
| `input` | array\<ResponseItem\> | toujours | historique de conversation (§3.3) |
| `tools` | array\<object\> | toujours (peut être `[]`) | définitions d'outils (§3.4) |
| `tool_choice` | string | toujours | **`"auto"`** (constante) |
| `parallel_tool_calls` | bool | toujours | selon la config du prompt |
| `reasoning` | object \| null | toujours (peut être `null`) | `{ "effort": …, "summary": … }` (§3.2.1) |
| `store` | bool | toujours | **`false`** (vrai uniquement pour Azure) |
| `stream` | bool | toujours | **`true`** |
| `include` | array\<string\> | toujours | `["reasoning.encrypted_content"]` si `reasoning` présent, sinon `[]` |
| `service_tier` | string | omis si absent | tier du modèle, si défini |
| `prompt_cache_key` | string | omis si absent | clé de cache dérivée de la session |
| `text` | object | omis si absent | contrôle verbosité / schéma de sortie (§3.2.2) |
| `client_metadata` | object\<string,string\> | omis si absent | `{ "x-coder-installation-id": "<id>" }` |

> **Le client n'envoie PAS** de paramètres d'échantillonnage sur `/responses` :
> ni `max_output_tokens`, ni `temperature`, ni `top_p`, ni `n`. La gateway choisit
> ses propres défauts de décodage.

#### 3.2.1 `reasoning`

[common.rs:113-119](../../coder-rs/coder-api/src/common.rs#L113-L119) :
```json
{ "effort": "low|medium|high|minimal|none|xhigh", "summary": "auto|concise|detailed|none" }
```
Les deux sous-champs sont omis s'ils sont `None`. Un modèle non-raisonneur reçoit
`reasoning: null`. Si `reasoning` est présent, le client réclame le retour du
contenu de raisonnement chiffré via `include` (voir §3.6, `reasoning.*`).

#### 3.2.2 `text` (verbosité + sortie structurée)

[common.rs:142-148, 128-138](../../coder-rs/coder-api/src/common.rs#L142-L148) :
```json
{
  "verbosity": "low|medium|high",
  "format": {
    "type": "json_schema",
    "strict": true,
    "schema": { /* JSON Schema */ },
    "name": "coder_output_schema"
  }
}
```
N'est envoyé que si une verbosité **ou** un schéma de sortie est demandé.

### 3.3 Items d'entrée — `input[]` (`ResponseItem`)

Enum tagué par `type` en `snake_case`
([models.rs:745-747](../../coder-rs/protocol/src/models.rs#L745-L747)). Variantes que
la gateway **DOIT** savoir **lire** (envoyées par le client) et, pour les sorties,
**émettre** (cf. §3.6) :

| `type` | Champs clés | Sens |
|---|---|---|
| `message` | `role`, `content[]` | Message (système/user/assistant). `content[]` = `ContentItem` |
| `function_call` | `name`, `arguments` (**string JSON**), `call_id`, `namespace?` | Appel d'outil émis par le modèle |
| `function_call_output` | `call_id`, `output` (string **ou** items structurés) | Résultat d'outil renvoyé par le client |
| `custom_tool_call` | `call_id`, `name`, `input` (string), `status?` | Appel d'outil *freeform* |
| `custom_tool_call_output` | `call_id`, `output` | Résultat d'outil freeform |
| `reasoning` | `summary[]`, `content?`, `encrypted_content?` | Bloc de raisonnement (ré-injecté tel quel au tour suivant) |
| `local_shell_call` | `call_id`, `status`, `action` | Appel shell local (selon `shell_type` du modèle) |
| `tool_search_call` | `call_id`, `execution`, `arguments` | Recherche d'outils |

`ContentItem` ([models.rs](../../coder-rs/protocol/src/models.rs)) — tagué par `type` :
`input_text { text }`, `input_image { image_url, detail? }`, `output_text { text }`.

> ⚠️ `function_call.arguments` est une **chaîne contenant du JSON**, pas un objet
> ([models.rs:790-793](../../coder-rs/protocol/src/models.rs#L790-L793)). La gateway
> **DOIT** respecter ce typage (string) en lecture comme en écriture.

### 3.4 Outils — `tools[]` (`ToolSpec`)

Sérialisé en JSON, tagué par `type`
([tool_spec.rs:17-51](../../coder-rs/tools/src/tool_spec.rs#L17-L51)) :

| `type` | Forme | Notes |
|---|---|---|
| `function` | `{ name, description, parameters (JSON Schema), strict }` | Outil-fonction standard (cas dominant) |
| `custom` | outil *freeform* | Entrée/sortie texte libre |
| `namespace` | groupe d'outils | |
| `tool_search` | `{ execution, description, parameters }` | |
| `web_search` | filtres / localisation / taille de contexte | Optionnel |
| `image_generation` | `{ output_format }` | Optionnel |

La gateway **DOIT** au minimum supporter `type: "function"`. Les autres types
**PEUVENT** être refusés/ignorés si le backend ne les gère pas (voir le mapping
§7.3).

### 3.5 Réponse — statut & en-têtes

`200 OK`, `Content-Type: text/event-stream`, plus les en-têtes du §2.4.

### 3.6 Réponse — flux SSE : événements **consommés** par le client

**Cadre de parsing** ([sse/responses.rs:399-485](../../coder-rs/coder-api/src/sse/responses.rs#L399-L485)) :

- Trame SSE standard : `event: <type>\ndata: <json>\n\n`.
- ⚠️ Le client lit le champ **`type` du corps JSON `data`**, pas la ligne `event:`
  ([sse/responses.rs:146-148, 439](../../coder-rs/coder-api/src/sse/responses.rs#L146-L148)).
  Chaque `data` **DOIT** donc contenir `"type": "<event>"`.
- Un `data` JSON illisible est **ignoré** (pas fatal).
- Le flux **DOIT** se terminer par `response.completed`, sinon erreur fatale
  `stream closed before response.completed`
  ([sse/responses.rs:423-424](../../coder-rs/coder-api/src/sse/responses.rs#L423-L424)).

**Table exhaustive des événements traités** (`process_responses_event`,
[sse/responses.rs:263-397](../../coder-rs/coder-api/src/sse/responses.rs#L263-L397)) :

| `type` (champ `data.type`) | Champs requis dans `data` | Effet client |
|---|---|---|
| `response.created` | `response` (objet, même vide) | Début de réponse |
| `response.output_item.added` | `item` (= `ResponseItem`) | Item ajouté |
| `response.output_item.done` | `item` (= `ResponseItem`) | **Item finalisé** (message, `function_call`, …) — vecteur principal des sorties |
| `response.output_text.delta` | `delta` (string) | Token de texte (streaming UX) |
| `response.custom_tool_call_input.delta` | `delta`, `item_id` **ou** `call_id` | Delta d'entrée d'outil freeform |
| `response.reasoning_summary_text.delta` | `delta`, `summary_index` | Delta de résumé de raisonnement |
| `response.reasoning_text.delta` | `delta`, `content_index` | Delta de raisonnement |
| `response.reasoning_summary_part.added` | `summary_index` | Nouvelle partie de résumé |
| `response.metadata` | `metadata.openai_verification_recommendation[]`, `headers.openai-model` | Vérifications / modèle servi |
| `response.incomplete` | `response.incomplete_details.reason` | **Erreur fatale** (tour incomplet) |
| `response.failed` | `response.error.{code,message}` | **Erreur** (mapping §3.8) |
| `response.completed` | `response.id` (+ `usage?`, `end_turn?`) | **Fin de tour (terminal succès)** |

**Événements émis depuis les en-têtes HTTP** (avant le corps,
[sse/responses.rs:64-80](../../coder-rs/coder-api/src/sse/responses.rs#L64-L80)) :
`ServerModel` (`openai-model`), `RateLimits`, `ModelsEtag` (`X-Models-Etag`),
`ServerReasoningIncluded` (`x-reasoning-included`).

> **Tout autre `type`** (ex. `response.output_text.done`,
> `response.function_call_arguments.delta`, `response.output_audio.*`,
> `response.done`, …) est **silencieusement ignoré**
> ([sse/responses.rs:391-393](../../coder-rs/coder-api/src/sse/responses.rs#L391-L393)).
> La gateway **PEUT** les émettre, mais ne **DOIT PAS** en dépendre. En particulier,
> les arguments d'un `function_call` **DOIVENT** arriver via l'`item` complet d'un
> `response.output_item.done` (le client n'agrège pas
> `response.function_call_arguments.delta`).

### 3.7 `response.completed.usage` (comptage de tokens)

Schéma attendu ([sse/responses.rs:108-143](../../coder-rs/coder-api/src/sse/responses.rs#L108-L143)) :
```json
{
  "input_tokens": 27,
  "input_tokens_details": { "cached_tokens": 0 },
  "output_tokens": 12,
  "output_tokens_details": { "reasoning_tokens": 0 },
  "total_tokens": 39
}
```
`usage` est **optionnel** (`null` toléré) ; s'il est fourni, les sous-objets
`input_tokens_details` / `output_tokens_details` sont eux-mêmes optionnels (défaut 0).
`response.end_turn` (bool) est optionnel : s'il est absent, le client applique une
logique de repli.

### 3.8 Erreurs

#### `response.failed` → `data.response.error.code`

Mapping ([sse/responses.rs:312-346, 513-536](../../coder-rs/coder-api/src/sse/responses.rs#L312-L346)) :

| `error.code` | Traitement client | Réessayable ? |
|---|---|---|
| `context_length_exceeded` | `ContextWindowExceeded` | non (fatal) |
| `insufficient_quota` | `QuotaExceeded` | non |
| `usage_not_included` | `UsageNotIncluded` | non |
| `cyber_policy` | `CyberPolicy { message }` | non |
| `invalid_prompt` | `InvalidRequest { message }` | non |
| `server_is_overloaded` \| `slow_down` | `ServerOverloaded` | oui |
| `rate_limit_exceeded` | `Retryable { delay }` — délai **extrait du message** (`try again in 11.054s` / `28ms`) | oui |
| *(autre / absent)* | `Retryable { message }` | oui |

> Le `delay` de `rate_limit_exceeded` est parsé depuis le **texte** du message via
> regex ([sse/responses.rs:548-554](../../coder-rs/coder-api/src/sse/responses.rs#L548-L554)).
> Pour piloter le backoff, la gateway **DEVRAIT** inclure `try again in <n>s`
> (ou `<n>ms`) dans `error.message`.

#### `response.incomplete`

`data.response.incomplete_details.reason` (string) → erreur fatale
`Incomplete response returned, reason: <reason>`.

#### Erreurs HTTP (hors flux)

Les réponses non-200 sont mappées par
[`map_api_error`](../../coder-rs/coder-api/src/api_bridge.rs) ; le corps d'erreur
JSON peut porter `{ "type": "...", ... }` (ex. `usage_limit_reached`,
`invalid_request`). À raccorder avec les codes d'erreur de la gateway.

### 3.9 Jeu **minimal viable** d'événements (côté serveur)

Pour un tour fonctionnel, la gateway **DOIT** au minimum émettre, dans l'ordre :

1. `response.created` `{ "type": "response.created", "response": {} }` *(recommandé tôt, garde le flux vivant)* ;
2. pour chaque sortie, un `response.output_item.done` portant l'`item` complet :
   - message assistant :
     `{ "type":"response.output_item.done", "item": { "type":"message", "role":"assistant", "content":[{"type":"output_text","text":"…"}] } }`
   - appel d'outil :
     `{ "type":"response.output_item.done", "item": { "type":"function_call", "name":"…", "arguments":"{…}", "call_id":"…" } }`
3. `response.completed` `{ "type":"response.completed", "response": { "id":"<resp_id>", "usage": {…}, "end_turn": true } }`.

Pour une UX en streaming, ajouter des `response.output_text.delta` entre 1 et 2.
L'en-tête de réponse `openai-model` **DEVRAIT** porter le modèle réellement servi.

---

## 4. `POST /responses/compact` — compaction (optionnel)

- **Unaire** (pas de SSE) : la timeout couvre toute la réponse
  ([client.rs:148-150](../../coder-rs/core/src/client.rs#L148-L150),
  [compact.rs:32](../../coder-rs/coder-api/src/endpoint/compact.rs#L32)).
- **Chemin** : `{base_url}/responses/compact`.
- **Corps** : `CompactionInput`
  ([common.rs:23-40](../../coder-rs/coder-api/src/common.rs#L23-L40)) — sous-ensemble
  du payload Responses : `model`, `input[]`, `instructions`, `tools[]`,
  `parallel_tool_calls`, `reasoning?`, `service_tier?`, `prompt_cache_key?`, `text?`.
- **Rôle** : produire un résumé compacté de l'historique quand la fenêtre de contexte
  est saturée.

La gateway **PEUT** différer cet endpoint ; sans lui, la compaction côté agent est
indisponible (sans casser le tour standard). **À compléter** selon la stratégie de
compaction retenue côté serveur.

---

## 5. `GET /models` — catalogue & métadonnées (optionnel, conditionné)

- **Chemin** : `{base_url}/models?client_version=MAJOR.MINOR.PATCH`
  ([models.rs:31-53](../../coder-rs/coder-api/src/endpoint/models.rs#L31-L53)).
- **Format de réponse attendu** : enveloppe `{ "models": [ ModelInfo, … ] }`
  (et **non** `{ "object":"list","data":[…] }`).
- Le **contrat complet** (schéma `ModelInfo`, champs obligatoires, énumérations,
  négociation via `client_version`) est spécifié dans
  **[gateway-models-metadata-spec.md](gateway-models-metadata-spec.md)** — ne pas le
  redupliquer ici.

> **Pré-requis client** : le catalogue distant n'est interrogé que si le provider est
> éligible au rafraîchissement (`uses_coder_backend()` **ou** `has_command_auth()`,
> cf. spec §13). Un provider à simple clé statique ne déclenche **jamais** cet appel
> et se rabat sur le catalogue embarqué (d'où l'avertissement « Model metadata not
> found »). Ce point est une affaire de **configuration client**, pas de la gateway.

---

## 6. Endpoints présents dans le client mais **hors périmètre**

Le crate `coder-api` expose d'autres clients d'endpoint
([lib.rs:44-64](../../coder-rs/coder-api/src/lib.rs#L44-L64)) qui **ne sont pas
sollicités** par un provider OpenAI-compatible à clé statique comme `ailiance` :

| Endpoint / transport | Réservé à | Action gateway |
|---|---|---|
| `ImagesClient` (génération/édition d'images) | backend ChatGPT/coder | hors périmètre |
| `MemoriesClient` (summarize de mémoires) | backend coder | hors périmètre |
| `SearchClient` | backend coder | hors périmètre |
| `RealtimeCallClient` / `RealtimeWebsocketClient` | temps réel audio | hors périmètre |
| `ResponsesWebsocketClient` (Responses-over-WebSocket) | activé via `supports_websockets` (faux par défaut) | hors périmètre |

> Le transport WebSocket n'est tenté que si `ModelProviderInfo.supports_websockets`
> est `true` ([client.rs:797-808](../../coder-rs/core/src/client.rs#L797-L808)).
> Le provider `ailiance` **NE DOIT PAS** l'activer tant que la gateway ne l'implémente
> pas : le client retombe alors proprement sur `POST /responses` en SSE.

---

## 7. Architecture d'échange compatible avec l'existant

### 7.1 Principe : adaptateur Responses → Chat (option recommandée)

Le client est figé sur l'API Responses (§0). La voie qui **ne touche pas au client**
et **réutilise le pipeline Chat existant** de la gateway est un **adaptateur
serveur** qui :

1. accepte `POST /v1/responses` au format §3 ;
2. **traduit** la requête Responses en requête Chat Completions (§7.3) ;
3. appelle le pipeline d'inférence **existant** (résolution d'alias → LoRA → worker,
   cf. [gateway-ailiance-api.md](gateway-ailiance-api.md#système-dalias--alias--modèle-réel)) ;
4. **synthétise** un flux SSE Responses à partir du flux Chat (§7.4) ;
5. recopie les en-têtes de routage (`openai-model`, `x-ailiance-*`).

### 7.2 Séquence d'un tour

```mermaid
sequenceDiagram
    participant C as ailiance-coder
    participant G as Gateway /v1/responses (adaptateur)
    participant U as Pipeline Chat (alias→LoRA→worker)

    C->>G: POST /responses (SSE)  ResponsesApiRequest
    G->>G: Traduction Responses → Chat (§7.3)
    G->>U: POST chat/completions (stream=true)
    G-->>C: event response.created
    loop chunks Chat
        U-->>G: chat.completion.chunk (delta.content / delta.tool_calls)
        G-->>C: event response.output_text.delta  (texte)
    end
    U-->>G: finish_reason + usage
    G-->>C: event response.output_item.done (message / function_call)
    G-->>C: event response.completed (id, usage, end_turn)
    Note over G,C: en-tête réponse openai-model = modèle servi
```

### 7.3 Mapping **requête** Responses → Chat

| Responses (entrée client) | Chat Completions (vers le worker) |
|---|---|
| `model` (alias) | `model` (alias, inchangé — la gateway résout) |
| `instructions` | `messages[0] = { role:"system", content: instructions }` |
| `input[]` `message{role,content}` | `messages[] = { role, content }` (texte concaténé ; `input_image` → parts multimodales) |
| `input[]` `function_call{name,arguments,call_id}` | message assistant `tool_calls:[{ id:call_id, type:"function", function:{ name, arguments } }]` |
| `input[]` `function_call_output{call_id,output}` | `{ role:"tool", tool_call_id:call_id, content: output }` |
| `input[]` `custom_tool_call(_output)` | mappé sur `tool_calls` / message `tool` (best-effort) |
| `input[]` `reasoning` | **abandonné** (pas d'équivalent Chat ; `encrypted_content` non transposable) |
| `tools[]` `function{name,description,parameters}` | `tools[] = { type:"function", function:{name,description,parameters} }` |
| `tool_choice:"auto"` | `tool_choice:"auto"` |
| `parallel_tool_calls` | `parallel_tool_calls` |
| `reasoning.effort` | sans champ Chat standard → ignoré ou mappé selon backend (`reasoning_effort` si supporté) |
| `text.format` (json_schema) | `response_format:{ type:"json_schema", json_schema:{…} }` |
| `text.verbosity` | sans équivalent Chat → ignoré |
| `stream:true` | `stream:true` + `stream_options:{ include_usage:true }` (pour récupérer `usage`) |
| `store`, `include`, `prompt_cache_key`, `service_tier`, `client_metadata` | usage interne serveur / ignorés |

### 7.4 Mapping **réponse** Chat → SSE Responses

État à tenir côté serveur pendant le stream (accumulateurs) :

| Évènement Chat | Action de l'adaptateur |
|---|---|
| 1er chunk reçu | émettre `response.created` (`response:{id:<resp_id>}`) |
| `delta.content` (texte) | émettre `response.output_text.delta {delta}` **et** accumuler le texte |
| `delta.tool_calls[]` (fragments) | **accumuler** `name` + `arguments` par `index`/`id` (ne pas émettre de delta : le client ne les lit pas) |
| `finish_reason:"stop"` | émettre `response.output_item.done` (item `message` assistant avec le texte accumulé) |
| `finish_reason:"tool_calls"` | pour chaque appel accumulé, émettre `response.output_item.done` (item `function_call{name,arguments(string),call_id}`) |
| `usage` (via `include_usage`) | reporter dans `response.completed.usage` (mapping §7.5) |
| fin de flux | émettre `response.completed {response:{id,usage,end_turn:true}}` |
| erreur amont | émettre `response.failed {response:{error:{code,message}}}` (codes §3.8) **ou** statut HTTP non-200 |

> Le `call_id` Responses **DOIT** être stable et réutilisé par le client dans le
> `function_call_output` du tour suivant : réutiliser l'`id` du `tool_call` Chat.

### 7.5 Mapping `usage`

| Chat | Responses (`response.completed.usage`) |
|---|---|
| `prompt_tokens` | `input_tokens` |
| `prompt_tokens_details.cached_tokens` | `input_tokens_details.cached_tokens` |
| `completion_tokens` | `output_tokens` |
| `completion_tokens_details.reasoning_tokens` | `output_tokens_details.reasoning_tokens` |
| `total_tokens` | `total_tokens` |

---

## 8. Proposition d'architecture serveur

### 8.1 Composants

```text
                  ┌──────────────────────────────────────────────────────────┐
                  │                 Gateway Ailiance (front)                  │
   POST /responses│  Cloudflare → routeur HTTP (existant)                     │
  ───────────────▶│                                                          │
                  │  ┌────────────────────────────────────────────────────┐  │
                  │  │  Handler  POST /v1/responses           (NOUVEAU)    │  │
                  │  │  1. Désérialise ResponsesApiRequest (schéma §3.2)   │  │
                  │  │  2. Traducteur  Responses → Chat        (§7.3)      │  │
                  │  │  3. Synthétiseur SSE  Chat → Responses  (§7.4)      │  │
                  │  │  4. Error mapper  (codes §3.8)                      │  │
                  │  └───────────────┬────────────────────────────────────┘  │
                  │                  │ Chat Completions (stream)              │
                  │  ┌───────────────▼────────────────────────────────────┐  │
                  │  │  Pipeline EXISTANT : alias → LoRA → worker          │  │
                  │  │  (résolution alias, en-têtes x-ailiance-*,          │  │
                  │  │   x-ailiance-context-window, …)                     │  │
                  │  └────────────────────────────────────────────────────┘  │
                  │                                                          │
                  │  GET /v1/models   → service métadonnées enrichies        │
                  │     (négociation client_version, cf. spec dédiée)        │
                  │  POST /v1/responses/compact (optionnel, unaire)          │
                  └──────────────────────────────────────────────────────────┘
```

### 8.2 Propriétés de conception

- **Sans état (stateless)** : le client envoie `store:false` et **tout** l'historique
  dans `input[]` à chaque tour. Le serveur **NE DOIT PAS** présupposer de persistance
  de conversation ; `response.id` peut être un identifiant opaque généré par appel.
- **Réutilisation maximale** : la traduction n'est qu'une **façade** devant le
  pipeline Chat déjà en place. Aucun changement au routage alias/LoRA, qui continue
  d'alimenter les en-têtes `x-ailiance-*`.
- **Cohérence des métadonnées** : `x-ailiance-context-window` (déjà émis sur
  `/chat/completions`) **DEVRAIT** alimenter `context_window` de `GET /models`
  (cf. [gateway-models-metadata-spec.md §10](gateway-models-metadata-spec.md)).
- **Keep-alive SSE** : émettre `response.created` immédiatement et au besoin des
  événements de progression pour rester sous `stream_idle_timeout` (§2.3).
- **En-tête `openai-model`** : poser le modèle réellement servi pour que le client
  affiche/compte correctement (`ServerModel`).

### 8.3 Surface serveur à implémenter (par priorité)

1. `POST /v1/responses` (SSE) — **bloquant** pour faire fonctionner l'agent.
2. `GET /v1/models` enrichi — supprime l'avertissement de métadonnées (cf. spec).
3. `POST /v1/responses/compact` — confort (compaction longue conversation).

---

## 9. Checklist d'acceptation (vérifiable)

- [ ] `POST /v1/responses` répond `200` + `Content-Type: text/event-stream`.
- [ ] Le flux contient au moins un `response.output_item.done` puis **se termine**
      par `response.completed` portant `response.id`.
- [ ] Chaque `data` SSE est un JSON valide contenant `"type"`.
- [ ] Un `function_call` est livré comme `item` complet (avec `arguments` **string**)
      dans un `response.output_item.done`.
- [ ] En-tête de réponse `openai-model` = modèle servi.
- [ ] Le serveur n'excède pas `stream_idle_timeout` entre deux événements.
- [ ] Les erreurs amont se traduisent en `response.failed` avec un `error.code`
      du tableau §3.8 (ou un statut HTTP cohérent).
- [ ] (Optionnel) `GET /v1/models?client_version=…` renvoie `{ "models":[…] }`.

---

## 10. À compléter avec l'existant gateway

> Sections à raccorder à l'implémentation réelle de `gateway-ailiance` :
> - **Codes d'erreur** : table de correspondance entre les erreurs internes de la
>   gateway et les `error.code` Responses (§3.8) + erreurs HTTP (`map_api_error`).
> - **`usage`** : disponibilité de `stream_options.include_usage` et des
>   `*_tokens_details` côté workers (Ollama/MLX) ; sinon, stratégie d'estimation.
> - **`tools` non-`function`** : politique d'acceptation/refus côté backend.
> - **Compaction** (`/responses/compact`) : implémenter ou différer.
> - **`/models` enrichi** : brancher la négociation `client_version` (cf. spec dédiée).
> - **Auth** : si une politique `Bearer` est introduite, l'aligner sur le §2.1.

---

*Spécification dérivée du code client `coder-rs` (crates `coder-api`,
`model-provider-info`, `core`, `protocol`, `tools`). Chaque assertion sur le
comportement du client est traçable via les références `fichier:ligne`. Les sections
7–8 sont des **propositions** d'architecture serveur, à valider avec l'existant de la
gateway.*
