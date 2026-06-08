# ailiance_coder

**`ailiance_coder`** est un agent de codage en ligne de commande, **100 % Rust**, qui s'exécute localement. C'est un fork de [Codex](https://github.com/openai/codex) d'OpenAI, débarrassé de toute la distribution non-Rust (npm, SDK, Bazel, Nix) et rebrandé, qui dialogue avec **n'importe quel endpoint compatible OpenAI** (API « Responses ») au lieu d'être lié à ChatGPT.

> Fork sous licence Apache-2.0 (cf. [LICENSE](LICENSE) et [NOTICE](NOTICE)).

## Ce qui change par rapport à l'upstream

- **100 % Rust** : tout le code vit dans `coder-rs/` (workspace Cargo, ~120 crates). Aucun wrapper npm, SDK TypeScript/Python, Bazel ou Nix.
- **API configurable** : pas de login ChatGPT forcé. L'agent lit la **base URL** et la **clé d'API** d'un endpoint compatible OpenAI depuis `~/.ailiance_coder/config.toml`.
- **Rebrand complet** : binaire `ailiance_coder`, crates `coder-*`, variables d'env `AILIANCE_CODER_*`, dossier de config `~/.ailiance_coder`.

## Construire depuis les sources

Pré-requis : la toolchain Rust épinglée par [`coder-rs/rust-toolchain.toml`](coder-rs/rust-toolchain.toml).

```bash
cd coder-rs
cargo build --release --bin ailiance_coder
# le binaire est dans coder-rs/target/release/ailiance_coder
```

> **Note (Linux)** : le crate de sandbox `coder-bwrap` (bubblewrap) requiert `libcap` (paquet `libcap-dev`). Sans lui, posez `AILIANCE_CODER_SKIP_BWRAP_BUILD=1` pour construire sans le sandbox bubblewrap :
> ```bash
> sudo apt install libcap-dev            # pour le sandbox complet
> # — ou, pour construire sans —
> AILIANCE_CODER_SKIP_BWRAP_BUILD=1 cargo build --release --bin ailiance_coder
> ```

### Lanceur de développement — `./coder`

Pour éviter le `cd coder-rs && cargo run`, un lanceur à la racine compile au besoin
puis exécute le binaire en transmettant les arguments, **dans le répertoire courant** :

```bash
./coder                 # TUI dans le répertoire courant
./coder exec "..."      # mode exec non interactif
./coder --version
./coder config-start    # assistant de configuration
```

Profil debug (recompilation rapide) ; le lanceur force le toolchain épinglé quel
que soit le répertoire d'appel. Autres recettes de dev dans le [`justfile`](justfile)
(nécessite [`just`](https://github.com/casey/just)) : `just test`, `just fmt`, `just clippy`.

## Installation (binaires)

> Ces canaux nécessitent une **release publiée** sur le dépôt
> `ailiance/ailiance-coder`. Les binaires standalone (Linux, macOS, Windows) sont
> produits par [`.github/workflows/release.yml`](.github/workflows/release.yml) à
> chaque tag `rust-v<version>`.

### Script d'installation — Linux / macOS

```sh
curl -fsSL https://raw.githubusercontent.com/ailiance/ailiance-coder/main/scripts/install/install.sh | sh
```

Windows (PowerShell) : [`scripts/install/install.ps1`](scripts/install/install.ps1).
Le script télécharge la tarball de la dernière release, **vérifie son empreinte
SHA-256**, l'installe sous `~/.ailiance_coder/packages/standalone/` et expose la
commande `ailiance_coder` sur le PATH (`ailiance_coder update` la met à jour).

### Image Docker

```sh
docker build -t ailiance-coder .
docker run --rm -it ailiance-coder --version
```

L'image (Debian slim) embarque `ailiance_coder` + `ripgrep` + `bubblewrap` et
provisionne `~/.ailiance_coder`.

## Configurer un endpoint compatible OpenAI

### Assistant interactif (recommandé)

La façon la plus simple est l'assistant de configuration :

```bash
export AILIANCE_CODER_API_KEY="sk-…"   # la clé doit être posée AVANT le test
ailiance_coder config-start
```

Il vous guide pour :

1. déclarer un **model provider** (identifiant, nom, `base_url`, variable d'env de la clé) ;
2. **tester sa joignabilité** via un appel `/models` — et afficher les modèles réellement servis par la gateway (avec un message clair en cas de gateway injoignable, de clé invalide `401/403`, ou de `base_url` erronée `404`) ;
3. choisir le **modèle par défaut** (dans la liste renvoyée par la gateway) ;
4. régler quelques **paramètres du projet courant** : niveau de confiance, mode sandbox, politique d'approbation.

L'assistant écrit un `config.toml` correct et **corrige automatiquement** une erreur de placement historique : `model` / `model_provider` qui s'étaient glissés sous `[tui.model_availability_nux]` (et étaient donc ignorés). Le même assistant sera bientôt disponible dans le TUI via `/config`.

### Configuration manuelle

Vous pouvez aussi écrire `~/.ailiance_coder/config.toml` à la main :

```toml
model = "votre-modele"
model_provider = "ailiance"

[model_providers.ailiance]
name = "Ailiance"
base_url = "https://api.exemple.tld/v1"
env_key = "AILIANCE_CODER_API_KEY"
wire_api = "responses"   # seul "responses" est supporté (l'API "chat" est retirée de ce fork)
```

> ⚠ `model` et `model_provider` doivent être à la **racine** du fichier, **avant** toute section `[table]`. En TOML, une clé écrite après `[tui.model_availability_nux]` appartiendrait à cette table et serait silencieusement ignorée — c'est l'erreur que `config-start` détecte et corrige.

Puis fournissez la clé et lancez l'agent :

```bash
export AILIANCE_CODER_API_KEY="sk-…"

# Mode non interactif (headless)
ailiance_coder exec "explique ce dépôt"

# Interface interactive (TUI)
ailiance_coder
```

L'endpoint cible doit implémenter `POST /responses` en streaming SSE (sémantique de l'API Responses d'OpenAI). Détails dans [`docs/reference/model-api.md`](docs/reference/model-api.md).

## Documentation

- [`docs/architecture-analyse.md`](docs/architecture-analyse.md) — vue d'ensemble de l'architecture.
- [`docs/reference/`](docs/reference/) — référence par crate : rôle et interfaces publiques de chaque fichier (122 crates), plus :
  - [`docs/reference/model-api.md`](docs/reference/model-api.md) — l'API modèle en détail + guide de configuration.
  - [`docs/reference/coder-home.md`](docs/reference/coder-home.md) — référence dev/ops du dossier `~/.ailiance_coder` (contenu, sensibilité, reset/backup).
  - [`docs/reference/crate-rename-map.md`](docs/reference/crate-rename-map.md) — table de correspondance `codex` → `coder`.
- [`docs/plans/fork-ailiance-coder.md`](docs/plans/fork-ailiance-coder.md) — plan d'implémentation du fork.
- [`docs/plans/distribution-mise-en-oeuvre-ailiance.md`](docs/plans/distribution-mise-en-oeuvre-ailiance.md) — plan de distribution (install, packaging, release, Docker).

## Organisation du code

Le workspace `coder-rs/` est documenté en détail dans [`coder-rs/README.md`](coder-rs/README.md). Crates clés :

- [`core/`](coder-rs/core) — logique de l'agent (boucle de conversation, exécution d'outils, application de patchs).
- [`cli/`](coder-rs/cli) — multitool CLI (binaire `ailiance_coder`).
- [`tui/`](coder-rs/tui) — interface terminal plein écran (Ratatui).
- [`exec/`](coder-rs/exec) — mode headless pour l'automatisation.
- [`coder-api/`](coder-rs/coder-api), [`model-provider-info/`](coder-rs/model-provider-info) — transport API « Responses » et configuration des fournisseurs.
