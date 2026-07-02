# Intégration `ornith-1.0-35b` (local vLLM-MLX) avec `ailiance_coder`

> **Type : handoff / dépannage.** État de l'intégration du modèle local
> `ornith-1.0-35b` (servi par `vllm-mlx` sur `http://192.168.13.100:8080/v1`)
> avec le client `ailiance_coder`, au terme d'une session de mise au point.
> Documente la configuration, les correctifs apportés au fork, les bugs
> diagnostiqués (preuves à l'appui) et **les actions restantes côté serveur**.
>
> Complément de [MODEL_SPECS.md](../MODEL_SPECS.md) (fiche du modèle) et de
> [gateway-models-metadata-spec.md](gateway-models-metadata-spec.md) (contrat
> `GET /models`).

---

## 1. Résumé exécutif

| Sujet | État |
|---|---|
| Connexion au modèle (Responses API) | ✅ fonctionne |
| Sélection du modèle + provider (config client) | ✅ configuré |
| Warning « Model metadata not found » | ✅ corrigé (entrée catalogue) |
| Crash TUI `OutputTextDelta without active item` | ✅ corrigé (log au lieu de panic) |
| Erreur `missing field input_tokens` | ✅ corrigé (parsing tolérant) |
| Sandbox / outils shell | ✅ contourné (`danger-full-access`) |
| Sampling code (temp 1.0 / top_p 0.95 / top_k 20) | ✅ défauts serveur |
| Boucles de répétition → « pas de réponse » | ✅ résolu (pénalité serveur activée, validé de bout en bout) |

**État final** : le serveur applique désormais une pénalité de répétition par
défaut (§5.1), et un test agentique complet via `ailiance_coder` se termine
proprement (script créé, exécuté, commenté ; aucun retry ni disconnect). Plus
aucun point bloquant.

---

## 2. Faits structurants (à connaître avant tout)

1. **`ailiance_coder` ne parle QUE l'API Responses** (`POST /v1/responses`). Le
   mode Chat Completions (`wire_api = "chat"`) a été retiré du code. Le serveur
   `vllm-mlx` expose bien `/v1/responses` (vérifié), donc c'est compatible.
2. **Le client n'envoie AUCUN paramètre de sampling** (`temperature`, `top_p`,
   `top_k`, pénalités). L'API Responses est pensée pour des modèles de
   raisonnement qui utilisent `reasoning.effort`. → **Tout le sampling est
   contrôlé par les défauts du serveur.**
3. **Le client n'envoie pas de `max_output_tokens`.** Le plafond de sortie est
   celui du serveur (`ORNITH_MAX_TOKENS`, défaut 32768). Aucun risque de HTTP 400
   sur `max-request-tokens`.
4. **`error_or_panic` (core/src/util.rs)** panique en build **debug** et logge en
   build **release**. Le binaire utilisé au quotidien est un build **debug** →
   toute erreur récupérable qui passe par cette fonction crashait la TUI (corrigé
   pour les cas SSE, voir §4).
5. **`GET /v1/models`** du serveur est au **format OpenAI minimal**
   (`{"data":[{"id":…}]}`), sans métadonnées de capacités. Le client attend le
   **format enrichi** (`{"models":[{slug, context_window, …}]}`) ; à défaut il
   retombe sur des métadonnées de repli. → résolu en embarquant le modèle dans le
   catalogue (voir §4).

---

## 3. Configuration client (`~/.ailiance_coder/config.toml`)

```toml
model = "ornith-1.0-35b"
model_provider = "local"
web_search = "disabled"          # le tool web_search n'est pas géré, il fermerait le flux

# Sandbox bwrap inutilisable sur cette machine (namespace réseau/loopback refusé
# par le noyau : « bwrap: loopback: Failed RTM_NEWADDR: Operation not permitted »).
# On exécute les commandes shell sans bwrap. Machine de dev locale + projet trusted.
sandbox_mode = "danger-full-access"

# Les métadonnées de ornith-1.0-35b (contexte 256K, troncature, modalités) sont
# désormais fournies par le catalogue embarqué (pas d'override ici).

[model_providers.local]
name = "Local vLLM-MLX"
base_url = "http://192.168.13.100:8080/v1"
wire_api = "responses"
stream_max_retries = 10          # reconnexions sur coupures ; voir §5 (peut être baissé)
```

