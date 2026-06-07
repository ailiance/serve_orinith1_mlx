# Plan — Documentation exhaustive des crates `coder-rs`

> **Objectif** : produire, pour chacun des **116 crates** du workspace `coder-rs`,
> une documentation décrivant le rôle de la crate, l'inventaire complet de ses
> méthodes/types (pub **et** privés), et trois diagrammes (architecture, flux,
> séquence). Finalité : permettre à l'entreprise, désormais responsable du code,
> d'en comprendre le fonctionnement en profondeur.

État : **proposé** · Auteur : EBO · Date : 2026-06-06

---

## 1. Décisions cadrées (validées avec le commanditaire)

| Décision | Choix retenu | Conséquence |
|----------|--------------|-------------|
| **Emplacement** | **Hybride** | `README.md` court dans chaque dossier de crate + doc détaillé centralisé dans `coder-rs/docs/crates/<crate>.md` |
| **Stratégie de couverture** | **Par couche de dépendances** | On documente des feuilles (couche 0) vers les binaires (couche 27). À chaque couche, le doc d'une crate peut référencer ses dépendances déjà documentées. |
| **Profondeur de l'inventaire** | **Complet (pub + privé)** | Tous les modules, types et fonctions, y compris internes. |
| **Langue** | **Français** (règle projet) | Sauf identifiants Rust et extraits de code. |
| **Diagrammes** | **Mermaid** | Rendu natif Markdown (forge / GitHub / preview). |

---

## 2. Périmètre réel

- **116 crates** membres du workspace (les dossiers `utils/` et `ext/` contiennent
  plusieurs sous-crates).
- Répartis en **28 couches de dépendances** (0 → 27).
- Livrables par crate : **2 fichiers** (README court + doc détaillé) → ~232 fichiers,
  plus 1 index global → **~233 fichiers Markdown**.

Ordre de traitement = ordre des couches (voir §6). Au sein d'une couche les crates
sont **indépendantes** → parallélisables.

---

## 3. Arborescence cible des livrables

```
coder-rs/
├── docs/
│   └── crates/
│       ├── README.md                    ← index global (table par couche)
│       ├── _TEMPLATE.md                 ← gabarit doc détaillé
│       ├── coder-utils-string.md        ← doc détaillé d'une crate
│       ├── coder-core.md
│       └── … (1 par crate)
├── utils/string/
│   └── README.md                        ← README court (rôle + pointeur)
├── core/
│   └── README.md
└── … (1 README court par dossier de crate)
```

---

## 4. Gabarits

### 4.1 README court (`<crate-dir>/README.md`)

```markdown
# <nom-crate>

> <Rôle en 1-2 phrases.>

- **Couche** : <n> · **Type** : lib | bin | proc-macro
- **Dépend de** (interne) : <liste ou "aucune">
- **Utilisée par** : <liste ou "binaire racine">

📖 Documentation détaillée : [docs/crates/<nom-crate>.md](../docs/crates/<nom-crate>.md)
```

### 4.2 Doc détaillé (`docs/crates/<crate>.md`)

```markdown
# <nom-crate>

## 1. Rôle et responsabilité
<Ce que fait la crate, pourquoi elle existe, ses frontières.>

## 2. Position architecturale
- Couche : <n>
- Dépendances internes : …
- Dépendances externes notables : …
- Crates dépendantes : …

## 3. Structure interne (modules)
<Un paragraphe par module de premier niveau.>

## 4. Inventaire complet (pub + privé)
### Types (structs / enums / traits)
| Symbole | Visibilité | Module | Rôle |
### Fonctions / méthodes
| Signature | Visibilité | Module | Rôle |

## 5. Diagramme d'architecture (modules & relations)
```mermaid
graph TD
  …
```

## 6. Diagramme de flux (flux de données/contrôle principal)
```mermaid
flowchart LR
  …
```

## 7. Diagramme de séquence (interaction clé inter-crates)
```mermaid
sequenceDiagram
  …
