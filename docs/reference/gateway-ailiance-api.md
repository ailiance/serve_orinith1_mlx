# API de la gateway Ailiance (`https://gateway.ailiance.fr/v1`)

> **Mode Reference** (Diátaxis). Document rédigé à partir d'un sondage direct de
> l'API en production le **2026-06-07**. Pour l'intégration côté client, voir
> aussi [coder-model-provider-info.md](coder-model-provider-info.md) et
> [coder-client.md](coder-client.md).

La gateway Ailiance est une passerelle **compatible OpenAI** qui expose un parc
de modèles auto-hébergés (backends **Ollama** et **MLX**) derrière un système
d'**alias**. Chaque alias (`ailiance-coder`, `ailiance-flagship`, …) est résolu
côté serveur vers un modèle de base, éventuellement augmenté d'un ou plusieurs
adaptateurs **LoRA**, puis routé vers un worker.

- **Base URL** : `https://gateway.ailiance.fr/v1`
- **Front** : Cloudflare (`server: cloudflare`, en-têtes `cf-ray`, HTTP/2 + h3).
- **Surface d'API** : sous-ensemble **Chat Completions** uniquement (voir
  [tableau des endpoints](#endpoints)).

---

## Authentification

**Aucune authentification n'est requise à ce jour.** Les requêtes sans en-tête
`Authorization`, comme celles avec un jeton arbitraire, renvoient `200`.

```bash
# Sans clé → 200
curl -s -X POST https://gateway.ailiance.fr/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{"model":"ailiance-coder","messages":[{"role":"user","content":"hi"}],"max_tokens":3}'

# Clé bidon → 200 quand même
curl -s -X POST https://gateway.ailiance.fr/v1/chat/completions \
  -H "Authorization: Bearer totally-bogus-key" \
  -H "Content-Type: application/json" \
  -d '{"model":"ailiance-coder","messages":[{"role":"user","content":"hi"}],"max_tokens":3}'
```

> **Conséquence pour la configuration** : la variable `AILIANCE_CODER_API_KEY`
> peut contenir n'importe quelle valeur (le `config.toml` local utilise
> littéralement `"NOKey"`). Le jeton est ignoré par la gateway. Si une politique
> d'authentification est ajoutée plus tard, ce document devra être révisé.

---

## Endpoints

| Méthode | Chemin | Statut | Notes |
|---|---|:---:|---|
| `GET`  | `/v1/models` | **200** | Liste des 44 modèles disponibles. |
| `POST` | `/v1/chat/completions` | **200** | Chat Completions OpenAI : streaming + tool calling. |
| `GET`  | `/v1/models/{id}` | **404** | Détail d'un modèle **non** exposé (`{"detail":"Not Found"}`). |
| `POST` | `/v1/responses` | **404** | **Responses API non supportée** (`{"detail":"Not Found"}`). |
| `POST` | `/v1/completions` | **404** | Endpoint « legacy completions » absent. |
| `POST` | `/v1/embeddings` | **404** | Pas d'embeddings, même pour `ailiance-rust-emb`. |