> Pas d'`env_key` : le serveur n'a pas d'authentification, donc aucun en-tête
> `Authorization` n'est envoyé.

### Lancement

Le binaire est `ailiance_coder` (paquet `coder-cli`). Lien pratique :

```bash
ln -sf ~/Documents/devel/codex/coder-rs/target/debug/ailiance_coder ~/.local/bin/ailiance_coder
hash -r
ailiance_coder                       # TUI interactif
ailiance_coder exec "…" < /dev/null  # non-interactif (fermer stdin sinon il attend)
```

---

## 4. Correctifs apportés au fork `coder-rs`

> À committer selon votre convention (rien n'a été commité automatiquement).

### 4.1 Métadonnées — entrée catalogue (warning supprimé)

- [`models-manager/src/ailiance_models.rs`](../../coder-rs/models-manager/src/ailiance_models.rs) :
  ajout de `ornith-1.0-35b` dans `AILIANCE_MODELS` (section « Local models »,
  `Family::Vision`, `context_window = 262_144`). Via `build()`, le modèle hérite
  de : `shell_type = ShellCommand`, `supports_parallel_tool_calls = true`,
  troncature des sorties d'outils à **10 000 tokens** (au lieu de 10 000 **octets**
  en repli), visibilité picker, et surtout **`used_fallback_model_metadata = false`**
  → plus de warning. `apply_patch_tool_type` et le multi-agent restent désactivés
  (comme les modèles gateway).
- [`models-manager/src/ailiance_models_tests.rs`](../../coder-rs/models-manager/src/ailiance_models_tests.rs) :
  const `LOCAL`, le test « résout sans fallback » couvre désormais ornith
  (régression : résolution sans repli, contexte 262 144), comptage ajusté.
  **37/37 tests passent.**

### 4.2 Crash SSE en build debug (TUI)

- [`core/src/session/turn.rs`](../../coder-rs/core/src/session/turn.rs) : les 4
  points qui traitent un événement SSE « … without active item »
  (`OutputTextDelta`, `ReasoningSummaryDelta`, `ReasoningSummaryPartAdded`,
  `ReasoningRawContentDelta`) passent de `error_or_panic(…)` à `tracing::error!(…)`.
  Ces cas viennent d'une **entrée externe** (le serveur) : paniquer dessus (même
  en debug) est inapproprié. Les `error_or_panic` sur **invariants internes**
  (ex. « tool already registered ») sont **inchangés**.

### 4.3 Parsing tolérant de `usage`

- [`coder-api/src/sse/responses.rs`](../../coder-rs/coder-api/src/sse/responses.rs) :
  `ResponseCompletedUsage` — `input_tokens`, `output_tokens`, `total_tokens`
  reçoivent `#[serde(default)]`. Un serveur qui émet un `usage` **partiel** (sans
  `input_tokens`) ne fait plus échouer le parsing de `response.completed` (ce qui
  se manifestait par `failed to parse ResponseCompleted: missing field input_tokens`
  → disconnect → retry).

### 4.4 Filet de sécurité : texte assistant « orphelin »

- [`core/src/session/turn.rs`](../../coder-rs/core/src/session/turn.rs) : certains
  serveurs streament le message assistant en `output_text.delta` **sans jamais
  ouvrir de message item** (ni `output_item.added`, ni `output_item.done`) → le
  texte était jeté et la réponse perdue (turn terminé à vide). Désormais ce texte
  est **bufferisé** et, au `response.completed`, s'il n'a pas été capturé
  autrement, **matérialisé en message assistant** via le chemin existant
  `handle_output_item_done` (émission UI + persistance + `last_agent_message`).
  Trace au déclenchement : `recovering assistant text streamed without a message
  item`. Garde-fou : ne s'active que si aucun message n'a été capturé **et** que
  le buffer est non vide (aucun effet sur un flux normal).

### Reconstruire

```bash
cd ~/Documents/devel/codex/coder-rs
cargo build --bin ailiance_coder -j 4      # -j 4 pour ne pas saturer la machine
# (le lien ~/.local/bin/ailiance_coder pointe sur target/debug, mis à jour en place)
```

---

