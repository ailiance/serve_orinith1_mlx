# Ornith-1.0-35B — Spécifications pour agent

Fiche technique du modèle servi en API compatible OpenAI via `vllm-mlx`.
Généré à partir des configs réelles du modèle (`config.json`, `generation_config.json`,
`tokenizer_config.json`, `vllm_mlx_model_manifest.json`).

## Connexion (à donner à l'agent)

| Champ | Valeur |
|---|---|
| `base_url` | `http://192.168.13.100:8080/v1` |
| `model` | `ornith-1.0-35b` |
| `api_key` | au choix (aucune authentification activée par défaut) |
| Endpoints | `/v1/chat/completions`, `/v1/completions`, `/v1/models`, `/health`, `/metrics` |

## Identité & architecture

| Spec | Valeur |
|---|---|
| Repo Hugging Face | `mlx-community/Ornith-1.0-35B-8bit` |
| Architecture | `Qwen3_5MoeForConditionalGeneration` — **MoE multimodal** (texte + vision) |
| Base | Qwen 3.5 (famille agentique de codage, éditeur DeepReinforce) |
| `model_type` | `qwen3_5_moe` |
| Quantization | **8-bit**, group_size 64 |
| Taille disque / RAM au chargement | **~35 Go** |

## Capacité MoE

| Spec | Valeur |
|---|---|
| Experts totaux | 256 |
| Experts actifs par token | 8 |
| Couches (layers) | 40 |
| Hidden size | 2048 |
| Têtes attention / KV | 16 / 2 (GQA), head_dim 256 |
| Vocabulaire | 248 320 |

## Contexte ⚠️

| Spec | Valeur |
|---|---|
| **Contexte natif du modèle** | **262 144 tokens (256K)** |
| **Contexte d'entrée — config serveur active** | **262 144 (256K)** ✅ |
| **Sortie max par requête — config serveur active** | **131 072 (128K)** ✅ |

Config actuelle (dans `.env`), vérifiée en direct :

- `ORNITH_MAX_KV_SIZE=262144` → fenêtre d'attention pleine de 256K (pas de cache rotatif).
- `ORNITH_MAX_REQUEST_TOKENS=131072` → un client peut demander jusqu'à 128K tokens de sortie
  (au-delà : `HTTP 400 max_tokens exceeds server limit`).
- `ORNITH_MAX_TOKENS` (vide) → défaut vllm-mlx 32768 tokens si la requête ne précise pas `max_tokens`.

> Deux limites **distinctes** : `max-kv-size` = contexte d'**entrée** (fenêtre glissante si dépassé,
> pas d'erreur) ; `max-request-tokens` = plafond **dur** sur la **sortie** demandée (HTTP 400 au-delà).

⚠️ Coût mémoire : le cache KV à pleine fenêtre ≈ **20 Go @ 256K** (fp16), en plus des ~35 Go de poids.
Sur cette machine (512 Go de RAM), large marge.

## Sampling

⚠️ **vllm-mlx ne lit PAS le `generation_config.json` du modèle.** Ordre de priorité :
`valeur de la requête` > `défaut serveur (--default-*)` > `fallback vllm-mlx codé en dur`.

| Paramètre | Reco modèle (`generation_config.json`) | Fallback vllm-mlx (si non configuré) | Défaut serveur configuré (`.env`) |
|---|---|---|---|
| `temperature` | 1.0 | 0.7 | **1.0** |
| `top_p` | 0.95 | 0.9 | **0.95** |
| `top_k` | 20 | 0 (désactivé) | **20** |
| `repetition_penalty` | — | 1.0 (neutre) | **1.1** (anti-boucle) |

Ce projet fixe les défauts serveur (`ORNITH_DEFAULT_*` dans `.env`) → une requête qui
**omet** le sampling reçoit `temp 1.0 / top_p 0.95 / top_k 20 / repetition_penalty 1.1`.
Une requête qui **envoie** ces champs les écrase (priorité maximale).

**Pourquoi `repetition_penalty=1.1`** : le modèle 8-bit peut dégénérer en boucle de
répétition (flux de fragments identiques, jamais de token d'arrêt → requête qui « ne
répond pas »). Critique pour les clients qui n'envoient **aucun** sampling (ex. API
Responses). vllm-mlx n'expose pas de `frequency_penalty` par défaut → on utilise la
`repetition_penalty` (style vLLM). Si des boucles persistaient, monter à 1.15–1.2 ou
activer `ORNITH_DEFAULT_PRESENCE_PENALTY`. ✅ validé : complétion propre sur prompt
numérique (catégorie qui bouclait avant).

Repères doc : `temp=1.0, top_p=0.95` pour SWE-Bench / agentique ; `top_p=1.0` pour Terminal-Bench.

## Fonctionnalités agent

| Fonction | Détail | État |
|---|---|---|
| **Reasoning** | Balises `<think>…</think>`, togglable via `enable_thinking`, exposé en champ `reasoning_content` (parser `qwen3`) | ✅ testé |
| **Tool-calling** | Format Qwen/Hermes `<tool_call>…</tool_call>`, exposé en `tool_calls` OpenAI (`--enable-auto-tool-choice`) | ✅ testé |
| **Multimodal** | Entrées **image + vidéo** (encodeur vision 27 couches, `image_token_id`/`video_token_id`), via le format `content` multimodal OpenAI | disponible |
| **Streaming** | SSE `stream: true` | ✅ testé |

Tokens spéciaux : `<|im_start|>` / `<|im_end|>` (eos) / `<|endoftext|>` (pad).

## Exemples d'appel

### cURL — chat simple

```bash
curl -s http://192.168.13.100:8080/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{
        "model": "ornith-1.0-35b",
        "messages": [{"role": "user", "content": "Écris une fonction Python is_prime(n)."}],
        "temperature": 1.0, "top_p": 0.95, "top_k": 20
      }'
```

### Python — client OpenAI

```python
from openai import OpenAI

client = OpenAI(base_url="http://192.168.13.100:8080/v1", api_key="not-needed")
resp = client.chat.completions.create(
    model="ornith-1.0-35b",
    messages=[{"role": "user", "content": "Bonjour"}],
    temperature=1.0, top_p=0.95,
)
print(resp.choices[0].message.content)
# resp.choices[0].message.reasoning_content  -> trace de raisonnement (si présente)
```

### Tool-calling

```python
resp = client.chat.completions.create(
    model="ornith-1.0-35b",
    messages=[{"role": "user", "content": "Quel temps fait-il à Paris ?"}],
    tools=[{
        "type": "function",
        "function": {
            "name": "get_weather",
            "description": "Obtient la météo d'une ville",
            "parameters": {
                "type": "object",
                "properties": {"city": {"type": "string"}},
                "required": ["city"],
            },
        },
    }],
    tool_choice="auto",
)
# resp.choices[0].message.tool_calls -> [{function: {name, arguments}}]
```

## Résumé compact (à coller dans un prompt système / config agent)

```
model      : ornith-1.0-35b  (Ornith-1.0-35B, Qwen3.5-MoE 8-bit, multimodal)
base_url   : http://192.168.13.100:8080/v1
api_key    : none
context_in : 256K (262144 tokens)
max_output : 128K (131072 tokens) par requête
sampling   : temperature=1.0, top_p=0.95, top_k=20, repetition_penalty=1.1 (défauts serveur, écrasables par requête)
features   : tool_calls, reasoning_content, vision/vidéo, streaming
```