```

## 8. Points d'attention
<Invariants, pièges, dette, TODO observés.>
```

---

## 5. Méthode d'extraction de l'inventaire

Pour garantir l'exactitude (pas d'hallucination de symboles), l'inventaire est
extrait du code, pas deviné :

1. **Symboles** : `lsp_document_symbols` (rust-analyzer) ou tree-sitter
   (`smart-explore`) sur chaque fichier de la crate → liste structurée
   types/fonctions/visibilité/module.
2. **Signatures & visibilité** : `cargo doc --no-deps -p <crate>` (JSON via
   `--output-format json` en nightly si dispo) ou lecture ciblée des `pub`/`fn`.
3. **Graphe de dépendances** : déjà calculé (voir §6) à partir des `Cargo.toml`.
4. **Diagrammes** : déduits des modules réels + des appels inter-crates observés.

Chaque doc passe une **relecture de vérification** (agent `verifier`) :
les symboles listés existent réellement, les diagrammes Mermaid compilent.

---

## 6. Découpage en vagues (par couche de dépendances)

> Chaque vague = une ou plusieurs couches. Crates d'une même couche
> documentables **en parallèle** (sous-agents indépendants).

### Vague 1 — Fondations (couches 0–1) · 38 crates
- **L0 (29)** : coder-ansi-escape, coder-async-utils, coder-aws-auth,
  coder-backend-openapi-models, coder-bwrap, coder-collaboration-mode-templates,
  coder-execpolicy-legacy, coder-experimental-api-macros, coder-file-search,
  coder-file-watcher, coder-keyring-store, coder-process-hardening,
  coder-realtime-webrtc, coder-terminal-detection, coder-uds,
  coder-utils-absolute-path, coder-utils-cache, coder-utils-cargo-bin,
  coder-utils-elapsed, coder-utils-fuzzy-match, coder-utils-json-to-toml,
  coder-utils-pty, coder-utils-readiness, coder-utils-rustls-provider,
  coder-utils-sleep-inhibitor, coder-utils-stream-parser, coder-utils-string,
  coder-utils-template, coder-v8-poc
- **L1 (9)** : coder-apply-patch, coder-client, coder-execpolicy,
  coder-responses-api-proxy, coder-skills, coder-stdio-to-uds,
  coder-utils-home-dir, coder-utils-image, coder-utils-path

### Vague 2 — Socle protocole (couches 2–4) · 13 crates
- **L2 (2)** : coder-install-context, coder-network-proxy
- **L3 (1)** : coder-protocol
- **L4 (10)** : coder-agent-identity, coder-api, coder-code-mode,
  coder-context-fragments, coder-file-system, coder-sandboxing,
  coder-shell-command, coder-shell-escalation, coder-utils-approval-presets,
  coder-utils-output-truncation

### Vague 3 — Services intermédiaires (couches 5–8) · 17 crates
- **L5 (6)** : coder-app-server-protocol, coder-git-utils, coder-memories-read,
  coder-response-debug-context, coder-rollout-trace, coder-utils-cli
- **L6 (7)** : coder-connectors, coder-external-agent-sessions,
  coder-model-provider-info, coder-otel, coder-prompts, coder-secrets, coder-state
- **L7 (2)** : coder-agent-graph-store, coder-features
- **L8 (2)** : coder-config, coder-tools

### Vague 4 — Plateforme & extensions (couches 9–14) · 17 crates
- **L9 (4)** : coder-extension-api, coder-hooks, coder-login, coder-rmcp-client
- **L10 (4)** : coder-external-agent-migration, coder-feedback,
  coder-models-manager, coder-rollout
- **L11 (2)** : coder-model-provider, coder-thread-store
- **L12 (3)** : coder-backend-client, coder-core-skills, coder-mcp
- **L13 (2)** : coder-cloud-tasks-client, coder-core-plugins
- **L14 (2)** : coder-cloud-tasks-mock-client, **coder-core**

