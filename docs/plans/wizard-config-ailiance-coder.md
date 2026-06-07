# Plan — Wizard de configuration `ailiance-coder` (`config-start` / `/config`)

## Contexte

Aujourd'hui, configurer `ailiance_coder` se fait à la main dans
`~/.ailiance_coder/config.toml`, ce qui est source d'erreurs. Deux problèmes
concrets motivent ce travail :

1. **Bug de placement dans la config de l'utilisateur** : les clés `model` et
   `model_provider` sont écrites **sous** `[tui.model_availability_nux]` au lieu
   d'être à la **racine**. En TOML, elles deviennent
   `tui.model_availability_nux.model` / `…model_provider` → **ignorées**. Le
   provider `ailiance` n'est donc jamais sélectionné comme provider actif.
2. **Pas d'assistant** : aucune aide guidée pour saisir un provider, **vérifier
   qu'il répond**, choisir le modèle, et régler les paramètres de projet
   (confiance, sandbox, approbations, AGENTS.md, skills).

Objectif : livrer un **wizard interactif** disponible à la fois en
**sous-commande CLI** (`ailiance_coder config-start`, idéal au premier
lancement) et en **slash-command TUI** (`/config`, reconfiguration en session),
partageant la même logique de fond, qui **génère une config correcte** et
**teste la joignabilité** du provider.

> Le nom exact (`config-start`, `/config`) est trivial à ajuster.

---

## Étape 0 — Correction immédiate de la config existante

**Appliquée dès la sortie du mode plan, avant tout code.** Réécrire
`~/.ailiance_coder/config.toml` pour remonter `model` et `model_provider` à la
racine :

```toml
model = "ailiance-coder-next"
model_provider = "ailiance"

[projects."/home/monsieurb/Documents/devel/codex"]
trust_level = "trusted"

[tui.model_availability_nux]
"gpt-5.5" = 2

[model_providers.ailiance]
name = "Ailiance"
base_url = "https://gateway.ailiance.fr/v1"
env_key = "AILIANCE_CODER_API_KEY"
wire_api = "responses"
```

(Le wizard, lui, écrira toujours au bon endroit — voir §Persistance.)

---

## Architecture — un cœur partagé, deux frontaux

Créer un module de logique **sans UI** réutilisé par les deux frontaux, pour ne
pas dupliquer la logique entre CLI et TUI.

- **Cœur partagé** : nouveau module dans `coder-config`
  (`config/src/wizard.rs`) exposant des fonctions pures/IO testables :
  - `apply_provider_config(coder_home, ProviderDraft) -> io::Result<()>`
  - `apply_defaults(coder_home, model, model_provider_id)`
  - `apply_project_settings(coder_home, project_path, ProjectSettingsDraft)`
  - `apply_skill_selection(coder_home, Vec<SkillConfig>, catalog_roots)`
  - structs « draft » regroupant les valeurs saisies.
  Toutes basées sur le pattern d'édition **préservant le fichier** (voir
  §Persistance).
- **Test de joignabilité** : `config/src/wizard.rs` ne dépend pas de la couche
  réseau ; le test vit côté `model-provider` (déjà dépendant), exposé via une
  petite fonction `probe_provider(ProviderInfo) -> ProbeResult` (voir §Test).
- **Frontaux** :
  - CLI : `cli/src/config_wizard.rs` (prompts terminal).
  - TUI : `tui/src/…` slash `/config` (écrans ratatui réutilisant les
    composants existants).

---

## 1. Persistance config (préservation du format) — RÉUTILISER l'existant

Le workspace édite déjà `config.toml` **sans l'écraser** via `toml_edit`. Réutiliser
ce pattern, **ne pas** réécrire la config en sérialisant `ConfigToml` entier.

