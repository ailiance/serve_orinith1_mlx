# Plan — Distribution & mise en œuvre « ailiance » (BDD-ready, TDD double-boucle)

> Suite du plan [wizard-config-ailiance-coder.md](wizard-config-ailiance-coder.md) (§Suite, l.268-312).
> Format : skill `gherkin-tdd` — plan formalisé → découpé en **tranches** → chaque
> tranche adossée à des scénarios **Gherkin** (spec, **non exécutés** par un runner :
> recopiés en commentaire au-dessus d'un `cargo test`). TDD outside-in :
> **boucle externe** = test d'acceptation CLI (`assert_cmd` + `AILIANCE_CODER_HOME`
> isolé), **boucle interne** = tests unitaires du domaine dans la crate propriétaire.

## Contexte & valeur

`ailiance_coder` est un **fork 100 % Rust de Codex**. Le binaire se construit
(`cargo build --release --bin ailiance_coder`, profil LTO déjà réglé) mais **aucun
canal de distribution utilisateur n'existe** : les scripts d'installation et la
commande `update` pointent encore vers `openai/codex` / `chatgpt.com` / `~/.codex`,
et la version workspace vaut `0.0.0` (donc considérée « source build » → les
vérifications de mise à jour sont désactivées). Le §Suite demande de livrer la
**distribution** (binaires multi-OS + `curl|sh` + Docker), la **mise en œuvre**
(provisioning du home, catalogue ailiance versionné) et la **documentation** de
`~/.ailiance_coder/`.

Objectif : faire exister un canal réel, reproductible et testé, sans casser le
binaire ni dupliquer la logique existante.

## Décisions verrouillées (réponses utilisateur, ce tour)

- **Canal** : dépôt GitHub `git@github.com:ailiance/ailiance-coder.git` →
  **GitHub Releases + GitHub Actions** (`.github/workflows/release.yml`).
- **Matrice** : **toutes plateformes, macOS inclus** (runners GitHub) :
  `x86_64`/`aarch64` Linux (musl), `x86_64`/`aarch64` macOS (darwin), `x86_64`
  Windows (msvc) + image **Docker**.
- **TDD** : skill `.claude/skills/gherkin-tdd` — Gherkin **comme spec**, pas de
  dépendance `cucumber-rs`. Les « helpers » = fonctions Arrange/Act/Assert
  réutilisables (voir §Socle de test).
- **Catalogue skills** : dépôt git ailiance + dépôt utilisateur configurable
  (déjà acté dans le plan wizard via `skills.catalog_roots`).
- **Doc CODER_HOME** : référence technique **dev/ops** dans `docs/`.

## État des lieux — surfaces concernées (vérifiées)