## 5. Actions restantes — côté serveur `ornith` / `vllm-mlx`

### 5.1 ✅ Boucle de répétition — pénalité de répétition (RÉSOLU)

> **Résolu** : le serveur a été mis à jour avec une pénalité de répétition par
> défaut. Un prompt auparavant piégeux se termine désormais par
> `response.completed`, et un run agentique complet via `ailiance_coder` aboutit.
> Le diagnostic ci-dessous est conservé pour référence.

**Symptôme** : sessions qui « ne répondent pas » / restent bloquées, log client en
boucle `stream disconnected - retrying (n/5)`.

**Cause (prouvée par capture SSE)** : sur certains prompts, le modèle dégénère en
**boucle de répétition** — il émet des milliers de fragments identiques (capture
réelle : 8329 `output_text.delta` finissant par `"4" "4" "4" …`) sans jamais
produire de token d'arrêt → jamais de `response.completed` → le client attend puis
retente dans le vide. Le sampling recommandé (temp 1.0 / top_p 0.95 / top_k 20)
**n'inclut aucune pénalité**, et la quantization 8-bit favorise la dégénérescence.

**Correctif (validé)** : une requête identique avec `frequency_penalty=1.0` se
**termine proprement** (`response.completed`). Comme le client n'envoie pas de
sampling, il faut fixer un **défaut serveur** (même mécanisme que
`ORNITH_DEFAULT_TEMPERATURE/TOP_P/TOP_K`) :

```bash
# dans le .env du serveur ornith, puis restart. Selon ce que le serveur expose :
ORNITH_DEFAULT_FREQUENCY_PENALTY=1.0      # style OpenAI (testé OK)
# ou
ORNITH_DEFAULT_REPETITION_PENALTY=1.1     # style vLLM
```

Toute requête `ailiance_coder` héritera alors de la pénalité → plus de boucles.

### 5.2 (Souhaitable) Ordre des événements SSE

Le serveur émet parfois le message assistant en `response.output_text.delta`
**avant** (ou sans) le `response.output_item.added` correspondant, et **sans**
`response.output_item.done` → côté client `OutputTextDelta without active item`.
Ce n'est plus fatal (§4.2) et la réponse est désormais **récupérée** côté client
(§4.4), donc **non bloquant**. Correctif propre côté serveur néanmoins recommandé :
garantir l'ordre `response.output_item.added` → `delta` → `response.output_item.done`,
et toujours terminer par `response.completed`.

### 5.3 (Souhaitable) `usage` complet dans `response.completed`

Émettre un objet `usage` complet (`input_tokens`, `output_tokens`, `total_tokens`).
Le client tolère désormais l'absence (§4.3), mais les compteurs valent 0.

### 5.4 (Optionnel) Servir le format `/models` enrichi

Pour se passer de l'entrée catalogue (§4.1) et rendre le modèle introspectable
dynamiquement, servir `GET /v1/models` au format enrichi décrit dans
[gateway-models-metadata-spec.md](gateway-models-metadata-spec.md).

---

## 6. Mitigation client optionnelle

Tant que la pénalité serveur (§5.1) n'est pas en place, chaque boucle fait perdre
plusieurs minutes en retries inutiles. On peut **échouer vite** en abaissant, dans
`[model_providers.local]` :

```toml
stream_max_retries = 1
```

À remettre à une valeur plus haute une fois le serveur corrigé (les retries
redeviennent utiles pour de vraies coupures réseau).

---

## 7. Annexe — commandes de diagnostic utiles

```bash
# Le serveur répond ?
curl -sS http://192.168.13.100:8080/v1/models

# Défauts de sampling appliqués par le serveur (requête sans params) :
curl -sS -N -X POST http://192.168.13.100:8080/v1/responses \
  -H 'Content-Type: application/json' \
  -d '{"model":"ornith-1.0-35b","input":"dis OK","stream":true,"max_output_tokens":20}' \
  | grep -aoE '"temperature":[0-9.]+|"top_p":[0-9.]+'

# Le log de la TUI (les erreurs y vont, pas à l'écran) :
tail -f ~/.ailiance_coder/log/coder-tui.log
grep -niE "panic|disconnect|without active item|missing field" ~/.ailiance_coder/log/coder-tui.log
```