- Pattern de référence : [config/src/marketplace_edit.rs](config/src/marketplace_edit.rs)
  → `read_or_create_document(path) -> DocumentMut`, mutation, `fs::write(path, doc.to_string())`.
  Idem [config/src/mcp_edit.rs](config/src/mcp_edit.rs) (`ConfigEditsBuilder`) et
  [config/src/plugin_edit.rs](config/src/plugin_edit.rs).
- Côté TUI il existe aussi `config_update::write_config_batch`
  ([tui/src/config_update.rs](coder-rs/tui/src/config_update.rs), utilisé par
  [tui/src/app/config_persistence.rs](coder-rs/tui/src/app/config_persistence.rs))
  — le frontal TUI passera par là quand pertinent.
- Le wizard écrit : `model`, `model_provider` (racine), `[model_providers.<id>]`,
  `[projects."<path>"].trust_level`, `sandbox_mode`, `approval_policy`, et
  `[skills]` (voir §4). Chemin du fichier : `coder_home.join(CONFIG_TOML_FILE)`
  (`CONFIG_TOML_FILE` = `config.toml`, [config/src/lib.rs:33](config/src/lib.rs#L33)).
- **Migration one-shot** : si des clés `model`/`model_provider` sont détectées
  sous `[tui.model_availability_nux]`, les déplacer à la racine (corrige le bug
  pour tout utilisateur, pas seulement le nôtre).

## 2. Schéma à manipuler — RÉUTILISER

- `ConfigToml` (champs racine) : `model`, `model_provider`, `model_providers`,
  `approval_policy`, `sandbox_mode`, `projects`, `skills`
  ([config/src/config_toml.rs](config/src/config_toml.rs), `skills` à la ligne 424).
- `ModelProviderInfo` : `name`, `base_url`, `env_key`, `auth`, `wire_api`,
  `query_params`, `http_headers`, `requires_openai_auth`
  ([model-provider-info/src/lib.rs](coder-rs/model-provider-info/src/lib.rs)).
  Valider `wire_api ∈ {responses, chat}` (le fork rejette `chat` à la
  désérialisation — afficher l'avertissement).

## 3. Sous-commande CLI `config-start`

- Ajouter une variante à l'enum `Subcommand`
  ([cli/src/main.rs:120](coder-rs/cli/src/main.rs#L120)) : `ConfigStart(ConfigStartCommand)`
  (`#[clap(name = "config-start")]`), sur le modèle de `Login`/`Doctor`.
- Handler dans `cli/src/config_wizard.rs` : flux linéaire de prompts
  (provider → test joignabilité → modèle → params projet → skills → écriture).
  Prompts terminal simples (stdin/`eprintln!`, style des commandes existantes
  comme [cli/src/login.rs](coder-rs/cli/src/login.rs)). Pas de nouvelle dépendance
  UI requise ; si une sélection « jolie » est souhaitée, réutiliser un sélecteur
  ratatui minimal (optionnel, à confirmer en implémentation).
- Récupérer `coder_home` via le bootstrap config standard du CLI (déjà résolu
  pour toutes les sous-commandes).

## 4. Slash-command TUI `/config`

- Ajouter `Config` à l'enum `SlashCommand`
  ([tui/src/slash_command.rs](coder-rs/tui/src/slash_command.rs)) + description +
  dispatch (suivre `/model`, `/permissions`, `/settings` :
  `chatwidget/slash_dispatch.rs`, `bottom_pane/`).
- Réutiliser les composants interactifs existants du `bottom_pane`
  (sélecteurs de liste, saisie texte) — mêmes briques que `/model` et
  `/permissions`. Écriture via `config_update::write_config_batch`.

## 5. Test de joignabilité du provider — RÉUTILISER `/models`

- Réutiliser [`OpenAiModelsEndpoint::list_models`](coder-rs/model-provider/src/models_endpoint.rs#L81)
  (timeout intégré). Construit la requête depuis `ModelProviderInfo`
  (`to_api_provider` + `resolve_provider_auth`, clé lue depuis `env_key`).
- Exposer un wrapper `probe_provider` (côté `model-provider`) qui mappe le
  résultat en messages clairs :
  - **OK** → afficher le nombre de modèles renvoyés + proposer de choisir le
    modèle par défaut **dans la liste réelle de la gateway** (résout aussi le
    problème « le picker ne montre pas les modèles de la gateway » : le wizard
    affiche, lui, la vraie liste).
  - **Timeout / DNS / refus** → « gateway injoignable (base_url ?) ».
  - **401/403** → « clé API invalide ou `env_key` non défini ».
  - **404** → « endpoint `/models` absent — base_url incorrecte ? ».
  Distinguer via les variantes d'erreur de `list_models` (`Timeout`, `Network`,
  `UnexpectedStatus`) ; mapping `map_api_error`.
- Vérifier que la variable d'environnement `env_key` est présente **avant** le
  test ; sinon, l'indiquer et proposer de continuer sans test.

## 6. Paramètres de projet

Cibler le projet courant (cwd) → clé `projects."<cwd>"` :

- **trust_level** : `trusted` / `untrusted` (déjà présent dans la config).
- **sandbox_mode** : `read-only` / `workspace-write` / `danger-full-access`.
- **approval_policy** : `on-request` / `on-failure` / `never`.
- **Init AGENTS.md** : proposer la génération, en réutilisant la logique du
  slash `/init` (`SlashCommand::Init`, [tui/src/slash_command.rs](coder-rs/tui/src/slash_command.rs)).

## 7. Skills / outils par projet depuis un catalogue « ailiance » configurable

C'est l'ajout le plus structurant. Réutiliser le système de skills existant.

- **Persistance** : champ racine `skills` = `SkillsConfig`
  ([config/src/skills_config.rs](config/src/skills_config.rs)) :
  `SkillsConfig { bundled, include_instructions, config: Vec<SkillConfig> }`,
  `SkillConfig { path?: AbsolutePathBuf, name?, enabled }`. Le wizard écrit une
  entrée `SkillConfig` par skill activé/désactivé.
- **Catalogue & sélection** : réutiliser `ext/skills`
  (`SkillCatalog`, `SkillCatalogEntry`, `SkillProviders`/`SkillProviderSource`
  — [ext/skills/src/catalog.rs](coder-rs/coder-rs/ext/skills/src/catalog.rs),
  `sources.rs`, `selection.rs`) pour lister les skills disponibles et présenter
  une multi-sélection (nom + description courte).
- **Découverte depuis un chemin** : réutiliser
  [`core-skills::loader::load_skills_from_roots`](coder-rs/core-skills/src/loader.rs#L162)
  + `SkillRoot` (l.154) pour charger les SKILL.md depuis une racine.
- **Chemin « ailiance » configurable (nouveau)** : ajouter un champ de config
  pour la (les) racine(s) de catalogue, ex. `skills.catalog_roots: Vec<AbsolutePathBuf>`
  (extension de `SkillsConfig`), avec :
  - défaut = emplacement ailiance (ex. `$CODER_HOME/skills` ou un dépôt ailiance
    de référence — utiliser https://gitrust.ailiance.fr/ailiance/coder_skills.git **configurable ulterieurement**) ;
  - surchargeable par l'utilisateur vers **son propre dépôt** ;
  - si la racine est absente/vide : le wizard l'indique et propose soit de
    saisir un chemin, soit de sauter l'étape (dégradation propre, pas d'échec).
- Le wizard : charge le catalogue depuis `catalog_roots` → multi-sélection →
  écrit `skills.config` (+ mémorise `catalog_roots`).

---

## Fichiers — créés / modifiés (représentatif)

**Créés**
- `coder-rs/config/src/wizard.rs` — cœur partagé (drafts + écriture via `toml_edit`, migration du bug).
- `coder-rs/cli/src/config_wizard.rs` — frontal CLI + handler de `config-start`.
- (TUI) module slash `/config` sous `coder-rs/tui/src/` (à côté des autres dispatchs slash).
- (Optionnel) `coder-rs/model-provider/src/probe.rs` — wrapper `probe_provider` autour de `list_models`.

**Modifiés**
- `coder-rs/cli/src/main.rs` — variante `Subcommand::ConfigStart` + dispatch.
- `coder-rs/tui/src/slash_command.rs` — variante `Config` + description + dispatch.
- `coder-rs/config/src/skills_config.rs` — ajout `catalog_roots` à `SkillsConfig`.
- `coder-rs/config/src/lib.rs` — exports (`wizard`, nouveaux types).
- Docs : mettre à jour `coder-rs/docs/crates/coder-config.md`, `coder-cli.md`,
  `coder-tui.md`, `coder-model-provider.md` (la doc fait partie du « terminé »).

## Carte de réutilisation (ne pas réinventer)

| Besoin | Réutiliser |
|---|---|
| Éditer config.toml sans l'écraser | `read_or_create_document` + `toml_edit::DocumentMut` (`config/src/marketplace_edit.rs`, `mcp_edit.rs`) |
| Écrire des réglages depuis le TUI | `config_update::write_config_batch` |
| Tester la joignabilité | `OpenAiModelsEndpoint::list_models` (`model-provider/src/models_endpoint.rs:81`) |
| Schéma provider | `ModelProviderInfo` (`model-provider-info`) |
| Catalogue + sélection de skills | `ext/skills` (`catalog.rs`, `sources.rs`, `selection.rs`) |
| Découverte skills depuis un chemin | `core-skills::loader::load_skills_from_roots` |
| Persistance skills | `SkillsConfig` / `SkillConfig` (`config/src/skills_config.rs`) |
| Init AGENTS.md | logique du slash `/init` |
| Modèle de sous-commande / checks | `cli/src/login.rs`, `cli/src/doctor/` |

---

## Vérification (bout en bout)

1. **Étape 0** : relancer `ailiance_coder`, ouvrir `/status` (`SlashCommand::Status`)
   ou `ailiance_coder debug config` → confirmer `model_provider = ailiance` actif
   et `base_url` = gateway.
2. **CLI** : `ailiance_coder config-start` sur un home temporaire
   (`CODER_HOME=$(mktemp -d)`) → renseigner le provider ailiance → le test
   `/models` doit réussir (gateway joignable) et lister les modèles ; vérifier
   le `config.toml` généré (clés à la racine, `[model_providers.ailiance]`,
   `[projects."…"]`, `[skills]`).
3. **Joignabilité — cas d'erreur** : base_url bidon → message « injoignable » ;
   `env_key` non défini → message « clé absente » ; clé invalide → « 401 ».
4. **TUI** : lancer le TUI, `/config` → parcourir les écrans, sauvegarder,
   vérifier que `config.toml` est mis à jour et que le reste du fichier (table
   `tui.model_availability_nux`, commentaires) est préservé.
5. **Skills** : pointer `skills.catalog_roots` vers un dossier de test contenant
   un `SKILL.md` → le wizard liste le skill, permet de l'activer, et écrit
   `[[skills.config]]` ; racine absente → dégradation propre.
6. **Tests** : tests unitaires du cœur `config/src/wizard.rs` (écriture +
   migration du bug sur un `config.toml` d'exemple) ; `cargo test -p coder-config`.
7. **Qualité** : `cargo clippy --workspace -- -D warnings`, `cargo fmt --all -- --check`.

## Hypothèses / points ouverts

- **Frontière** : tout le code du wizard vit dans les crates `coder-*` (config,
  cli, tui, model-provider) ; aucune modification hors workspace.
- **UX CLI** : prompts stdin simples par défaut ; sélecteur ratatui minimal pour
  la multi-sélection de skills = optionnel.
- **Racine de skills par défaut (constat terrain)** : `~/.ailiance_coder/skills/`
  existe déjà (`skills/.system`). Le dépôt fournit aussi un catalogue
  **`.coder/skills/` (14 skills)** + `.coder/environments/`. Le défaut du
  `catalog_roots` du wizard pointera vraisemblablement vers l'un de ces deux ;
  le modèle exact (bundlé vs dépôt distant vs dépôt utilisateur) est à trancher
  (voir §Suite + questions).
- **`env_key` vs `auth`** : rappel (cf. diagnostic précédent) — un provider
  déclaré seulement avec `base_url` + `env_key` ne déclenche pas le fetch
  `/models` (gate `uses_coder_backend || has_command_auth`). Le wizard contourne
  en **affichant lui-même** la liste via `probe_provider` ; rendre le picker TUI
  fidèle à la gateway reste un correctif de fond séparé (à acter ?).

---

## Suite — distribution & mise en œuvre « ailiance » (PLAN SÉPARÉ recommandé)

> Hors-scope de ce plan-wizard, mais capturé ici pour décision. **Reco : créer un
> second plan dédié** une fois le wizard fonctionnel — cycles de vie différents
> (feature vs packaging/release/docs), pour ne pas retarder le wizard.

**Décisions (ce tour) :**
- **Organisation** : roadmap léger ici-même + plan dédié ouvert plus tard.
- **Distribution** : binaires de release multi-OS + script `curl|sh` + image
  Docker (PAS de paquets système).
- **Catalogue skills** : dépôt git ailiance
  (`https://gitrust.ailiance.fr/ailiance/coder_skills.git`, à créer) + dépôt
  utilisateur configurable.
- **Doc CODER_HOME** : référence technique **dev/ops** dans `docs/`, alignée
  avec les docs de crates `coder-state` / `coder-config`.

**Constats terrain (déjà vérifiés) :**
- `ailiance_coder` = **fork 100 % Rust de Codex**, distribution non-Rust
  (npm/SDK/Bazel/Nix) **volontairement retirée** (cf. README racine). Aujourd'hui
  la seule mise à disposition = `cd coder-rs && cargo build --release --bin ailiance_coder`.
  → **Aucun canal de distribution utilisateur final n'existe encore.**
- Pipeline de fork : `scripts/rename_codex_to_coder.py`, `patches/`,
  `docs/reference/crate-rename-map.md`, `justfile` (cibles build/release, dont
  restes Bazel/`scripts/*package*.py` non nettoyés).
- `codex-rs/` à la racine ne contient plus que `target/` (vestige).

**Volet A — Documentation de `~/.ailiance_coder/` (CODER_HOME)** (demandé) :
décrire contenu / rôle / personnalisation de chaque élément :
`config.toml` ; bases SQLite `state_*/logs_*/goals_*/memories_*` (+ WAL/SHM, rôle
de chacune, cf. doc `coder-state`) ; `sessions/AAAA/…` (rollouts JSONL) ;
`proxy/` (CA `ca.key`/`ca.pem` — **sensible**) ; `skills/` (`.system` + skills
utilisateur) ; `history.jsonl` ; `installation_id` ; caches `.tmp/plugins`,
`tmp/arg0`, `shell_snapshots/`. + sécurité (clés, secrets), reset/backup,
portabilité multi-machine. Emplacement & audience à décider (voir questions).

**Volet B — Structure de mise en œuvre au-dessus de `coder-rs`** : packaging du
binaire, provisioning du home au 1er lancement (le wizard en est la 1re brique),
catalogue ailiance versionné (skills/environnements/templates — réutiliser
`.coder/skills` ?), et éventuel installeur.

**Volet C — Distribution** : choix des canaux (binaires de release, script
`curl|sh`, paquets système, Docker…), signature, mises à jour
(`ailiance_coder update` existe déjà comme sous-commande → à brancher sur le
canal choisi).
