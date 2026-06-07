# Analyse du projet Codex — Architecture & Outils

> Document d'analyse technique du dépôt `openai/codex`.
> Objectif : comprendre **ce qu'est le projet**, **les outils/technologies employés** et **comment l'ensemble est architecturé**.

---

## 1. Qu'est-ce que Codex ?

**Codex CLI** est un *agent de codage* développé par OpenAI qui s'exécute **localement** sur la machine de l'utilisateur. Il lit/écrit des fichiers, exécute des commandes shell (sous bac à sable), dialogue avec un modèle (via ChatGPT ou une clé API) et travaille de façon autonome sur des tâches de développement.

Le projet livre plusieurs surfaces d'usage à partir du **même cœur** :

| Surface | Commande / Point d'entrée | Usage |
|---|---|---|
| **TUI interactif** | `codex` | Interface plein écran dans le terminal (Ratatui) |
| **Mode headless** | `codex exec "<prompt>"` | Exécution non interactive / automatisation, CI |
| **Serveur MCP** | `codex mcp-server` | Expose Codex comme *outil* pour d'autres agents (MCP) |
| **App-server** | `codex app-server` | Backend JSON-RPC piloté par les IDE et les SDK |
| **SDK** | `@openai/codex-sdk`, `openai-codex` (Python) | Intégration programmatique de l'agent |
| **IDE / Desktop** | extensions VS Code/Cursor, `codex app` | Expériences éditeur et application de bureau |

> Le projet historique était écrit en TypeScript ; **l'implémentation Rust est désormais la version maintenue et l'expérience par défaut**. Le paquet npm n'est plus qu'un *wrapper* de distribution du binaire Rust natif.

---

## 2. Vue d'ensemble du dépôt

```
codex/
├── coder-rs/        # ★ Cœur du projet — workspace Cargo Rust (~110 crates)
├── codex-cli/       # Paquet npm @openai/codex (wrapper du binaire natif)
├── sdk/             # SDK officiels : typescript/, python/, python-runtime/
├── docs/            # Documentation produit (config, sandbox, auth, exec, skills…)
├── scripts/         # Scripts utilitaires (build npm, format, firewall…)
├── tools/           # Outillage interne (ex. argument-comment-lint Dylint)
├── third_party/     # Dépendances vendorisées
├── .github/         # CI/CD (workflows GitHub Actions)
├── .devcontainer/   # Environnement de dev conteneurisé
├── AGENTS.md        # Instructions agent pour le dépôt (conventions, build, tests)
├── BUILD.bazel / MODULE.bazel / defs.bzl / .bazelrc   # Build Bazel
├── flake.nix / flake.lock                              # Environnement Nix reproductible
├── justfile         # Recettes de dev (`just codex`, `just test`, `just fmt`…)
├── package.json / pnpm-workspace.yaml                  # Outillage JS repo-wide
└── Cargo.toml (dans coder-rs/)                          # Workspace Rust
```

L'essentiel de la logique vit dans **`coder-rs/`** ; tout le reste gravite autour (distribution, SDK, docs, build, CI).

---

## 3. Stack technologique

