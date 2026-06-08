# Spécification — métadonnées de modèles servies par la gateway (`GET /models`)

> **Type : spécification (prescriptive).** Ce document décrit le **contrat que la
> gateway Ailiance doit remplir** pour que `ailiance-coder` introspecte
> dynamiquement les capacités d'un modèle, au lieu de retomber sur des
> métadonnées de repli. À ne pas confondre avec
> [gateway-ailiance-api.md](gateway-ailiance-api.md), qui est **descriptif** (état
> observé de l'API en production au 2026-06-07).
>
> Les mots-clés **DOIT / NE DOIT PAS / DEVRAIT / PEUT** sont à interpréter au sens
> RFC 2119.

---

## 1. Objet

`ailiance-coder` sait déjà interroger une API pour découvrir les modèles et leurs
métadonnées : c'est le rôle du crate
[`coder-models-manager`](coder-models-manager.md). Le mécanisme appelle
`GET {base_url}/models` et désérialise la réponse en un catalogue typé
(`ModelsResponse`). Aucune connaissance préalable du modèle n'est nécessaire **si**
la réponse respecte le schéma riche attendu.

Aujourd'hui, la gateway expose `GET /v1/models` au **format OpenAI minimal**
(`{"id", "object", "owned_by", "status"}`). Ce format ne porte aucune capacité
(fenêtre de contexte, niveaux de raisonnement, politique de troncature…). Le
client échoue donc à enrichir le modèle et émet :

```text
Model metadata for `…` not found. Defaulting to fallback metadata; this can
degrade performance and cause issues.
```

Cette spécification définit le **format enrichi** que la gateway doit servir pour
supprimer ce repli et permettre une introspection complète.

---

## 2. Constat technique (pourquoi le format minimal ne suffit pas)

| Élément | Format OpenAI minimal (actuel) | Format attendu par le client |
|---|---|---|
| Enveloppe | `{"object":"list","data":[…]}` | `{"models":[…]}` |
| Identité du modèle | `id` | `slug` |
| Capacités (contexte, raisonnement, shell, troncature…) | **absentes** | **obligatoires / typées** |

Points de code de référence :

- Requête HTTP : `GET {base_url}/models?client_version=X.Y.Z` —
  [`coder-rs/coder-api/src/endpoint/models.rs`](../../coder-rs/coder-api/src/endpoint/models.rs#L31-L73).
- Désérialisation **stricte** en `ModelsResponse { models: Vec<ModelInfo> }` —
  [`coder-rs/protocol/src/openai_models.rs`](../../coder-rs/protocol/src/openai_models.rs#L283-L482).
- Résolution slug → métadonnées (match par plus long préfixe, sinon repli) —
  [`coder-rs/models-manager/src/manager.rs`](../../coder-rs/models-manager/src/manager.rs#L459-L478).
- Métadonnées de repli + flag `used_fallback_model_metadata` —
  [`coder-rs/models-manager/src/model_info.rs`](../../coder-rs/models-manager/src/model_info.rs#L66-L106).

> Toute clé **obligatoire** manquante fait **échouer la désérialisation de tout le
> catalogue** (et pas seulement du modèle concerné) :
> `failed to decode models response`. Le client retombe alors silencieusement sur
> le catalogue embarqué.

---

## 3. Point d'entrée

| Aspect | Valeur | Niveau |
|---|---|---|
| Méthode | `GET` | DOIT |
| Chemin | `{base_url}/models` (→ `https://gateway.ailiance.fr/v1/models`) | DOIT |
| Paramètre de requête | `?client_version=MAJOR.MINOR.PATCH` (ajouté par le client) | Le serveur PEUT l'ignorer ou s'en servir pour la négociation (§9) |
| En-tête de réponse `ETag` | empreinte du catalogue | DEVRAIT |
| `Content-Type` | `application/json` | DOIT |
| Authentification | identique au reste de la gateway (aucune aujourd'hui) | — |

Le client applique un **time-out de 5 s** sur cet appel
([`models_endpoint.rs`](../../coder-rs/model-provider/src/models_endpoint.rs#L31)),
met le résultat en **cache disque** (`models_cache.json`, TTL 300 s) et n'effectue
un nouvel appel que si le cache est périmé ou si l'`ETag` change.

---

## 4. Enveloppe de réponse

La réponse enrichie **DOIT** utiliser cette enveloppe — `models`, **pas** `data` :

```json
{ "models": [ /* ModelInfo, … */ ] }
```

Le champ `models` **DOIT** être un tableau (éventuellement vide). Le client ignore
toute autre clé de premier niveau, mais l'absence de `models` est une erreur.

---

## 5. Standard vs spécifique — vue d'ensemble

Le **seul** concept partagé avec l'API OpenAI standard est l'identité du modèle
(`id` côté OpenAI → `slug` ici). **Tout le reste est spécifique** au protocole
Coder/ailiance : ce sont précisément les champs absents du `/v1/models` minimal.

| Concept | API OpenAI standard | Contrat Coder/ailiance |
|---|---|---|
| Identifiant | `id` | `slug` *(même rôle, nom différent)* |
| Propriétaire / type | `owned_by`, `object`, `created` | **non utilisés** (ignorés s'ils sont présents) |
| Enveloppe | `data` | `models` |
| Fenêtre de contexte | — | `context_window`, `max_context_window` |
| Compaction automatique | — | `auto_compact_token_limit`, `effective_context_window_percent` |
| Raisonnement | — | `supported_reasoning_levels`, `default_reasoning_level`, `supports_reasoning_summaries`, `default_reasoning_summary` |
| Outillage shell / patch / web | — | `shell_type`, `apply_patch_tool_type`, `web_search_tool_type`, `experimental_supported_tools`, `supports_search_tool`, `supports_parallel_tool_calls`, `tool_mode` |
| Troncature des sorties d'outils | — | `truncation_policy` |
| Modalités d'entrée | — | `input_modalities` |
| Verbosité | — | `support_verbosity`, `default_verbosity` |
| Tiers de service / vitesse | — | `service_tiers`, `default_service_tier`, `additional_speed_tiers` |
| Présentation UI | — | `display_name`, `description`, `visibility`, `priority`, `availability_nux`, `upgrade` |
| Prompt système | — | `base_instructions`, `model_messages` |

---

## 6. Schéma `ModelInfo`

**Obligatoire** = pas d'attribut `#[serde(default)]` côté client : la **clé** doit
être présente (sa valeur peut être `null` si le type est nullable). **Optionnel**
= la clé peut être omise, le client applique un défaut.

### 6.1 Champs obligatoires

| Champ | Type JSON | Nullable | Rôle |
|---|---|:---:|---|
| `slug` | string | non | Identifiant du modèle. **DOIT** correspondre à l'alias (`id`) de `/v1/models`. |
| `display_name` | string | non | Nom affiché dans le sélecteur. |
| `description` | string \| null | oui | Description courte (UI). |
| `supported_reasoning_levels` | array<ReasoningEffortPreset> | non | Niveaux de raisonnement proposés (`[]` si le modèle ne raisonne pas). |
| `shell_type` | enum `ConfigShellToolType` | non | Type d'outil shell exposé (voir §8). |
| `visibility` | enum `ModelVisibility` | non | Visibilité dans le sélecteur (voir §8). |
| `supported_in_api` | bool | non | Le modèle est utilisable hors session ChatGPT. **DOIT** valoir `true` pour la gateway. |
| `priority` | int | non | Ordre de tri (plus petit = plus haut). |
| `availability_nux` | ModelAvailabilityNux \| null | oui | Message d'onboarding ; `null` si aucun. |
| `upgrade` | ModelInfoUpgrade \| null | oui | Modèle de remplacement recommandé ; `null` si aucun. |
| `base_instructions` | string | non | **Prompt système de base.** Voir l'avertissement §6.4. |
| `supports_reasoning_summaries` | bool | non | Le modèle émet des résumés de raisonnement. |
| `support_verbosity` | bool | non | Le modèle accepte le paramètre `verbosity`. |
| `default_verbosity` | enum `Verbosity` \| null | oui | Verbosité par défaut ; `null` si non géré. |
| `apply_patch_tool_type` | enum `ApplyPatchToolType` \| null | oui | Variante de l'outil apply-patch ; `null` si non géré. |
| `truncation_policy` | TruncationPolicyConfig | non | Politique de troncature des sorties d'outils. |
| `supports_parallel_tool_calls` | bool | non | Appels d'outils parallèles autorisés. |
| `experimental_supported_tools` | array<string> | non | Outils expérimentaux activés (`[]` par défaut). |

### 6.2 Champs optionnels (défaut appliqué si absents)

| Champ | Type JSON | Défaut client | Rôle |
|---|---|---|---|
| `default_reasoning_level` | enum `ReasoningEffort` | *(absent)* | Effort de raisonnement appliqué si non choisi. |
| `context_window` | int | *(absent → 272000 en repli)* | Fenêtre de contexte effective (tokens). |
| `max_context_window` | int | *(absent)* | Plafond pour les overrides de config. |
| `auto_compact_token_limit` | int | dérivé (90 % du contexte) | Seuil de compaction automatique. |
| `effective_context_window_percent` | int | `95` | % du contexte réellement utilisable pour l'entrée. |
| `input_modalities` | array<enum `InputModality`> | `["text","image"]` | Modalités d'entrée acceptées. |
| `default_reasoning_summary` | enum `ReasoningSummary` | `auto` | Niveau de résumé de raisonnement par défaut. |
| `web_search_tool_type` | enum `WebSearchToolType` | `text` | Type d'outil de recherche web. |
| `supports_search_tool` | bool | `false` | Outil de recherche disponible. |
| `supports_image_detail_original` | bool | `false` | Gère le détail d'image `original`. |
| `service_tiers` | array<ModelServiceTier> | `[]` | Tiers de service (ex. `fast`/`priority`). |
| `default_service_tier` | string | *(absent)* | Tier de service par défaut. |
| `additional_speed_tiers` | array<string> | `[]` | *(déprécié)* tiers de vitesse — préférer `service_tiers`. |
| `model_messages` | ModelMessages | *(absent)* | Gabarit d'instructions/personnalité (voir §7.5). |
| `tool_mode` | enum `ToolMode` | *(absent)* | Mode d'outillage (`direct`/`code_mode`…). Valeur inconnue → ignorée. |
| `multi_agent_version` | enum `MultiAgentVersion` | *(absent)* | Version multi-agents. Valeur inconnue → ignorée. |
| `auto_review_model_override` | string | *(absent)* | Modèle alternatif pour l'auto-review. |

### 6.3 Champ interne — NE DOIT PAS être envoyé

- `used_fallback_model_metadata` : marqueur **interne** au client
  (`skip_serializing` / `skip_deserializing`). Toute valeur transmise est ignorée.

### 6.4 ⚠️ Cas particulier : `base_instructions`

`base_instructions` est le **prompt système réellement utilisé** par l'agent
lorsque le modèle est résolu depuis le catalogue distant
([manager.rs:468-473](../../coder-rs/models-manager/src/manager.rs#L468-L473)).
Conséquences :

- La gateway **NE DOIT PAS** renvoyer une chaîne vide ou un prompt générique : cela
  **remplacerait** le prompt soigné embarqué dans le client et dégraderait
  fortement le comportement de l'agent.
- Si la gateway n'a pas d'opinion sur le prompt, elle **DEVRAIT** renvoyer
  **verbatim** le prompt de base canonique que le client embarque
  ([`coder-rs/models-manager/prompt.md`](../../coder-rs/models-manager/prompt.md)).
- Alternative : l'opérateur peut neutraliser ce champ côté client via
  `base_instructions` dans le `config.toml` (override appliqué par
  [`with_config_overrides`](../../coder-rs/models-manager/src/model_info.rs#L55-L60)),
  auquel cas la valeur servie par la gateway est écrasée.

---

## 7. Sous-objets

### 7.1 `ReasoningEffortPreset`
```json
{ "effort": "medium", "description": "Équilibre vitesse/qualité" }
```
`effort` : enum `ReasoningEffort` (§8). `description` : string.

### 7.2 `TruncationPolicyConfig`
```json
{ "mode": "tokens", "limit": 10000 }
```
`mode` : `"bytes"` ou `"tokens"`. `limit` : entier (≥ 0).

### 7.3 `ModelServiceTier`
```json
{ "id": "priority", "name": "Fast", "description": "Traitement prioritaire" }
```

### 7.4 `ModelAvailabilityNux` / `ModelInfoUpgrade`
```json
{ "message": "Essayez ce modèle pour le code." }
{ "model": "ailiance-coder-pro", "migration_markdown": "…" }
```

### 7.5 `ModelMessages` (optionnel, personnalité)
```json
{
  "instructions_template": "…{{ personality }}…",
  "instructions_variables": {
    "personality_default": "",
    "personality_friendly": "…",
    "personality_pragmatic": "…"
  }
}
```
Le client n'active la personnalité que si `instructions_template` contient le
marqueur `{{ personality }}` **et** que les trois variables sont présentes.

---

## 8. Énumérations (valeurs autorisées, en minuscules)

| Enum | Valeurs JSON |
|---|---|
| `ReasoningEffort` | `none`, `minimal`, `low`, `medium`, `high`, `xhigh` |
| `ReasoningSummary` | `auto`, `concise`, `detailed`, `none` |
| `Verbosity` | `low`, `medium`, `high` |
| `InputModality` | `text`, `image` |
| `ModelVisibility` | `list` (visible), `hide`, `none` |
| `ConfigShellToolType` | `default`, `local`, `unified_exec`, `disabled`, `shell_command` |
| `ApplyPatchToolType` | `freeform` |
| `WebSearchToolType` | `text`, `text_and_image` |
| `TruncationMode` | `bytes`, `tokens` |
| `ToolMode` | `direct`, `code_mode`, `code_mode_only` |
| `MultiAgentVersion` | `disabled`, `v1`, `v2` |

> Pour `tool_mode` et `multi_agent_version`, une valeur **inconnue** est traitée
> comme **absente** (tolérance d'évolution), pas comme une erreur. Les autres
> enums **DOIVENT** respecter strictement les valeurs ci-dessus.

---

## 9. Cohabitation avec `/v1/models` OpenAI (négociation)

Le même chemin `/v1/models` sert aujourd'hui le format OpenAI minimal, attendu par
les clients OpenAI génériques. Pour ne pas les casser, la gateway **DEVRAIT**
distinguer les deux formats. Trois stratégies, par ordre de préférence :

1. **Négociation sur `client_version`** *(recommandée)* — le client Coder ajoute
   toujours `?client_version=X.Y.Z`. La gateway renvoie le format enrichi
   (`{"models":[…]}`) **lorsque ce paramètre est présent**, et le format OpenAI
   (`{"object":"list","data":[…]}`) sinon. Transparent, aucun changement client.
2. **En-tête `Accept` dédié** — ex. `Accept: application/vnd.coder.models+json`.
   Plus explicite, mais nécessiterait un ajout côté client (non présent
   aujourd'hui).
3. **Chemin distinct** — ex. `GET /v1/coder/models`. Impose de pointer le
   `base_url` du provider ailiance vers ce préfixe ; plus intrusif.

La stratégie **1** est la seule qui fonctionne **sans modifier le client**.

---

## 10. Réutiliser ce que la gateway sait déjà

La gateway **connaît déjà** la fenêtre de contexte par alias : elle l'expose dans
l'en-tête `x-ailiance-context-window` des réponses `/chat/completions`
(cf. [gateway-ailiance-api.md](gateway-ailiance-api.md#en-têtes-dextension-x-ailiance-)).
Cette même valeur **DEVRAIT** alimenter `context_window` (et `max_context_window`)
du `ModelInfo`. De même, le mapping alias → modèle de base permet de dériver
`display_name`, `description` et `priority` sans saisie manuelle.

---

## 11. Profil minimal viable

Charge utile minimale (uniquement les champs obligatoires) pour qu'un alias soit
reconnu **sans repli** :

```json
{
  "models": [
    {
      "slug": "ailiance-coder-pro",
      "display_name": "Ailiance Coder Pro",
      "description": "Qwen3-Coder-30B-A3B (MLX 4bit).",
      "supported_reasoning_levels": [],
      "shell_type": "shell_command",
      "visibility": "list",
      "supported_in_api": true,
      "priority": 10,
      "availability_nux": null,
      "upgrade": null,
      "base_instructions": "<<< prompt de base canonique, cf. §6.4 >>>",
      "supports_reasoning_summaries": false,
      "support_verbosity": false,
      "default_verbosity": null,
      "apply_patch_tool_type": null,
      "truncation_policy": { "mode": "tokens", "limit": 10000 },
      "supports_parallel_tool_calls": true,
      "experimental_supported_tools": []
    }
  ]
}
```

> Sans `context_window`, le client applique son **repli de 272000 tokens**, ce qui
> peut être faux. Pour `ailiance-coder-pro` (262144), il **DEVRAIT** être fourni
> explicitement — voir §12.

---

## 12. Exemple recommandé (enrichi) — `ailiance-coder-pro`

```json
{
  "models": [
    {
      "slug": "ailiance-coder-pro",
      "display_name": "Ailiance Coder Pro",
      "description": "Qwen3-Coder-30B-A3B-Instruct (MLX 4bit), 262k contexte.",
      "default_reasoning_level": "medium",
      "supported_reasoning_levels": [
        { "effort": "low",    "description": "Rapide" },
        { "effort": "medium", "description": "Équilibré" },
        { "effort": "high",   "description": "Approfondi" }
      ],
      "shell_type": "shell_command",
      "visibility": "list",
      "supported_in_api": true,
      "priority": 10,
      "availability_nux": null,
      "upgrade": null,
      "base_instructions": "<<< prompt de base canonique, cf. §6.4 >>>",
      "supports_reasoning_summaries": false,
      "default_reasoning_summary": "auto",
      "support_verbosity": false,
      "default_verbosity": null,
      "apply_patch_tool_type": "freeform",
      "web_search_tool_type": "text",
      "truncation_policy": { "mode": "tokens", "limit": 10000 },
      "supports_parallel_tool_calls": true,
      "supports_image_detail_original": false,
      "context_window": 262144,
      "max_context_window": 262144,
      "effective_context_window_percent": 95,
      "input_modalities": ["text"],
      "experimental_supported_tools": [],
      "service_tiers": [],
      "supports_search_tool": false
    }
  ]
}
```

---

## 13. Prérequis côté client (hors périmètre gateway)

Même format parfait, le client n'interroge `/models` que si le provider est
**éligible au rafraîchissement distant**
([manager.rs:314-316](../../coder-rs/models-manager/src/manager.rs#L314-L316)) :

```rust
async fn should_refresh_models(&self) -> bool {
    self.endpoint_client.uses_coder_backend().await
        || self.endpoint_client.has_command_auth()
}
```

Un provider à simple clé statique (`AILIANCE_CODER_API_KEY = "NOKey"`) ne remplit
ni l'une ni l'autre condition → le catalogue distant **n'est jamais chargé** et le
client se contente du catalogue embarqué. Pour activer l'introspection, le
provider `ailiance` **DOIT** déclarer une `auth` de type `command` dans le
`config.toml` (même un jeton fictif), ce qui rend `has_command_auth()` vrai.

> Ce point relève de la configuration du client, pas de la gateway, mais il
> conditionne l'effet de cette spécification.

---

## 14. Critères d'acceptation (vérifiables)

1. `GET https://gateway.ailiance.fr/v1/models?client_version=0.0.0` renvoie
   `{"models":[…]}` (et non `{"object":"list","data":[…]}`).
2. Chaque entrée contient **tous** les champs obligatoires du §6.1 ; les enums
   respectent le §8.
3. La réponse se **désérialise** sans erreur en `ModelsResponse` (test :
   `serde_json::from_slice::<ModelsResponse>` ne renvoie pas
   `failed to decode models response`).
4. Pour `ailiance-coder-pro`, `context_window == 262144`.
5. En sélectionnant `ailiance-coder-pro` dans le client (provider configuré avec
   refresh distant, §13), **aucun** avertissement
   « Model metadata for … not found » n'est émis.
6. *(Si négociation §9-1 retenue)* sans `client_version`, `/v1/models` renvoie
   toujours le format OpenAI minimal inchangé.

---

## 15. Annexe — correspondance champ ↔ code

| Élément | Fichier |
|---|---|
| Struct `ModelInfo`, `ModelsResponse`, enums | [`coder-rs/protocol/src/openai_models.rs`](../../coder-rs/protocol/src/openai_models.rs#L283-L482) |
| Appel HTTP `GET /models`, décodage strict | [`coder-rs/coder-api/src/endpoint/models.rs`](../../coder-rs/coder-api/src/endpoint/models.rs#L40-L73) |
| Refresh, cache, TTL, ETag | [`coder-rs/models-manager/src/manager.rs`](../../coder-rs/models-manager/src/manager.rs#L268-L380) |
| Résolution slug → `ModelInfo` (préfixe + repli) | [`coder-rs/models-manager/src/manager.rs`](../../coder-rs/models-manager/src/manager.rs#L422-L478) |
| Métadonnées de repli + flag | [`coder-rs/models-manager/src/model_info.rs`](../../coder-rs/models-manager/src/model_info.rs#L66-L106) |
| Overrides de config | [`coder-rs/models-manager/src/model_info.rs`](../../coder-rs/models-manager/src/model_info.rs#L23-L63) |
| Émission de l'avertissement | [`coder-rs/core/src/session/turn_context.rs`](../../coder-rs/core/src/session/turn_context.rs#L823-L836) |
| Enums `ReasoningSummary` / `Verbosity` / `ServiceTier` | [`coder-rs/protocol/src/config_types.rs`](../../coder-rs/protocol/src/config_types.rs#L47-L79) |
| Enum `MultiAgentVersion` | [`coder-rs/protocol/src/protocol.rs`](../../coder-rs/protocol/src/protocol.rs#L2763-L2767) |

---

*Spécification rédigée le 2026-06-07. Schéma dérivé de `ModelInfo` à cette date ;
en cas d'évolution du struct côté `coder-rs`, mettre à jour les §6 et §8 dans le
même changement.*