| Surface | Constat | Fichier |
|---|---|---|
| Check de version | URL figée `api.github.com/repos/openai/coder/...`, **const non injectable** | [updates.rs:66](../../coder-rs/tui/src/updates.rs#L66) |
| Cask Homebrew | URL `formulae.brew.sh/api/cask/coder.json` (cask inexistant) | [updates.rs:65](../../coder-rs/tui/src/updates.rs#L65) |
| Commandes d'update | `curl https://chatgpt.com/coder/install.sh\|ps1` | [update_action.rs](../../coder-rs/tui/src/update_action.rs) |
| Message d'erreur CLI | `developers.openai.com/coder/cli/` | [cli/src/main.rs:766](../../coder-rs/cli/src/main.rs#L766) |
| Script install Unix | repo `openai/codex`, `~/.codex`, assets `codex-package-*` | `scripts/install/install.sh` |
| Script install Windows | idem | `scripts/install/install.ps1` |
| Message debug update | `` `coder update` is not available `` (marque) | [cli/tests/update.rs:21](../../coder-rs/cli/tests/update.rs#L21) |
| Version workspace | `version = "0.0.0"` (source build) | [Cargo.toml:123](../../coder-rs/Cargo.toml#L123) |
| Changelog | `cliff.toml` présent mais inutilisé | `cliff.toml` |
| Release CI | **absente** ; seul `rust-ci.yml` (test/lint) existe | `.github/workflows/` |

## Notes techniques (hors comportement)

- **Binaire** : `[[bin]] name = "ailiance_coder"` dans
  [cli/Cargo.toml](../../coder-rs/cli/Cargo.toml) ; profil
  release déjà optimisé (`lto = "fat"`, `strip = "symbols"`).
- **Cibles** : `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`,
  `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`.
- **Contrat d'artefacts (producteur ↔ consommateur)** : `release.yml` + recette
  `just package` **produisent** `ailiance-coder-<target>.tar.gz`
  (`.zip` Windows) + `ailiance-coder_SHA256SUMS` ; `install.sh`/`.ps1` les
  **consomment**. La liste des cibles doit avoir **une source unique**
  (ex. `scripts/release/targets.txt`) lue par les deux + un test garde-fou.
- **Inventaire CODER_HOME** (Volet A) : `AILIANCE_CODER_HOME` → `~/.ailiance_coder`,
  20 entrées (`config.toml`, DBs `state/logs/goals/memories` + WAL/SHM,
  `sessions/AAAA/` JSONL, `proxy/ca.key|ca.pem` **0o600 — critique**, `skills/`,
  `history.jsonl`, `installation_id`, caches). Docs de crates existantes :
  `coder-state.md`, `coder-config.md`, `coder-utils-home-dir.md` (à référencer,
  pas à dupliquer).
- **Catalogue ailiance** : `skills.catalog_roots` (ajouté par le plan wizard),
  défaut = dépôt git ailiance, découverte via
  `core-skills::loader::load_skills_from_roots` + catalogue `ext/skills`.
- **Garde-fous projet** : doc/plans/commits en **français**, rustdoc en anglais ;
  **aucune** opération git sans demande ; changements limités aux crates
  `coder-*`, `scripts/install`, `.github/`, `docs/`.

---

## Socle de test — « helpers Gherkin » (réutilisables)

Le workspace possède déjà `assert_cmd`, `predicates`, `tempfile`, `wiremock`,
`insta` et le pattern `coder_command(home)` **dupliqué** dans chaque
`cli/tests/*.rs`. On le factorise en un module partagé qui matérialise les étapes
Given/When/Then en helpers (mapping **Given→Arrange, When→Act, Then→Assert**).

**Créer `coder-rs/cli/tests/common/mod.rs`** (sous-module, pas un binaire de test) :

```rust
// Helpers d'acceptation — chaque test recopie son scénario Gherkin en commentaire.
pub fn coder_home() -> tempfile::TempDir { /* Given : home isolé */ }
pub fn coder_cmd(home: &std::path::Path) -> assert_cmd::Command {
    // When : binaire réel + AILIANCE_CODER_HOME isolé
    let mut c = assert_cmd::Command::new(coder_utils_cargo_bin::cargo_bin("ailiance_coder").unwrap());
    c.env("AILIANCE_CODER_HOME", home);
    c
}
pub fn write_config(home: &std::path::Path, toml: &str) { /* Given : config.toml */ }
pub fn read_config(home: &std::path::Path) -> String { /* Then : lecture */ }

// Mocks réseau (wiremock) :
pub async fn mock_github_latest_release(repo: &str, tag: &str) -> wiremock::MockServer { … }
pub async fn mock_provider_models(body: serde_json::Value) -> wiremock::MockServer { … }

// Fixtures catalogue :
pub fn git_skill_catalog(skill_names: &[&str]) -> tempfile::TempDir { /* dépôt local avec SKILL.md */ }
```

**Boucle adaptée CLI** (le skill cible axum/HTMX, on transpose) :

```
binaire ailiance_coder (assert_cmd)      ← BOUCLE EXTERNE attaque ici
   └─ logique de domaine (updates, config, skills, packaging)  ← BOUCLE INTERNE, tests unitaires purs
        └─ I/O fichier (CODER_HOME) / réseau (wiremock)         ← #[tokio::test] quand l'IO compte
```

Discipline (non négociable, cf. skill) : **jamais de code sans test rouge** ;
l'échec doit correspondre à l'intention ; minimum de code au vert ; refactor au
vert seulement ; `cargo test <nom>` ciblé après chaque vert, suite complète avant
tout point de commit.

---

## Découpage en tranches (BDD-ready)

Tranches **1-4 formulées** (Gherkin écrit). Tranches **5-9 « à formuler »**
(comportements pressentis ; Gherkin écrit *juste avant* de les implémenter, pour
ne pas figer ce qui peut bouger — règle du juste-à-temps de la skill).

### Tranche 1 — Rebrand du canal de distribution · statut : formulée

> **Découpage appris en cours d'implémentation.** Cette tranche couvre les
> **surfaces in-binary** (1a) : `update_versions.rs` (URL injectable + repo),
> `updates.rs`, `update_action.rs`, bannière `history_cell/notices.rs`, messages
> `cli/src/main.rs`. Le rebrand de **`install.sh`/`install.ps1`** est **déplacé en
> Tranche 3** : ces scripts consomment un *layout d'artefacts* (binaire interne
> `bin/codex`, `codex-resources/`, asset `codex-package-<target>.tar.gz`) qui est
> précisément le contrat produit par le packaging — les renommer en isolation
> reviendrait à deviner un layout que la Tranche 3 devrait ensuite suivre.

Repointer toutes les surfaces in-binary vers `ailiance/ailiance-coder` et rendre
l'URL de check **injectable** (sinon non testable). Boucle interne : extraire
`LATEST_RELEASE_URL` const → base configurable (env `AILIANCE_CODER_GITHUB_API`,
défaut `https://api.github.com`).

```gherkin
Feature: Canal de distribution ailiance
  Pour pouvoir distribuer et mettre à jour ailiance_coder
  En tant que mainteneur
  Je veux que toutes les surfaces pointent vers le dépôt ailiance/ailiance-coder

  Scenario: La vérification de version interroge le dépôt ailiance
    Given un home isolé
    And un mock de l'API GitHub pour "ailiance/ailiance-coder" renvoyant la release "v0.2.0"
    When ailiance_coder vérifie les mises à jour
    Then le fichier version.json du home contient la version "0.2.0"

  Scenario: Aucune référence héritée openai/codex/chatgpt ne subsiste
    Given les surfaces de distribution (updates, update_action, install.sh, install.ps1, main.rs)
    When on inspecte leurs URLs et chemins
    Then aucune ne contient "openai/codex", "openai/coder", "chatgpt.com" ni "~/.codex"

  Scenario: Le message d'update porte la marque ailiance
    Given un build de debug et un home isolé
    When j'exécute "ailiance_coder update"
    Then stderr contient "`ailiance_coder update` is not available in debug builds"
```

### Tranche 2 — Versioning par injection au build de release · statut : formulée (corrigée)

> **Correction (apprise en implémentant).** `version = "0.0.0"` dans le workspace
> n'est PAS un oubli : c'est le **sentinel de build de dev** (`LOCAL_DEV_BUILD_VERSION`,
> [core/src/config/mod.rs:236](../../coder-rs/core/src/config/mod.rs#L236)). Quand
> `env!("CARGO_PKG_VERSION") == "0.0.0"`, `resolve_cli_auth_credentials_store_mode`
> force le stockage des identifiants en **fichier** plutôt qu'en **keyring**
> (config/mod.rs:3442,3449). Figer `0.1.0` dans `Cargo.toml` ferait passer **tout
> build local** (`cargo build`, CI) pour une release → keyring + perte de la
> distinction source-build. Le pipeline qui injectait la version (Bazel) a été
> retiré au fork → **il faut le ré-établir**.

**Décision :** garder `0.0.0` dans le dépôt (sentinel dev) ; **injecter** la vraie
version uniquement au **build de release** (recette de packaging / `release.yml`,
dérivée du tag `rust-v<ver>` — via `cargo set-version <ver>` juste avant le build,
ou un patch one-shot du `Cargo.toml` en CI). Le mécanisme d'injection + son test
d'intégration vivent en **Tranche 3** (avec le packaging).

```gherkin
Feature: Versioning de release
  Scenario: Un build de dev conserve le sentinel de version
    Given le binaire ailiance_coder compilé sans injection (dev)
    When j'exécute "ailiance_coder --version"
    Then la sortie contient "0.0.0"
    # garde l'invariant : identifiants en fichier, pas en keyring (confort dev)

  Scenario: Un build de release rapporte la version injectée
    Given un build avec la version "0.1.0" injectée (tag rust-v0.1.0)
    When j'exécute "ailiance_coder --version"
    Then la sortie contient "0.1.0"
    And is_source_build_version("0.1.0") est faux  # le check d'update s'active
```

Couvert dans `cli/tests/version.rs` (`dev_build_reports_source_sentinel_version`,
**vert**) pour le 1er scénario ; le 2ᵉ est un test d'intégration de la recette de
release (Tranche 3).

### Tranche 3 — Packaging des artefacts + checksums (+ rebrand install.sh/.ps1) · statut : formulée

Recette `just package <target>` : empaquette le binaire au **nom attendu** par
`install.sh` + un `SHA256SUMS` cohérent.

> **Inclut le rebrand `install.sh`/`install.ps1`** (déplacé depuis la Tranche 1).
> Les scripts consomment un layout d'artefacts précis : commande installée
> `BIN_DIR/codex`, structure interne `bin/codex` + `codex-resources/rg`, assets
> `codex-package-<target>.tar.gz` / `codex-package_SHA256SUMS`, tag `rust-v<ver>`.
> Décisions à figer **ici, comme un seul contrat** : nom de la commande installée
> (`ailiance_coder`), layout interne (`bin/ailiance_coder`, `ailiance-coder-resources/`),
> noms d'assets (`ailiance-coder-<target>.tar.gz` + `ailiance-coder_SHA256SUMS`),
> prefixe de tag (`rust-v<ver>` — imposé par `extract_version_from_latest_tag`),
> renommage des variables d'env (`CODEX_* → AILIANCE_CODER_*`) et du home
> (`~/.codex → ~/.ailiance_coder`). `just package` produit exactement ce que
> `install.sh` attend → le scénario de contrat (Tranche 4) verrouille l'accord.

```gherkin
Feature: Empaquetage des artefacts de release
  Scenario: L'archive porte le nom attendu par install.sh
    Given un binaire ailiance_coder compilé pour "x86_64-unknown-linux-musl"
    When j'exécute "just package x86_64-unknown-linux-musl"
    Then une archive "ailiance-coder-x86_64-unknown-linux-musl.tar.gz" est produite
    And un fichier "ailiance-coder_SHA256SUMS" la référence

  Scenario: Le checksum correspond à l'archive
    Given une archive produite et son SHA256SUMS
    When je recalcule le SHA256 de l'archive
    Then il est identique à l'entrée du SHA256SUMS

  Scenario: L'archive contient un binaire exécutable
    Given une archive produite
    When je l'extrais
    Then elle contient "ailiance_coder" avec le bit exécutable
```

> **Layout `package` attendu par `install.sh` (relevé dans le script)** — la
> tarball n'est PAS « juste le binaire » :
> ```
> <ver>-<target>/
>   bin/codex            (exécutable principal → renommer bin/ailiance_coder)
>   codex                (symlink vers bin/… créé par l'installeur)
>   codex-path/rg        (ripgrep vendoré, exécutable)
>   codex-resources/bwrap (bubblewrap, Linux seulement, optionnel)
>   codex-package.json   (manifeste / marqueur de layout)
> ```
> `install.sh` télécharge `…/releases/download/rust-v<ver>/<asset>`, valide via
> `<asset-prefix>_SHA256SUMS`, installe sous `$CODER_HOME/packages/standalone/`
> et expose `$BIN_DIR/<cmd>`. **Point de décision Tranche 3 :** soit (a) parité —
> bundler `rg` + `bwrap` (il faut sourcer ces binaires), soit (b) MVP — layout
> simplifié (binaire seul) + simplifier `install.sh` en conséquence (le script a
> déjà un fallback `codex` à plat). Trancher AVANT d'écrire `just package`.
>
> **Fallbacks vérifiés (décident la faisabilité MVP) :** `bwrap`
> ([sandboxing/src/bwrap.rs](../../coder-rs/sandboxing/src/bwrap.rs)) cherche
> d'abord le **`bwrap` système sur PATH** puis le bundle, avec avertissement si
> aucun ; `rg` ([core/src/shell.rs:186](../../coder-rs/core/src/shell.rs#L186))
> est résolu via `which` (PATH), le bundle ne sert que si un `resources_dir`
> existe. → **Le binaire seul fonctionne** avec dégradation propre vers les outils
> système. Coût MVP : sur Linux, sandbox/recherche pleins nécessitent
> `ripgrep`+`bubblewrap` installés par l'utilisateur.

> **Contrat de layout canonique (autoritatif — relevé côté runtime
> [install-context/src/lib.rs](../../coder-rs/install-context/src/lib.rs)).** Le
> *consommateur* déjà renommé impose ces noms ; `just package` ET `install.sh`
> doivent s'y conformer :
> ```
> <ver>-<target>/
>   coder-package.json     # marqueur de layout REQUIS (PACKAGE_METADATA_FILENAME)
>   bin/ailiance_coder     # binaire (le runtime vérifie que le dossier parent = "bin")
>   coder-path/rg          # PATH_DIRNAME=coder-path ; rg_command() lit ici (rg.exe sur Windows)
>   coder-resources/       # RESOURCES_DIRNAME=coder-resources : bwrap (Linux), zsh/bin/zsh (opt.)
> ```
> **Bug latent à corriger (décision « parité » oblige) :** `install.sh` actuel
> met en scène `codex-path/`, `codex-resources/`, `codex-package.json` — le
> runtime renommé lit `coder-*`. Un install via le script actuel ne trouverait
> donc PAS le `rg`/`bwrap` bundlés. La réécriture `install.sh` aligne sur `coder-*`.
> Source unique des cibles : `scripts/release/targets.txt`.

> **État d'implémentation (2026-06-07).** T3a/T3b livrés + vérifiés :
> - `scripts/install/install.sh` **réécrit standalone-only** (chemins npm/bun/brew
>   morts retirés ; layout `coder-*` aligné sur le runtime ; branding ailiance) —
>   `shellcheck` clean, `sh -n` OK, bit exécutable préservé.
> - `scripts/release/package.sh` **(nouveau)** assemble la tarball canonique
>   (`bin/ailiance_coder`, `coder-path/rg`, `coder-resources/bwrap` sur Linux,
>   `coder-package.json`) + `ailiance-coder_SHA256SUMS` — `shellcheck` clean,
>   smoke Linux/darwin/erreur OK.
> - Tests : `coder-rs/cli/tests/distribution_contract.rs` (cibles == `targets.txt`,
>   zéro token hérité, noms d'asset du contrat) et `cli/tests/packaging.rs`
>   (layout + manifeste + checksum) — **verts**.
> - **Injection de version** : `cargo set-version` (cargo-edit) absent → le CI
>   patchera `coder-rs/Cargo.toml` (`version = "0.0.0"` → version du tag) au
>   build de release, puis restaurera. La recette `just package` reste un wrapper
>   optionnel de `package.sh` (à ajouter quand `just` sera testable).
> - **CI-bound (T4)** : cross-build par cible + sourcing `rg` (releases BurntSushi)
>   + `bwrap` (musl statique) + appel `package.sh` → `release.yml`.

### Tranche 4 — Cohérence du pipeline release (contrat) · statut : formulée

`release.yml` (déclenché sur tag `v*`) construit la matrice complète, empaquette,
checksum, crée la release et téléverse. La surface CI n'est pas unit-testable ; on
teste le **contrat de cibles** (source unique) et on valide le YAML.

```gherkin
Feature: Cohérence des cibles de distribution
  Scenario: La matrice du workflow couvre exactement les cibles supportées par install.sh
    Given la liste des cibles de release (source unique)
    When on compare la matrice de release.yml et les cibles reconnues par install.sh
    Then les deux ensembles sont identiques
    And chacune produit un nom d'archive ailiance-coder-<target>.(tar.gz|zip)
```

> **État (2026-06-07).** `.github/workflows/release.yml` **livré** : déclenché sur
> tag `rust-v*`, matrice 5 cibles (incl. macOS), injection de version par `sed`,
> build `ailiance_coder` (+ `bwrap` via crate `coder-bwrap` sur Linux), `rg`
> téléchargé depuis les releases ripgrep, appel `package.sh` (Unix) + packaging
> Windows inline, agrégation + `softprops/action-gh-release`. **Vérifié** : YAML
> parse (python), `yamllint -d relaxed` OK, et le test
> `release_workflow_matrix_matches_release_manifest` (vert) verrouille matrice ==
> `targets.txt`. **À itérer en CI** (non exécutable hors GitHub) : `cross` pour
> `aarch64-unknown-linux-musl` (compilation C de bubblewrap + libcap cible),
> disponibilité exacte des assets ripgrep par cible, packaging Windows à aligner
> avec `install.ps1` (T3c, en attente de `pwsh`).

### Tranche 5 — `update` standalone-only · statut : implémentée (2026-06-07)

Le repointage du dépôt + des URLs d'installeur a été fait en T1a. Cette tranche
**retire les chemins npm/bun/brew morts** (le fork ne distribue qu'en standalone,
cohérent avec `install.sh`) : variantes `NpmGlobalLatest`/`BunGlobalLatest`/
`BrewUpgrade` supprimées de `UpdateAction`, `from_install_context` mappe
npm/bun/brew/other → `None`, `check_for_update` simplifié au seul fetch GitHub,
const Homebrew + struct `HomebrewCaskInfo` + module `npm_registry` retirés.

```gherkin
Feature: Mise à jour standalone-only
  Scenario: Un install standalone propose la mise à jour curl|sh ailiance
    Given un binaire installé en standalone (Unix)
    When la commande update détermine l'action
    Then elle ré-exécute l'installeur ailiance via curl|sh

  Scenario: Un install non géré n'a pas de chemin de mise à jour
    Given un contexte d'install npm, bun ou brew
    When on calcule l'action de mise à jour
    Then aucune action n'est proposée (None)
```

**Vérifié** : `from_install_context` (npm/bun/brew → `None`) couvert par
`maps_install_context_to_update_action` (vert) ; `cargo check --release -p coder-tui`
clean (code release-gated) ; 0 référence aux variantes retirées dans le workspace ;
fichiers clippy-clean. Le self-update réel `curl|sh` reste une **vérif manuelle**.

> **Hors-scope noté** : `cli/src/doctor/updates.rs` garde un check Homebrew
> indépendant (diagnostic `doctor`, non branché sur `UpdateAction`) — à nettoyer
> séparément. Et `coder-windows-sandbox/build.rs` a un `clippy::expect_used`
> **préexistant** (présent dans `HEAD`) qui ferait échouer le clippy `-D warnings`
> du workspace — indépendant de cette tranche.

### Tranche 6 — Image Docker · statut : en cours (2026-06-07)

[`Dockerfile`](../../Dockerfile) multi-stage : builder `rust:slim` compile
`ailiance_coder` (`AILIANCE_CODER_SKIP_BWRAP_BUILD=1` — on s'appuie sur le bwrap
système du runtime), runtime `debian:stable-slim` + apt `bubblewrap ripgrep git
ca-certificates`, smoke de build `RUN ailiance_coder --version`. `.dockerignore`
exclut `target/`.

**Diagnostic build (corrigé)** : la crate `v8` (runtime JS code-mode) télécharge
sa lib statique prébuildée ; `rust:slim` n'a ni `python3` ni `curl` → panique
`curl: No such file`. Fix : ajout de `curl`/`ca-certificates`/`python3` au builder.
Second correctif : `find_coder_home()` exige que `AILIANCE_CODER_HOME` existe →
ajout d'un `mkdir -p` dans l'étage runtime.

**Vérifié (2026-06-07)** : `docker build` exit 0 (image 394 MB) ;
`docker run --rm ailiance-coder:test --version` → `coder-cli 0.0.0` **sans
avertissement** ; `bwrap` + `rg` présents (`/usr/bin/`) ; home provisionné.
Statut : **validée**. (`.dockerignore` exclut `target/` + le lanceur `/coder`
pour stabiliser le cache.)

### Tranche 7 — Provisioning du home au 1er lancement · statut : à formuler

Home vide → 1er run → `~/.ailiance_coder/` + `config.toml` corrects (clés
`model`/`model_provider` **à la racine**), migration one-shot du bug
`[tui.model_availability_nux]`. **Recouvre le plan wizard** (1re brique) — le
référencer, ne pas redupliquer. Gherkin à écrire avec le wizard.

### Tranche 8 — Catalogue ailiance versionné + dégradation · statut : à formuler

`skills.catalog_roots` par défaut = dépôt git ailiance ; clone/fetch + cache ;
racine absente/injoignable → **dégradation propre** (message, on saute) ; racine
utilisateur surcharge. Tests : fixture `git_skill_catalog` locale + wiremock
distant. Réutilise `load_skills_from_roots` et `ext/skills`.

### Tranche 9 — Documentation de référence CODER_HOME (Volet A) · statut : implémentée (2026-06-07)

[`docs/reference/coder-home.md`](../reference/coder-home.md) (français, dev/ops)
décrit chaque entrée (rôle, sensibilité, reset/backup, portabilité multi-machine),
avec renvois vers `coder-utils-home-dir`/`coder-config`/`coder-state`. Couvre :
`AILIANCE_CODER_HOME` (+ `AILIANCE_CODER_SQLITE_HOME`), `config.toml`, `auth.json`
(secret), `proxy/ca.key|ca.pem` (CA critique), les 4 bases (`state_5`/`logs_2`/
`goals_1`/`memories_1.sqlite`), `sessions/`, `skills/`, `history.jsonl`,
`installation_id`, `version.json`, `packages/standalone/`, caches.

**Vérifié** (`coder-rs/cli/tests/coder_home_doc.rs`, verts) : `coder_home_doc_covers_known_entries`
(chaque entrée présente) + `documented_sqlite_db_filenames_match_coder_state` (les noms
de bases du doc == constantes `coder-state` → un bump de schéma force la mise à jour).

```gherkin
Feature: Documentation exhaustive de CODER_HOME
  Scenario: Chaque entrée connue du home est documentée
    Given la liste des constantes de chemin de CODER_HOME définies dans le code
    When on inspecte docs/reference/coder-home.md
    Then chaque entrée (config.toml, bases SQLite, proxy/ca.key, skills/, …) y est décrite
```

---

## Ordre d'exécution & dépendances

```
T1 rebrand ─▶ T2 version ─▶ T3 packaging ─▶ T4 contrat ─▶ T5 update ─▶ T6 Docker
   (injecte l'URL,                                            (dépend de T1+T3)
    débloque les tests)
T7 provisioning  ─ (avec/après le plan wizard)
T8 catalogue     ─ (dépend de skills.catalog_roots du wizard)
T9 doc CODER_HOME ─ (indépendant ; faisable en parallèle, idéalement tôt)
```

Chemin critique de la **distribution** : T1 → T2 → T3 → T4 → T5 → T6.
T7/T8 (mise en œuvre) suivent le wizard ; T9 (doc) est parallélisable.

## Fichiers — créés / modifiés (représentatif)

**Créés**
- `coder-rs/cli/tests/common/mod.rs` — helpers Gherkin (Arrange/Act/Assert).
- `scripts/release/targets.txt` — source unique des cibles (contrat T4).
- `.github/workflows/release.yml` — pipeline matrice + checksums + release.
- `Dockerfile` (+ `.dockerignore`) — image runtime.
- `docs/reference/coder-home.md` — doc Volet A.

**Modifiés**
- `coder-rs/tui/src/updates.rs` — URL injectable + repo ailiance, retrait brew.
- `coder-rs/tui/src/update_action.rs` — URLs install.sh/.ps1 ailiance.
- `coder-rs/cli/src/main.rs` — message doc (l.766) ; éventuel `update --check`.
- `coder-rs/cli/tests/update.rs` — message marque ailiance.
- `coder-rs/Cargo.toml` — `version = "0.1.0"`.
- `scripts/install/install.sh` + `install.ps1` — repo/paths/assets ailiance.
- `justfile` — recette `package`/`package-all` ; nettoyage restes Bazel.
- Docs de crates concernées (`coder-cli.md`, `coder-tui.md`) — la doc fait
  partie du « terminé ».

## Vérification (bout en bout)

1. **T1** : `cargo test -p coder-cli --test update` (mock GitHub) → `version.json`
   reflète le mock ; test garde-fou « aucune URL héritée » vert.
2. **T2** : `ailiance_coder --version` → `0.1.0` ; test unitaire
   `is_source_build_version("0.1.0") == false`.
3. **T3** : `just package x86_64-unknown-linux-musl` → archive nommée + checksum
   vérifié ; extraction → binaire exécutable.
4. **T4** : test de contrat cibles vert ; `release.yml` validé (lint YAML / `act`
   à blanc si dispo).
5. **T5** : tests update (wiremock) verts ; **manuel** : `curl|sh` sur une release
   réelle dans un conteneur jetable.
6. **T6** : `docker build` + `docker run … --version` (gaté si pas de Docker).
7. **T9** : test de couverture doc vert.
8. **Qualité** : `cargo clippy --workspace -- -D warnings`, `cargo fmt --all --
   --check`, `cargo test --workspace`.

## Hors-scope / points ouverts

- **Signature** des binaires (cosign/minisign) : à acter (T3+/T4) ; non bloquant v1.
- **Homebrew/npm** : retirés (fork sans npm) ; un tap brew reste une décision
  ultérieure.
- **macOS** : nécessite des runners macOS GitHub (couverts par le choix « tout
  inclus ») ; pas de notarisation Apple en v1 (binaire non signé Apple).
- **T7/T8** dépendent de l'avancement du plan wizard (`skills.catalog_roots`,
  provisioning) — séquencer après lui.
