# Plan — Fork Rust-only de Codex sur une API compatible OpenAI, rebrandé + doc exhaustive

## Context

Le dépôt actuel (`openai/codex`) est un monorepo polyglotte : un cœur Rust (`codex-rs/`, **123 crates / 2098 fichiers `.rs`**) entouré d'un wrapper npm (`codex-cli/`), de SDK (`sdk/`), et de plusieurs systèmes de build (Bazel, Nix, pnpm).

L'objectif est de **forker** ce projet pour en faire un agent de codage **100 % Rust** :
1. **Retirer tout le non-Rust** (npm, SDK, Bazel, Nix, pnpm) — garder les 123 crates Rust intacts.
2. **Repointer l'API modèle** vers un **endpoint compatible OpenAI** (même wire `Responses`, donc essentiellement de la configuration : `base_url`, `env_key`, headers ; sans login ChatGPT).
3. **Rebrander** le projet (nom du binaire, préfixe des crates, dossier de config `~/.codex`, variables d'env, chaînes produit, URLs OpenAI).
4. Produire une **documentation exhaustive par fichier** (rôle de chaque `.rs`) + une **doc détaillée de l'API modèle**.

Le tout est livré sur une **nouvelle branche**. Décisions validées avec l'utilisateur : endpoint compatible OpenAI · garder tout le Rust · doc par-fichier exhaustive · rebrander.

> **Note d'ampleur** : la doc « par fichier » sur 2098 fichiers est un livrable volumineux. Ce plan la structure de façon exécutable (un Markdown par crate, une ligne/entrée par fichier, + deep-dives prose pour les fichiers clés) afin que l'exhaustivité reste navigable.

---

## Pré-requis & vérifications initiales

- **Licence** : Apache-2.0 (`LICENSE`) → fork autorisé. Conserver `LICENSE`, `NOTICE` et les en-têtes ; ajouter une mention du fork dans `NOTICE`.
- **Toolchain** : respecter `codex-rs/rust-toolchain.toml`. Vérifier que `codex-rs/` compile en standalone avec Cargo seul (sans Bazel) : `cd codex-rs && cargo build` avant toute modification (baseline).
- Conventions de build/test : voir `AGENTS.md` (racine) — format via `scripts/format.py`, tests via `cargo nextest`.

---

## Conventions de travail (CLAUDE.md + skills `.claude`)

> ⚠️ **Avertissement** : le `CLAUDE.md` présent à la racine décrit le projet **Gitrust** (forge sur `rustwarden-core`), **pas** ce fork de Codex. Ses règles **Gitrust-spécifiques NE s'appliquent PAS** ici : framework boundary `rustwarden-core`, `gitrust-*`, ssh-guard, SSR headless, DaisyUI/Tailwind, PostgreSQL/sqlx, CI Dagger, sécurité ANSSI PA-074. À cadrer : faut-il remplacer ce `CLAUDE.md` par un fichier propre au fork ? (cf. questions ouvertes). En revanche, ses **règles génériques ci-dessous s'appliquent** et gouvernent l'exécution.

**Règles génériques retenues (de CLAUDE.md) :**
1. **Emplacement des plans** : les plans vivent dans **`docs/plans/`**, versionnés avec le code — jamais laissés dans `~/.claude/plans/`. → **Première action après approbation** : copier ce plan vers `docs/plans/fork-ailiance-coder.md`, supprimer l'original sous `~/.claude/plans/`, puis ne référencer que la version `docs/plans/`.
2. **Git en lecture seule par défaut** : aucun `git add/commit/push/branch/PR/reset/stash` sans demande explicite. La **création de la branche** (Phase 0) n'est lancée qu'avec l'accord explicite de l'utilisateur ; sinon, laisser les modifications en working tree.
3. **Langue** : tout `docs/`, `*.md`, plans et messages de commit en **français**. Seule exception : les **doc comments Rust** (`///`, `//!`) en **anglais**. → la doc de la Phase 4 est rédigée en français ; les interfaces extraites citent la signature Rust telle quelle.
4. **Conventions rustdoc** (si l'on ajoute/édite des doc comments lors des Phases 2-3) : tout item `pub` documenté ; 1ʳᵉ ligne = résumé une phrase (3ᵉ pers. présent) ; `# Errors` obligatoire pour tout `Result` ; `# Safety` sur tout `unsafe fn` ; liens intra-doc `` [`Type`] ``. Vérif : `RUSTDOCFLAGS="-D warnings -D rustdoc::broken-intra-doc-links" cargo doc --workspace --no-deps` et `cargo test --doc`.
5. **Garde-fous comportementaux** (§1-4 CLAUDE.md) : expliciter les hypothèses, simplicité d'abord, **changements chirurgicaux** (ne toucher que ce qui est requis — crucial vu l'ampleur du rename), exécution dirigée par des critères vérifiables.

**Skills `.claude` applicables :**
- **`gherkin-tdd`** (projet) : plans BDD-ready découpés en tranches, **TDD outside-in** (red-green-refactor), aucun code sans test rouge qui le réclame. → S'applique surtout à la **Phase 2** (changement de comportement : provider compatible OpenAI) : écrire d'abord un test (ex. la résolution du provider par défaut renvoie l'endpoint Ailiance avec `requires_openai_auth=false`, lecture de la clé via env), puis implémenter. Le **rename (Phase 3)** et la **suppression du non-Rust (Phase 1)** sont mécaniques : critère de succès = `cargo build --workspace` + `cargo nextest` verts (pas de TDD nécessaire).
- **`rust`, `tdd`** (projet) : dossiers présents mais **vides** (placeholders sans `SKILL.md`) — rien à appliquer ; à signaler.
- **`pedagogie` / `diataxis`** (global) : la doc Phase 4 est en mode **Reference** (Diátaxis) ; le guide de configuration de `model-api.md` est un **How-to** distinct. Ne pas mélanger les modes.
- **`migration-cherry-pick`** (global) : pertinente comme garde-fou de **migration/refactor de grande ampleur** (le rename codex→coder) — valider avant/pendant/après chaque vague de renommage.

---

## Phase 0 — Branche & baseline

1. **Plan dans le dépôt** (règle CLAUDE.md) : copier ce plan vers `docs/plans/fork-ailiance-coder.md` et supprimer l'original `~/.claude/plans/…`. Source de vérité unique.
2. **Branche** : la créer (`git checkout -b fork/ailiance-coder-rebrand`) **uniquement sur accord explicite** de l'utilisateur (git non-autonome). Sinon, travailler en working tree.
3. Établir la baseline verte : `cd codex-rs && cargo build --workspace` puis `cargo nextest run --no-fail-fast` (état avant suppression). Noter les crates nécessitant une feature/outil externe.
4. **Aucun commit automatique** : laisser les modifications en working tree ; l'utilisateur décide quand committer.

---

## Phase 1 — Retirer le non-Rust

Supprimer les artefacts non-Rust et de build alternatif, **sans toucher à `codex-rs/`** (qui se construit avec Cargo seul) :

- **Distribution npm** : `codex-cli/` (wrapper `bin/codex.js`, `package.json`).
- **SDK** : `sdk/` (typescript, python, python-runtime).
- **Build Bazel** : `BUILD.bazel`, `MODULE.bazel`, `MODULE.bazel.lock`, `defs.bzl`, `.bazelrc`, `.bazelversion`, `.bazelignore`, `rbe.bzl`, `workspace_root_test_launcher.*`, ainsi que les `BUILD.bazel` internes à `codex-rs/` (ex. `codex-rs/BUILD.bazel`) — Cargo n'en dépend pas.
- **Nix** : `flake.nix`, `flake.lock`, `default.nix` (racine + `codex-rs/default.nix`).
- **pnpm / JS repo-wide** : `package.json` (racine), `pnpm-workspace.yaml`, `pnpm-lock.yaml`, `.npmrc`, `.prettierrc.toml`, `.prettierignore`, `.markdownlint-cli2.yaml`.
- **CI couplée** : élaguer `.github/workflows/` — retirer `bazel.yml`, `sdk.yml`, `python-sdk-release.yml`, `v8-canary.yml`, `rusty-v8-release.yml`, et adapter les `rust-*` (voir Phase 5).
- **Outillage spécifique** : `tools/` (ex. `argument-comment-lint` Dylint — conserver seulement s'il reste utile au lint Rust ; sinon retirer la cible Bazel associée).
- Adapter le `justfile` : retirer les recettes `bazel-*`, `bench`, SDK ; garder `codex`, `exec`, `test`, `fmt`, `clippy`.

**Garde-fou** : après suppression, re-vérifier `cargo build --workspace` depuis `codex-rs/`. Tout crate qui dépendait d'un `build.rs` invoquant un outil externe (ex. génération de schéma) doit être identifié et, si besoin, son `build.rs` ajusté.

---

## Phase 2 — Repointer l'API vers un endpoint compatible OpenAI

L'API reste le wire **`Responses`** (`WireApi::Responses` est l'unique variante — `model-provider-info/src/lib.rs:53`). Aucun nouveau protocole à écrire ; on change le **provider par défaut** et on **découple l'auth ChatGPT**.

1. **Définir le provider par défaut** dans `codex-rs/model-provider-info/src/lib.rs` :
   - S'appuyer sur le constructeur existant `create_openai_provider(base_url)` (`:319`) comme modèle pour créer un nouveau built-in pointant vers l'endpoint cible.
   - Champs clés de `ModelProviderInfo` (`:85`) à fixer : `base_url` (endpoint compatible), `env_key` (ex. `AGENT_API_KEY`), `wire_api = Responses`, `requires_openai_auth = false` (saute l'écran de login ChatGPT ; la clé vient de la variable d'env — cf. doc du champ `:128-133`), `http_headers`/`env_http_headers` si l'endpoint exige des en-têtes spécifiques.
   - L'enregistrer dans `create_built_in_model_providers(...)` (~`:412`) et en faire l'entrée par défaut.
2. **Provider par défaut de la config** : ajuster la résolution du provider par défaut dans `codex-rs/core/src/config/mod.rs` (la valeur `"openai"` est codée en dur, ex. `:3037`) → pointer vers le nouvel id de provider.
3. **Découpler ChatGPT / auth OpenAI** :
   - `requires_openai_auth = false` sur le provider par défaut évite l'écran de login. Vérifier les chemins qui forcent l'auth OpenAI (`codex-rs/login/`, usages de `requires_openai_auth` dans `core/src/config`).
   - Décider du sort du crate `chatgpt` et de `CHATGPT_CODEX_BASE_URL` (`model-provider-info/src/lib.rs:37`) : conservés mais non-défaut, ou retirés si l'on veut couper toute référence ChatGPT.
4. **Clé API & base URL configurables** : documenter que l'utilisateur fournit `base_url` via `config.toml` (clé `model_providers`) et la clé via la variable d'env `env_key`. Le client lit ces valeurs ; le chemin HTTP (`core/src/client.rs`, endpoint `/responses` `:147`) reste inchangé.
5. **Auth alternative (optionnel)** : si l'endpoint utilise un bearer statique, le champ `experimental_bearer_token` (`:100`) ou `auth` (command-backed, `:102`) couvrent déjà ce besoin — pas de code à écrire.

> Si plus tard l'API cible n'était PAS compatible Responses, il faudrait un nouveau `WireApi` + un module endpoint dans `codex-api/src/endpoint/` + traduction requête/réponse/SSE dans `core/src/client.rs`. **Hors périmètre ici** (choix : compatible OpenAI).

---

## Phase 3 — Rebranding (décisions validées)

**Nom produit : `ailiance_coder`.** Deux jetons de remplacement distincts + une marque produit :
- **`codex` → `coder`** pour les **noms de crates et imports** (`codex-core` → `coder-core`, `codex_core` → `coder_core`).
- **`openai` → `ailiance`** pour les **chaînes/identifiants de provider** (`OPENAI_PROVIDER_ID` "openai" → "ailiance", `create_openai_provider` → `create_ailiance_provider`, etc.).
- **Marque produit `ailiance_coder`** pour le binaire, le dossier de config et la variable d'env.

> ⚠️ Renommage de crate massif : remplacer `codex` par `coder` touche **les 123 crates et ~2098 fichiers** (`use codex_*`, `Cargo.toml`, noms de dossiers). À mener comme une opération mécanique scriptée et vérifiée, crate par crate, en gardant le workspace compilable.

1. **Table de correspondance (livrable obligatoire)** : produire `docs/reference/crate-rename-map.md` — un tableau **ancien nom → nouveau nom** pour chaque crate et chaque dossier renommé (ex. `codex-core` → `coder-core`, dossier `codex-rs/codex-api` → `coder-rs/coder-api`), pour traçabilité ultérieure. Le générer à partir de la liste des membres de `Cargo.toml` avant de renommer.

2. **Renommage des crates `codex-*` → `coder-*`** :
   - Champ `name`/`package.name` de chaque `Cargo.toml`, dépendances `codex-* = { path = ... }` dans tous les `Cargo.toml`, et les `members` du workspace `codex-rs/Cargo.toml`.
   - Tous les imports : `use codex_xxx` → `use coder_xxx`, `codex_xxx::` → `coder_xxx::` (le nom de crate Rust transforme `-` en `_`).
   - Noms de **dossiers** contenant `codex` : `codex-rs/` → `coder-rs/`, et crates `codex-api`, `codex-mcp`, `codex-client`, `codex-backend-openapi-models`, `codex-experimental-api-macros` → préfixe `coder-`.
   - Après chaque vague : `cargo build --workspace` doit rester vert.

3. **Binaire** : `cli/Cargo.toml` → `[[bin]] name = "codex"` (`:9`) devient `ailiance_coder`. Vérifier `arg0/src/lib.rs` (dispatch multi-call selon `argv[0]` — adapter les noms attendus).

4. **Dossier de config & env** : `utils/home-dir/src/lib.rs` — `CODEX_HOME` / `~/.codex` (`:6-46`) → `AILIANCE_CODER_HOME` / `~/.ailiance_coder`. Recenser et remplacer toutes les variables `CODEX_*` (ex. `CODEX_MANAGED_BY_*`) via `grep -rn "CODEX_" .` → préfixe `AILIANCE_CODER_`.

5. **Provider & URLs (`openai` → `ailiance`)** : dans `model-provider-info/src/lib.rs` :
   - `OPENAI_PROVIDER_NAME`/`OPENAI_PROVIDER_ID` ("OpenAI"/"openai") → "Ailiance"/"ailiance" ; `create_openai_provider` → `create_ailiance_provider`.
   - **`CHATGPT_CODEX_BASE_URL` → `AILIANCE_CODER_BASE_URL`** (`:37`), pointant vers l'endpoint compatible cible.
   - Remplacer les références `chatgpt.com`, `api.openai.com`, `developers.openai.com`, `OpenAI`, le user-agent → équivalents Ailiance. Localiser : `grep -rni "openai\|chatgpt" --include=*.rs`.
   - Le crate `chatgpt` est **conservé** (non-défaut) ; ses constantes/URLs sont rebrandées en `AILIANCE_CODER_BASE_URL` / `ailiance`.

6. **Docs & méta** : `README.md`, `docs/`, `SECURITY.md`, `CHANGELOG.md`, `cliff.toml`, `announcement_tip.toml`, en-têtes, bandeaux/aide du TUI. Mettre à jour `NOTICE` pour indiquer le fork (attribution Apache-2.0) et le nouveau nom.

---

## Phase 4 — Documentation exhaustive (par fichier + API)

**Forme retenue (validée) : 1 Markdown par crate, avec un tableau par fichier listant rôle + interfaces publiques.** Arborescence `docs/reference/` miroir des crates. **Rédaction en français** (règle CLAUDE.md) ; seules les **signatures Rust** des interfaces sont citées telles quelles (le code reste en anglais). Mode **Reference** (Diátaxis), distinct du How-to de configuration.

1. **Index** : `docs/reference/README.md` — table des 123 crates regroupés par famille (cf. `docs/architecture-analyse.md` déjà présent), avec lien vers chaque doc de crate + statut de complétude.

2. **Un Markdown par crate** : `docs/reference/<crate>.md`, structure standardisée :
   - **En-tête** : nom du crate, rôle (1 paragraphe), type (lib/bin), dépendances workspace (`codex-*`), point d'entrée (`lib.rs`/`main.rs`).
   - **Tableau par fichier** — une ligne par `.rs` du crate :

     | Fichier | Rôle | Interfaces publiques |
     |---|---|---|
     | `src/client.rs` | Construit et envoie les requêtes Responses | `struct ModelClient`, `fn stream(...) -> Result<ResponseStream>`, `fn responses_websocket_enabled() -> bool` |

     La colonne **Interfaces publiques** liste les items `pub` exportés (struct/enum/trait/fn pub) avec leur **signature** (nom + types principaux), pas l'implémentation. Les fichiers `*_tests.rs` sont marqués « tests » sans détailler les interfaces.
   - **Deep-dive** (prose) pour les fichiers structurants du crate : invariants, flux, points d'extension. Au minimum pour : `core/src/client.rs`, `core/src/codex_thread.rs`, `core/src/agent/`, `model-provider-info/src/lib.rs`, `cli/src/main.rs`, `config/src` & `core/src/config/mod.rs`.

3. **Doc API modèle détaillée** : `docs/reference/model-api.md` — pièce maîtresse :
   - Le wire `Responses` : forme de `ResponsesApiRequest` (`codex-api`), endpoint `/responses` (`core/src/client.rs:147`), flux SSE (`codex-api/src/sse/`), parsing des `ResponseEvent` (`codex-api/src/common.rs:72`).
   - Sérialisation des outils : `create_tools_json_for_responses_api` (crate `tools`).
   - Le `ModelProviderInfo` (tous les champs, `:85-137`), la sélection de provider, l'auth (`codex-api/src/auth.rs` — `trait AuthProvider`, `model-provider/src/`), retries/timeouts.
   - **Guide de configuration** : brancher un endpoint compatible OpenAI via `config.toml` (`model_providers`) + variable d'env (résultat de la Phase 2).

4. **Méthode d'extraction des interfaces** : pour chaque crate, recenser les items publics par `grep -n "^\s*pub \(fn\|struct\|enum\|trait\|type\|const\)" <crate>/src/**/*.rs` (puis lecture ciblée pour les signatures complètes). Exploration par **vagues** (agents `Explore` en parallèle, un lot par famille de crates), rédaction crate par crate, suivi de complétude dans l'index. Diátaxis : doc par-fichier en mode *Reference* ; `model-api.md` mêle Reference + court How-to de configuration.

> **Ampleur** : 123 fichiers de doc à produire (1/crate), couvrant 2098 fichiers source. Procéder par familles et cocher l'avancement dans `docs/reference/README.md`.

---

## Phase 5 — CI, build & nettoyage final

1. Adapter `.github/workflows/rust-ci.yml` (et variantes) pour un build **Cargo-only** : retirer les étapes Bazel/SDK, garder build + `cargo nextest` + clippy + fmt.
2. Mettre à jour `justfile`, `scripts/format.py` (vérifier qu'il ne cible plus de code JS/Python supprimé).
3. `README.md` racine : réécrire pour le nouveau produit (install depuis sources Cargo, suppression des chemins npm/Homebrew sauf si re-packagé plus tard).

---

## Fichiers critiques (récapitulatif)

| Fichier | Rôle dans ce plan |
|---|---|
| `codex-rs/model-provider-info/src/lib.rs` | Provider par défaut, `ModelProviderInfo`, `WireApi`, constantes OpenAI/ChatGPT |
| `codex-rs/core/src/config/mod.rs` | Résolution du provider/modèle par défaut (`"openai"` en dur ~`:3037`) |
| `codex-rs/core/src/client.rs` | Chemin HTTP `/responses`, construction `ResponsesApiRequest` |
| `codex-rs/codex-api/src/` | Wire Responses (endpoint, sse, common, auth) — à documenter |
| `codex-rs/utils/home-dir/src/lib.rs` | `CODEX_HOME` / `~/.codex` → rebrand |
| `codex-rs/cli/Cargo.toml` (`:9`), `codex-rs/arg0/src/lib.rs` | Nom du binaire / dispatch multi-call |
| `codex-rs/login/`, crate `chatgpt` | Découplage auth ChatGPT |
| `justfile`, `.github/workflows/`, `AGENTS.md` | Build/CI Cargo-only |

---

## Vérification (end-to-end)

1. **Compilation** : `cd codex-rs && cargo build --workspace` (vert après chaque phase).
2. **Tests** : `cargo nextest run --no-fail-fast`. Corriger les tests cassés par le rebrand (chaînes en dur, chemins de config).
3. **Lint/format** : `cargo clippy --tests` et `python3 scripts/format.py --check`.
4. **Smoke agent (compatible OpenAI)** : exporter `AILIANCE_CODER_HOME` + la clé d'API, configurer `config.toml` avec le `base_url` cible, puis `cargo run --bin ailiance_coder -- exec "dis bonjour"` → vérifier qu'une requête part bien vers l'endpoint configuré (logs via `RUST_LOG=debug`) et qu'une réponse est reçue.
5. **Absence de résidus de marque** : `grep -rni "openai\|chatgpt" coder-rs/ --include=*.rs` et `grep -rn "CODEX_\|codex_\|codex-" coder-rs/` ne renvoient plus que des références volontairement conservées (ex. attribution dans `NOTICE`).
6. **Cohérence du renommage** : `cargo build --workspace` vert, et `docs/reference/crate-rename-map.md` couvre tout crate renommé.
7. **Doc** : vérifier que `docs/reference/` couvre les 123 crates (script de complétude : lister les crates vs les `.md` présents) et que `model-api.md` décrit le flux Responses de bout en bout.

---

## Décisions validées (récapitulatif)

- **Nom produit** : `ailiance_coder` (binaire `ailiance_coder`, config `~/.ailiance_coder`, env `AILIANCE_CODER_HOME`).
- **Renommage crates** : `codex` → `coder` sur tous les crates/imports/dossiers, avec table `docs/reference/crate-rename-map.md` (ancien → nouveau).
- **Provider** : `openai` → `ailiance` partout ; constante `AILIANCE_CODER_BASE_URL`.
- **Crate `chatgpt`** : conservé mais non-défaut, rebrandé (`ailiance` / `AILIANCE_CODER_BASE_URL`).
- **API** : endpoint compatible OpenAI (wire `Responses` inchangé).
- **Périmètre** : tout le Rust conservé, non-Rust supprimé.
- **Doc** : 1 Markdown par crate, tableau par fichier (rôle + interfaces publiques), **en français**.
- **Conventions** : plans dans `docs/plans/`, git non-autonome, docs FR / rustdoc EN, TDD (gherkin-tdd) sur la Phase 2.

## Questions ouvertes restantes

- **`CLAUDE.md` racine** : il décrit **Gitrust**, pas ce fork. Faut-il le **remplacer** par un `CLAUDE.md` propre à `ailiance_coder` (commandes Cargo, conventions du fork) dès la Phase 0 ? (recommandé, mais c'est une décision produit).
- **Endpoint cible concret** : URL de base de l'API compatible OpenAI et nom de la variable d'env de clé (placeholder `AILIANCE_CODER_BASE_URL` / `env_key`) — à fournir pour le smoke test final.