| Domaine | Outils / Technologies |
|---|---|
| **Langage principal** | **Rust** (workspace Cargo, édition récente, `rust-toolchain.toml` épinglé) |
| **Interface terminal (TUI)** | [Ratatui](https://ratatui.rs/) + crate `ansi-escape` |
| **Distribution** | npm (`@openai/codex`), Homebrew, binaires GitHub Releases, script `install.sh`/`install.ps1` |
| **Wrapper / scripts** | **Node.js ≥ 22** (ESM), **pnpm 10** (workspace), Python 3 (scripts de build/format) |
| **Build (principal)** | **Cargo** + `cargo-nextest` (tests) |
| **Build (hermétique/release)** | **Bazel** (`MODULE.bazel`, `defs.bzl`, RBE possible) |
| **Environnement reproductible** | **Nix** (`flake.nix`) |
| **Orchestration de tâches dev** | **just** (`justfile`) — pilote Cargo, Bazel, format, tests |
| **Protocole d'intégration** | **MCP** (Model Context Protocol) — client *et* serveur ; SDK `@modelcontextprotocol/sdk` |
| **API modèle** | OpenAI **Responses API** (+ proxy), providers tiers (Ollama, LM Studio, OSS) |
| **Observabilité** | OpenTelemetry (crate `otel`), `analytics` |
| **SDK** | TypeScript (tsup, jest, eslint) ; Python (uv, pyproject) |
| **Sandbox** | macOS **Seatbelt**, Linux **Landlock + seccomp** (`linux-sandbox`/`bwrap`), Windows **restricted token** |
| **Qualité / CI** | GitHub Actions, clippy, rustfmt, prettier, codespell, cargo-deny, Dylint custom |
| **Versioning / release** | `git-cliff` (`cliff.toml`), workflows `rust-release*` |

---

## 4. Architecture du cœur Rust (`coder-rs/`)

`coder-rs/` est un **workspace Cargo** regroupant une centaine de crates à responsabilité unique. On peut les ranger par familles :

### 4.1 Crates « pivots » (point d'entrée et logique)

| Crate | Rôle |
|---|---|
| **`core`** | Logique métier de l'agent : boucle de conversation, exécution d'outils, application de patchs, gestion du contexte, politiques d'exec. Pensé pour devenir une *librairie* réutilisable. |
| **`cli`** | Multitool CLI : agrège les sous-commandes (`codex`, `exec`, `mcp`, `login`, `sandbox`, `doctor`, `app`…). Point d'entrée `main.rs`. |
| **`tui`** | Interface plein écran interactive (Ratatui). |
| **`exec`** | CLI « headless » pour l'automatisation (`codex exec`). |
| **`protocol`** | Définitions du protocole (events, items, types partagés). |

### 4.2 Serveur d'application & intégrations

- **`app-server`**, `app-server-protocol`, `app-server-transport`, `app-server-daemon`, `app-server-client` — backend **JSON-RPC** consommé par les IDE et les SDK ; le schéma du protocole est vendorisé et régénérable (`just write-app-server-schema`).
- **`mcp-server`**, `codex-mcp`, `rmcp-client` — Codex en tant que **serveur MCP** (exposé à d'autres agents) *et* **client MCP** (se connecte à des serveurs MCP au démarrage).
- **`code-mode`**, `core-api`, `codex-api`, `codex-client` — surfaces d'API programmatiques.

### 4.3 Fournisseurs de modèles

- **`model-provider`**, `model-provider-info`, `models-manager` — abstraction multi-provider.
- **`ollama`**, `lmstudio`, `responses-api-proxy`, `backend-client`, `chatgpt` — connecteurs concrets (local OSS et cloud).

### 4.4 Sécurité & exécution sandboxée

| Crate | Rôle |
|---|---|
| **`sandboxing`** | Abstraction de la politique de bac à sable. |
| **`linux-sandbox`**, `bwrap`, `core/landlock.rs` | Bac à sable Linux : **Landlock** (FS) + **seccomp** (syscalls), `bubblewrap`. |
| **`windows-sandbox-rs`** | Jeton restreint Windows. |
| **`execpolicy`** / `execpolicy-legacy` | Politique d'autorisation des commandes (allow/deny). |
| **`shell-command`**, `shell-escalation`, `exec-server` | Exécution de commandes et escalade contrôlée. |
| **`process-hardening`**, `network-proxy`, `secrets`, `keyring-store` | Durcissement, contrôle réseau, gestion des secrets. |

**Politiques de sandbox exposées via `--sandbox` :** `read-only` (défaut) · `workspace-write` (écriture limitée au workspace, réseau bloqué) · `danger-full-access` (désactivé). Sur macOS = Seatbelt, Linux = Landlock/seccomp, Windows = jeton restreint.

### 4.5 État, mémoire, sessions

- **`state`** (SQLite), `thread-store`, `thread-manager-sample`, `message-history`, `rollout`, `rollout-trace` — persistance des sessions/threads et des « rollouts ».
- **`memories/`** (read/write), `ext/memories`, `context-fragments`, `context` (dans core) — mémoire long terme et gestion du contexte injecté.

### 4.6 Agents, compétences (skills), extensions

- **`core/agent/`** — registre d'agents, résolution de rôles, agents *builtins*.
- **`skills`**, `core-skills`, `ext/skills`, `prompts`, `collaboration-mode-templates` — système de **skills** (compétences) et de prompts/templates.
- **`ext/`** (`goal`, `guardian`, `image-generation`, `web-search`, `memories`, `skills`, `extension-api`) — **extensions** fonctionnelles enfichables.
- **`core-plugins`**, `plugin`, `hooks`, `connectors` — système de plugins et de **hooks** (schéma régénérable).

### 4.7 Cloud & tâches distantes

- **`cloud-tasks`**, `cloud-tasks-client`, `cloud-config`, `backend-client`, `aws-auth` — exécution/synchronisation côté cloud (lien avec *Codex Web*).
- **`agent-graph-store`**, `agent-identity`, `external-agent-sessions`, `external-agent-migration` — graphe et identité multi-agents.

### 4.8 Auth, fichiers, utilitaires

- **`login`**, `coder-rs/login` — connexion **ChatGPT** ou clé API.
- **`apply-patch`** — application de diffs/patchs proposés par le modèle.
- **`file-search`**, `file-system`, `file-watcher`, `git-utils` — accès et recherche dans l'arborescence.
- **`utils/*`** (~30 crates) — briques transverses : `pty`, `cache`, `image`, `template`, `fuzzy-match`, `stream-parser`, `home-dir`, `path-utils`, etc.

---

## 5. Flux d'exécution (runtime)

```
┌──────────────┐   spawn      ┌───────────────────────┐
│ bin/codex.js │ ───────────▶ │ binaire natif `codex`  │   (codex-cli wrapper npm)
│  (Node)      │  forward sig │  = crate `cli`         │
└──────────────┘              └───────────┬───────────┘
                                          │  sous-commande
              ┌───────────────────────────┼───────────────────────────┐
              ▼                            ▼                           ▼
          ┌────────┐                  ┌─────────┐                ┌─────────────┐
          │  tui   │   interactif     │  exec   │   headless     │ app-server  │  IDE / SDK
          └───┬────┘                  └────┬────┘                └──────┬──────┘
              └──────────────┬─────────────┴────────────────────────────┘
                             ▼
                       ┌───────────┐   prompt + contexte + outils
                       │   core    │ ─────────────────────────────▶  model-provider
                       │  (agent   │ ◀─────────────────────────────  (Responses API,
                       │   loop)   │   réponses / appels d'outils         Ollama, …)
                       └─────┬─────┘
        ┌───────────────────┼───────────────────────┐
        ▼                   ▼                        ▼
   apply-patch        shell-command            mcp / connectors
   (édite fichiers)   (exec sous SANDBOX)      (outils externes)
        │                   │
        └─── persistance ──▶ state (SQLite) / rollout / message-history
```

1. **Lancement** — `bin/codex.js` détecte la plateforme (target triple), résout le binaire natif dans le paquet `@openai/codex-<platform>` correspondant, puis le **spawn** en relayant signaux et code de sortie.
2. **Dispatch** — la crate `cli` route vers la surface choisie (`tui`, `exec`, `mcp-server`, `app-server`…).
3. **Boucle d'agent** — `core` construit le contexte (mémoire, AGENTS.md, fragments), envoie la requête au **provider de modèle**, puis interprète la réponse.
4. **Outils** — le modèle peut demander : édition de fichiers (`apply-patch`), exécution de commandes (`shell-command`, **toujours sous sandbox** selon `execpolicy`), recherche, ou appels **MCP/connecteurs**.
5. **Persistance** — sessions, threads et rollouts sont stockés (SQLite via `state`) pour la reprise et la traçabilité.

---

## 6. Distribution npm (`codex-cli/`)

- Paquet **`@openai/codex`** : ne contient quasiment que `bin/codex.js` (ESM, Node ≥ 16).
- Les binaires natifs sont publiés comme **dépendances optionnelles par plateforme** (`@openai/codex-linux-x64`, `-darwin-arm64`, `-win32-x64`, etc.).
- `scripts/build_npm_package.py` assemble le paquet ; `run_in_container.sh` / `init_firewall.sh` fournissent un mode conteneurisé.
- Le wrapper détecte aussi le gestionnaire de paquets (npm/bun) pour suggérer la bonne commande de mise à jour.

---

## 7. SDK

| SDK | Paquet | Mécanisme |
|---|---|---|
| **TypeScript** | `@openai/codex-sdk` | Enveloppe le CLI `codex` : le **spawn** et échange des **événements JSONL** via stdin/stdout. API `Codex → startThread() → thread.run()` / `runStreamed()`. Build via *tsup*, tests *jest*. |
| **Python** | `openai-codex` (`sdk/python`) | Client sync + async (`client.py`, `async_client.py`), routeur de messages, modèles typés, gestion login/sandbox/approval. Géré avec **uv**. |
| **Python-runtime** | `sdk/python-runtime` | Runtime d'exécution associé. |

Les SDK exposent la même abstraction **Thread / Turn / Items / Events** que l'app-server, permettant de piloter l'agent par programme et de réagir aux événements intermédiaires (appels d'outils, streaming, changements de fichiers).

---

## 8. Build, outillage & qualité

### Systèmes de build (trois niveaux complémentaires)
- **Cargo** — build et tests Rust au quotidien (`cargo nextest`).
- **Bazel** — builds hermétiques et **release** multi-plateforme (`bazel build //coder-rs/cli:release_binaries`), lockfile `MODULE.bazel.lock`, RBE possible.
- **pnpm** — outillage JS *repo-wide* (format prettier, schémas, SDK TS) ; workspace défini par `pnpm-workspace.yaml`.
- **Nix** (`flake.nix`) — shell de dev reproductible.

### `justfile` — recettes principales
`just codex` (run), `just exec`, `just test` (nextest + bench-smoke), `just fmt` / `fmt-check`, `just clippy` / `fix`, `just bazel-codex`, `just build-for-release`, `just mcp-server-run`, plus la régénération de schémas (`write-config-schema`, `write-app-server-schema`, `write-hooks-schema`).

### CI (`.github/workflows/`)
- **`rust-ci.yml`**, `rust-ci-full.yml`, `rust-ci-full-nextest-platform.yml` — compilation + tests Rust multi-plateforme.
- **`bazel.yml`** — build Bazel hermétique.
- **`cargo-deny.yml`** — audit des dépendances/licences.
- **`codespell.yml`** — orthographe ; **`cla.yml`** — Contributor License Agreement.
- **`rust-release*.yml`**, `python-sdk-release.yml`, `sdk.yml` — publication des binaires et SDK.
- **`issue-labeler.yml`**, `issue-deduplicator.yml`, `close-stale-contributor-prs.yml` — automatisation des issues/PR.
- Lint custom : **argument-comment-lint** (Dylint, dans `tools/`).

### Conventions
`AGENTS.md` (racine) documente les conventions de contribution, de build et de test pour les agents et les humains. Formatage piloté par `scripts/format.py` (Rust + Python + SDK), `.prettierrc.toml`, `rustfmt.toml`, `clippy.toml`.

---

## 9. Documentation produit (`docs/`)

| Fichier | Sujet |
|---|---|
| `getting-started.md` | Premier lancement, prompts, raccourcis, sessions |
| `install.md` | Installation & build depuis les sources |
| `config.md` / `example-config.md` | `config.toml` (options de configuration riches) |
| `authentication.md` | Connexion ChatGPT / clé API |
| `sandbox.md` | Modèle de bac à sable et politiques |
| `exec.md` | Mode non interactif `codex exec` |
| `execpolicy.md` | Politiques d'autorisation des commandes |
| `skills.md` / `slash_commands.md` | Système de skills et commandes slash |
| `agents_md.md` | Rôle des fichiers `AGENTS.md` |
| `contributing.md` / `CLA.md` / `license.md` | Contribution, CLA, licence |
| `open-source-fund.md` | Fonds open source |

---

## 10. Synthèse

Codex est un **monorepo polyglotte centré sur un cœur Rust modulaire** :

- **Un cœur (`core`) unique** alimente toutes les surfaces (TUI, exec, MCP, app-server, SDK), garantissant un comportement cohérent.
- **Une centaine de crates à responsabilité unique** rendent le système composable : modèles, sandbox, état, skills, extensions, cloud sont isolés et remplaçables.
- **La sécurité est de premier ordre** : toute exécution de commande passe par une politique (`execpolicy`) et un bac à sable spécifique à l'OS.
- **L'interopérabilité** repose sur **MCP** (client + serveur) et un **app-server JSON-RPC** consommé par les IDE et les SDK.
- **L'outillage** combine Cargo (dev), Bazel (release hermétique), pnpm (JS), Nix (repro) et `just` (orchestration), avec une CI GitHub Actions exhaustive.
- **La distribution** masque la complexité Rust derrière un simple `npm install -g @openai/codex`, le wrapper Node sélectionnant le binaire natif adéquat.