### Vague 5 — Extensions, serveurs & sandbox (couches 15–19) · 21 crates
- **L15 (14)** : coder-app-server-test-client, coder-app-server-transport,
  coder-cloud-config, coder-goal-extension, coder-guardian,
  coder-image-generation-extension, coder-linux-sandbox, coder-lmstudio,
  coder-memories-extension, coder-memories-write, coder-ollama,
  coder-skills-extension, coder-utils-sandbox-summary, coder-web-search-extension
- **L16 (3)** : coder-app-server-daemon, coder-arg0, coder-utils-oss
- **L17 (1)** : coder-test-binary-support
- **L18 (1)** : coder-exec-server
- **L19 (2)** : coder-mcp-server, coder-utils-plugins

### Vague 6 — Sommet & binaires (couches 20–27) · 11 crates
- **L20 (1)** : coder-plugin
- **L21 (1)** : coder-analytics
- **L22 (2)** : coder-app-server, coder-core-api
- **L23 (2)** : coder-app-server-client, coder-thread-manager-sample
- **L24 (1)** : coder-exec
- **L25 (1)** : **coder-cli**
- **L26 (1)** : **coder-tui**
- **L27 (1)** : **coder-cloud-tasks**

---

## 7. Étapes d'exécution

1. **Bootstrap** (1 fois)
   - Créer `coder-rs/docs/crates/` + `_TEMPLATE.md` + `README.md` (index vide).
   - Vérifier : `lsp_document_symbols` répond sur un fichier de coder-utils-string.
2. **Pour chaque vague (1→6)** :
   - a. Pour chaque crate de la vague (en parallèle) : extraire l'inventaire (§5),
     rédiger le doc détaillé + le README court.
   - b. Relecture de vérification (agent `verifier`) : symboles réels, Mermaid valide.
   - c. Mettre à jour l'index `docs/crates/README.md` (lignes de la vague).
   - d. **Point de contrôle** : présenter 2-3 docs échantillon de la vague pour
     validation du style/profondeur avant de continuer.
3. **Clôture**
   - Index global complet, table par couche + liens.
   - Diagramme d'architecture global (les 28 couches) dans l'index.

---

## 8. Critères de réussite (vérifiables)

- [ ] 116 docs détaillés dans `docs/crates/` + 116 README courts.
- [ ] Index `docs/crates/README.md` liste les 116 crates par couche, liens valides.
- [ ] Chaque doc contient les 8 sections du gabarit, dont **3 diagrammes Mermaid valides**.
- [ ] Inventaire vérifié : 0 symbole inexistant (échantillon contrôlé par `verifier`).
- [ ] `_TEMPLATE.md` présent et suivi par tous les docs.

---

## 9. Estimation & exécution

- Volume : ~233 fichiers. Tâche pluri-sessions.
- **Parallélisme** : au sein d'une vague, 1 sous-agent par crate (couches indépendantes).
  Recommandé : lancer chaque vague via des agents parallèles (`executor`), puis une
  passe `verifier`. Pour la fan-out massive (vague 1 = 38 crates), une **orchestration
  multi-agents** est appropriée — dire « use a workflow » / `ultracode` pour l'activer.
- **Points de contrôle** après chaque vague : éviter la dérive de qualité sur 116 crates.

## 10. Risques & parades

| Risque | Parade |
|--------|--------|
| Hallucination de symboles | Extraction LSP/tree-sitter, jamais de mémoire (§5) |
| Doc qui périme vite (inventaire privé) | README court stable + doc détaillé daté ; régénérable depuis le code |
| Diagrammes Mermaid invalides | Passe de validation à chaque vague |
| Incohérence de style sur 116 fichiers | `_TEMPLATE.md` strict + point de contrôle par vague |
| Volume écrasant | Découpage en 6 vagues, valeur livrée dès la vague 1 |
```