> ⚠️ **Point central pour ailiance-coder** : la gateway **ne parle que Chat
> Completions**. L'endpoint `/v1/responses` renvoie `404`. Voir
> [Intégration dans ailiance-coder](#intégration-dans-ailiance-coder).

---

## `GET /v1/models`

> **Format minimal** : cette réponse ne porte **aucune métadonnée de capacité**
> (contexte, raisonnement, troncature…), d'où l'avertissement « Model metadata
> not found » côté client. Le **contrat enrichi** que la gateway devrait servir
> pour l'introspection dynamique est spécifié dans
> [gateway-models-metadata-spec.md](gateway-models-metadata-spec.md).

Retourne une liste OpenAI standard. Chaque entrée est un **alias** logique :

```json
{
  "object": "list",
  "data": [
    {"id": "ailiance", "object": "model", "owned_by": "ailiance", "status": "ready"},
    {"id": "ailiance-coder", "object": "model", "owned_by": "ailiance", "status": "ready"},
    {"id": "ailiance-coder-next", "object": "model", "owned_by": "ailiance", "status": "ready"}
  ]
}
```

Champs non standard : `status` (`"ready"`). Les champs OpenAI habituels
`created` / `permission` sont absents.

**44 alias** sont publiés (2026-06-07) :

`ailiance`, `ailiance-eurollm`, `ailiance-mistral-medium`, `ailiance-mistral`,
`ailiance-apertus`, `ailiance-granite`, `ailiance-qwen36`, `ailiance-qwen-coder`,
`ailiance-qwen36-kxkm`, `ailiance-ministral`, `ailiance-ministral-reasoning`,
`ailiance-devstral-base`, `ailiance-python`, `ailiance-cpp`, `ailiance-rust-emb`,
`ailiance-kicad`, `ailiance-spice`, `ailiance-stm32`, `ailiance-emc`,
`ailiance-embedded`, `ailiance-platformio`, `ailiance-freecad`, `ailiance-dsp`,
`ailiance-iot`, `ailiance-power`, `ailiance-components-review`, `ailiance-coder`,
`ailiance-apertus-electronics-hw`, `ailiance-apertus-math`,
`ailiance-apertus-security-fenrir`, `ailiance-apertus-spice-sim`,
`ailiance-apertus-emc-dsp-power`, `ailiance-apertus-embedded`,
`ailiance-flagship`, `ailiance-qwen-235b`, `ailiance-reasoning-r1`,
`ailiance-llama`, `ailiance-pixtral`, `ailiance-mistral-small`,
`ailiance-coder-pro`, `ailiance-coder-next`, `ailiance-qwen36-27b`,
`ailiance-gemma4-mascarade`, `ailiance-schgen-kicad`.

---

## `POST /v1/chat/completions`

Endpoint OpenAI Chat Completions standard. Supporte :

- les requêtes **unaires** et le **streaming** (`"stream": true` → flux SSE
  `data: {chunk}` avec `object: "chat.completion.chunk"`) ;
- le **tool / function calling** OpenAI (`tools`, retour `tool_calls` avec
  `finish_reason: "tool_calls"`).

### Réponse unaire

```json
{
  "id": "chatcmpl-926",
  "object": "chat.completion",
  "created": 1780844088,
  "model": "mascarade-coder-v2:latest",
  "system_fingerprint": "fp_ollama",
  "choices": [
    {"index": 0,
     "message": {"role": "assistant", "content": "Hello! How can I"},
     "finish_reason": "length"}
  ],
  "usage": {"prompt_tokens": 27, "completion_tokens": 5, "total_tokens": 32},
  "ailiance": {
    "alias": "ailiance-coder",
    "base_model": "Qwen2.5-Coder-3B",
    "lora": ["mascarade-coder-v2"],
    "worker_host": "tower:11434 via electron-server:8004"
  }
}
```

> Le champ `model` de la **réponse** est le modèle **réellement servi**
> (ex. `mascarade-coder-v2:latest`), pas l'alias demandé. L'objet d'extension
> `ailiance` fait le lien entre les deux.

### Extension `ailiance` (corps de réponse)

| Champ | Description |
|---|---|
| `alias` | L'alias demandé dans la requête. |
| `base_model` | Modèle de base sous-jacent (`Qwen2.5-Coder-3B`, `unknown`, `auto-router`…). |
| `lora` | Liste des adaptateurs LoRA appliqués (`[]` si aucun). |
| `worker_host` | Worker ayant traité la requête (`null` pour certains backends MLX). |

### En-têtes d'extension `x-ailiance-*` (réponse HTTP)

Chaque réponse expose le routage via des en-têtes :

| En-tête | Exemple | Signification |
|---|---|---|
| `x-ailiance-alias` | `ailiance-coder` | Alias demandé. |
| `x-ailiance-served-model` | `Qwen2.5-Coder-3B` | Modèle effectivement servi. |
| `x-ailiance-base-model` | `Qwen2.5-Coder-3B` | Modèle de base. |
| `x-ailiance-upstream-model` | `mascarade-coder-v2:latest` | Tag amont (Ollama/MLX). |
| `x-ailiance-lora` | `mascarade-coder-v2` | Adaptateur(s) LoRA. |
| `x-ailiance-backend` | `fp_ollama` | Backend d'inférence (Ollama / MLX). |
| `x-ailiance-context-window` | `32768` | Fenêtre de contexte du modèle. |
| `x-ailiance-worker-host` | `tower:11434 via electron-server:8004` | Worker physique. |
| `x-ailiance-worker-port` | `8004`, `8500` | Port du worker. |
| `x-ailiance-chain`, `x-ailiance-domain` | *(vides)* | Réservés (chaînage / domaine). |

### Tool calling — vérifié

`ailiance-coder-next` honore correctement les `tools` OpenAI :

```bash
curl -s -X POST https://gateway.ailiance.fr/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
    "model":"ailiance-coder-next",
    "messages":[{"role":"user","content":"What is the weather in Paris? Use the tool."}],
    "tools":[{"type":"function","function":{
      "name":"get_weather","description":"Get weather",
      "parameters":{"type":"object","properties":{"city":{"type":"string"}},"required":["city"]}}}]
  }'
```

Réponse (extrait) :

```json
{"choices":[{"finish_reason":"tool_calls",
  "message":{"role":"assistant","content":null,
    "tool_calls":[{"id":"call_9cde76c8fe864ff58f3cd9a9","type":"function",
      "function":{"name":"get_weather","arguments":"{\"city\": \"Paris\"}"}}]}}]}
```

---

## Système d'alias : alias → modèle réel

Le cœur de la gateway est la résolution d'un alias stable vers un modèle de base
(souvent quantifié MLX ou Ollama) plus d'éventuels LoRA. Mapping **vérifié** au
2026-06-07 (un `?` signale un en-tête absent à l'observation) :

| Alias | Backend | Modèle de base | Modèle amont | LoRA | Contexte |
|---|---|---|---|---|---:|
| `ailiance` | router | `auto-router` | `ailiance` | — | 262144 |
| `ailiance-coder` | Ollama | `Qwen2.5-Coder-3B` | `mascarade-coder-v2:latest` | `mascarade-coder-v2` | 32768 |
| `ailiance-coder-next` | MLX | `unknown` | `Qwen3-Coder-Next-MLX-8bit` | — | 32768 |
| `ailiance-coder-pro` | MLX | `Qwen3-Coder-30B-A3B-Instruct-4bit-MLX` | `Qwen3-Coder-30B-A3B-Instruct-MLX-4bit-DWQ` | — | 262144 |
| `ailiance-qwen-coder` | — | `unknown` | `qwen3-coder` | — | ? |
| `ailiance-devstral-base` | MLX | `Devstral-Small-2-24B-Instruct-4bit-MLX` | `Devstral-Small-2-24B-Instruct-2512-MLX-4bit` | — | ? |
| `ailiance-flagship` | MLX | `Qwen3-235B-A22B-MoE-4bit-MLX` | `Qwen3-235B-A22B-Instruct-2507-MLX-4bit` | — | ? |
| `ailiance-qwen-235b` | MLX | `Qwen3-235B-A22B-MoE-4bit-MLX` | `Qwen3-235B-A22B-Instruct-2507-MLX-4bit` | — | ? |
| `ailiance-reasoning-r1` | MLX | `DeepSeek-R1-Distill-Qwen-32B-4bit-MLX` | `DeepSeek-R1-Distill-Qwen-32B-MLX-4bit` | — | 131072 |
| `ailiance-mistral` / `ailiance-mistral-medium` | MLX | `Mistral-Medium-3.5-128B-MLX-Q8` | `Mistral-Medium-3.5-128B-MLX-4bit` | — | 256000 |
| `ailiance-apertus` | MLX | `Mistral-Medium-3.5-128B-MLX-Q8` | `Mistral-Medium-3.5-128B-MLX-4bit` | — | 256000 |
| `ailiance-llama` | MLX | `Llama-3.3-70B-Instruct-4bit-MLX` | `Llama-3.3-70B-Instruct-MLX-4bit` | — | ? |
| `ailiance-pixtral` | MLX | `Pixtral-12B-4bit-MLX` | `pixtral-12b-8bit` | — | 32768 |
| `ailiance-gemma4-mascarade` | MLX | `Gemma-4-E4B-IT-4bit-MLX` | `gemma-4-e4b-mascarade-fused` | `gemma4-e4b-mascarade` | 32768 |

> Pour résoudre n'importe quel alias non listé, envoyer une requête
> `max_tokens: 1` et lire les en-têtes `x-ailiance-*` de la réponse.

---

## Intégration dans ailiance-coder

### Configuration actuelle (`~/.ailiance_coder/config.toml`)

```toml
model = "ailiance-coder-next"
model_provider = "ailiance"
AILIANCE_CODER_API_KEY = "NOKey"

[model_providers.ailiance]
name = "Ailiance"
base_url = "https://gateway.ailiance.fr/v1"
wire_api = "responses"
```

### ⚠️ Conflit de protocole : `responses` vs `chat`

Il existe une **incompatibilité de fond** entre ailiance-coder et la gateway :

1. **La gateway ne parle que Chat Completions.** `POST /v1/responses` → `404`.
2. **Le fork ailiance-coder a supprimé le wire protocol `chat`.** L'enum
   [`WireApi`](../../coder-rs/model-provider-info/src/lib.rs) ne contient plus
   qu'une seule variante :

   ```rust
   // coder-rs/model-provider-info/src/lib.rs:50
   pub enum WireApi {
       #[default]
       Responses, // l'unique variante restante
   }
   ```

   Tenter `wire_api = "chat"` dans le `config.toml` échoue **au chargement** :

   ```text
   `wire_api = "chat"` is no longer supported.
   How to fix: set `wire_api = "responses"` in your provider config.
   ```

3. **Le client envoie en dur vers `/responses`.**
   [`coder-rs/core/src/client.rs`](../../coder-rs/core/src/client.rs) :

   ```rust
   const RESPONSES_ENDPOINT: &str = "/responses";          // ligne 147
   const RESPONSES_COMPACT_ENDPOINT: &str = "/responses/compact";
   ```

   L'URL effective construite est donc
   `https://gateway.ailiance.fr/v1` + `/responses` =
   `https://gateway.ailiance.fr/v1/responses` → **404**.

**Symptôme observé** : au démarrage, ailiance-coder émet
« Model metadata not found » puis échoue à la première requête car la gateway
répond `404 Not Found` sur `/responses` (cf. `turn_context.rs` pour l'avertissement
de métadonnées, `client.rs` pour l'appel).

### Options de résolution

| # | Approche | Effort | Remarque |
|---|---|---|---|
| **A** | **Ajouter `/v1/responses` à la gateway** (adaptateur Responses → Chat côté serveur). | Serveur | **Recommandé.** La gateway fait déjà alias→backend ; ajouter un traducteur Responses garde le client inchangé et profite à tout client de type Codex. |
| **B** | **Réintroduire un wire_api `chat` dans le fork** (variante `WireApi::Chat` + endpoint `/chat/completions`). | Client (Rust) | Va à contre-courant de l'upstream qui l'a retiré ; dette de maintenance à chaque rebase. |
| **C** | **Shim de traduction Responses↔Chat** entre ailiance-coder et la gateway. | Infra | Le crate [`coder-responses-api-proxy`](coder-responses-api-proxy.md) **ne convient pas** : c'est un simple proxy de passe-plat (injection d'`Authorization`), il **ne traduit pas** Responses→Chat. |

> Le crate `coder-responses-api-proxy` a été inspecté : il forge `Host`/`Authorization`
> et relaie tel quel vers un endpoint Responses amont. Il n'effectue **aucune**
> conversion de schéma, donc ne résout pas le `404`.

### Recommandation

Privilégier l'**option A** : exposer `/v1/responses` sur la gateway en
traduisant vers le pipeline Chat Completions existant. C'est le seul chemin qui :

- laisse `coder-rs` strictement aligné sur l'upstream (`wire_api = "responses"`,
  endpoint `/responses` inchangés) ;
- bénéficie à tout outil de la famille Codex/Responses pointant vers la gateway ;
- conserve les extensions `ailiance` (alias, LoRA, headers de routage).

À défaut, l'option B est la seule autonome côté client, au prix d'une divergence
permanente avec l'upstream.

---

## Annexe — commandes de vérification

```bash
# 1. Lister les modèles
curl -s https://gateway.ailiance.fr/v1/models | python3 -m json.tool

# 2. Chat completion simple
curl -s -X POST https://gateway.ailiance.fr/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{"model":"ailiance-coder-next","messages":[{"role":"user","content":"hi"}],"max_tokens":5}'

# 3. Confirmer l'absence de Responses API (attendu : 404)
curl -s -o /dev/null -w "%{http_code}\n" -X POST https://gateway.ailiance.fr/v1/responses \
  -H "Content-Type: application/json" \
  -d '{"model":"ailiance-coder-next","input":"hi"}'

# 4. Résoudre un alias → modèle réel via les en-têtes
curl -s -D - -o /dev/null -X POST https://gateway.ailiance.fr/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{"model":"ailiance-flagship","messages":[{"role":"user","content":"hi"}],"max_tokens":1}' \
  | grep -i "^x-ailiance-"
```

---

*Document généré le 2026-06-07 à partir d'un sondage direct de l'API en
production. Les statuts d'endpoints et le mapping des alias reflètent l'état du
service à cette date et doivent être revérifiés en cas de doute (commandes
ci-dessus).*
