# coder-utils-cli

> Bibliothèque de types et d'utilitaires CLI partagés entre les points d'entrée
> de Coder : arguments `clap` normalisés pour le mode sandbox, le mode
> d'approbation, les overrides de configuration, les options communes et la
> génération de commandes `coder resume`.

| | |
|---|---|
| **Couche** | 5 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-cli` factorise les fragments CLI réutilisés par plusieurs binaires
et crates de Coder. Elle évite la duplication de la définition des arguments
`clap` et de leur logique de fusion entre sous-commandes.

Responsabilités :

- **`ApprovalModeCliArg`** : enum `clap::ValueEnum` pour `--approval-mode`,
  avec conversion vers `AskForApproval` du protocole.
- **`SandboxModeCliArg`** : enum `clap::ValueEnum` pour `--sandbox` / `-s`,
  avec conversion vers `SandboxMode` du protocole.
- **`CliConfigOverrides`** : collecte des overrides `-c key=value`, les parse
  (TOML avec repli chaîne brute) et les applique sur un `toml::Value`.
- **`SharedCliOptions`** : struct `clap::Args` aplatissable (`#[clap(flatten)]`)
  contenant tous les flags partagés (modèle, OSS, profil, sandbox, images,
  répertoires supplémentaires, etc.) avec deux méthodes de fusion hiérarchique.
- **`resume_command` / `resume_hint`** : génération de la commande
  `coder resume <target>` correctement échappée.
- **`format_env_display`** : formatage sécurisé (valeurs masquées) d'un
  environnement pour affichage dans les logs.

**Frontières** : la crate ne lit aucun fichier de configuration, ne fait aucune
I/O, et ne dépend d'aucune logique métier — elle porte uniquement des types et
des transformations sans état.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-protocol` — `ThreadId`, `AskForApproval`, `SandboxMode`,
    `ProfileV2Name` (réexporté)
  - `coder-shell-command` — `shlex_join` (formatage de la commande resume),
    `parse_command` (utilisé via `coder-protocol::parse_command::ParsedCommand`)
- **Dépendances externes notables** :
  - `clap` (features `derive`, `wrap_help`) — parsing CLI
  - `serde` — `Serialize`/`Deserialize` pour `CliConfigOverrides`
  - `toml` — parsing des valeurs d'override et application sur `toml::Value`
- **Crates dépendantes** :
  `coder-app-server`, `coder-app-server-test-client`, `coder-cli`,
  `coder-cloud-tasks`, `coder-exec`, `coder-mcp-server`, `coder-tui`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Déclare les modules, réexporte l'API publique. |
| `approval_mode_cli_arg` | privé | `ApprovalModeCliArg` + conversion `AskForApproval`. |
| `config_override` | privé | `CliConfigOverrides` : collecte, parsing TOML, application sur `Value`. |
| `format_env_display` | `pub(crate)` | `format_env_display` : masquage des valeurs d'environnement. |
| `resume_command` | privé | `resume_command` / `resume_hint` : génération de commandes resume. |
| `sandbox_mode_cli_arg` | privé | `SandboxModeCliArg` + conversion `SandboxMode`. |
| `shared_options` | privé | `SharedCliOptions` et ses deux méthodes de fusion. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum ApprovalModeCliArg` | **pub** | `approval_mode_cli_arg` | `Untrusted`, `OnFailure` (deprecated), `OnRequest`, `Never`. Dérive `clap::ValueEnum`, kebab-case. |
| `impl From<ApprovalModeCliArg> for AskForApproval` | pub | `approval_mode_cli_arg` | Mapping 1-1 vers les variantes du protocole. |
| `struct CliConfigOverrides` | **pub** | `config_override` | `raw_overrides: Vec<String>`. Dérive `clap::Parser`, `Debug`, `Default`, `Clone`. |
| `impl CliConfigOverrides` | pub | `config_override` | `prepend_root_overrides`, `parse_overrides`, `apply_on_value`. |
| `enum SandboxModeCliArg` | **pub** | `sandbox_mode_cli_arg` | `ReadOnly`, `WorkspaceWrite`, `DangerFullAccess`. Dérive `clap::ValueEnum`, kebab-case. |
| `impl From<SandboxModeCliArg> for SandboxMode` | pub | `sandbox_mode_cli_arg` | Mapping 1-1 vers `SandboxMode` du protocole. |
| `struct SharedCliOptions` | **pub** | `shared_options` | Tous les flags partagés : `images`, `model`, `oss`, `oss_provider`, `config_profile_v2`, `sandbox_mode`, `dangerously_bypass_approvals_and_sandbox`, `bypass_hook_trust`, `cwd`, `add_dir`. Dérive `clap::Args`, `Clone`, `Debug`, `Default`. |
| `impl SharedCliOptions` | pub | `shared_options` | `inherit_exec_root_options`, `apply_subcommand_overrides`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `CliConfigOverrides::prepend_root_overrides(&mut self, root_overrides: Self)` | **pub** | `config_override` | Insère les overrides racine en tête de liste (priorité inférieure aux overrides sous-commande). |
| `CliConfigOverrides::parse_overrides(&self) -> Result<Vec<(String, toml::Value)>, String>` | **pub** | `config_override` | Parse chaque `"key=value"` : tente TOML, repli chaîne brute sans guillemets. Canonicalise `use_legacy_landlock` → `features.use_legacy_landlock`. |
| `CliConfigOverrides::apply_on_value(&self, target: &mut toml::Value) -> Result<(), String>` | **pub** | `config_override` | Applique tous les overrides parsés sur `target` (crée les tables intermédiaires). |
| `canonicalize_override_key(key: &str) -> String` | privé | `config_override` | Alias `use_legacy_landlock` → `features.use_legacy_landlock`. |
| `apply_single_override(root: &mut toml::Value, path: &str, value: toml::Value)` | privé | `config_override` | Descend le chemin pointé, crée les tables manquantes, remplace la feuille. |
| `parse_toml_value(raw: &str) -> Result<toml::Value, toml::de::Error>` | privé | `config_override` | Parse via `_x_ = <raw>` en table temporaire. |
| `format_env_display(env: Option<&HashMap<String, String>>, env_vars: &[S]) -> String` | **pub** | `format_env_display` | Retourne `"-"` si vide, sinon `"KEY=*****, KEY2=*****"` (clés triées pour le map, ordre brut pour le slice). |
| `resume_command(thread_name: Option<&str>, thread_id: Option<ThreadId>) -> Option<String>` | **pub** | `resume_command` | Construit `"coder resume <target>"` (name préféré sur id). Préfixe `-- ` si target commence par `-`. |
| `resume_hint(thread_name: Option<&str>, thread_id: Option<ThreadId>) -> Option<String>` | **pub** | `resume_command` | Comme `resume_command` mais si name ET id présents, retourne `"coder resume, then select <name> (<id>)"`. Exige `thread_id`. |
| `SharedCliOptions::inherit_exec_root_options(&mut self, root: &Self)` | **pub** | `shared_options` | Hérite les valeurs du contexte racine pour les champs non explicitement définis dans `self`. Fusionne `images` et `add_dir` (root en tête). |
| `SharedCliOptions::apply_subcommand_overrides(&mut self, subcommand: Self)` | **pub** | `shared_options` | Applique les overrides d'une sous-commande sur `self` ; le sandbox n'est écrasé que si la sous-commande l'a explicitement sélectionné. |

### 4.3 Constantes / statiques

Aucune constante ou statique définie dans cette crate.

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `ApprovalModeCliArg` | `approval_mode_cli_arg::ApprovalModeCliArg` |
| `ProfileV2Name` | `coder_protocol::config_types::ProfileV2Name` (réexport de dépendance) |
| `CliConfigOverrides` | `config_override::CliConfigOverrides` |
| `format_env_display` | `format_env_display::format_env_display` |
| `resume_command` | `resume_command::resume_command` |
| `resume_hint` | `resume_command::resume_hint` |
| `SandboxModeCliArg` | `sandbox_mode_cli_arg::SandboxModeCliArg` |
| `SharedCliOptions` | `shared_options::SharedCliOptions` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_utils_cli"]
        LIB["lib.rs (facade pub use)"]
        AM["approval_mode_cli_arg\nApprovalModeCliArg"]
        CO["config_override\nCliConfigOverrides"]
        FE["format_env_display\nformat_env_display"]
        RC["resume_command\nresume_command / resume_hint"]
        SM["sandbox_mode_cli_arg\nSandboxModeCliArg"]
        SO["shared_options\nSharedCliOptions"]
        LIB --> AM
        LIB --> CO
        LIB --> FE
        LIB --> RC
        LIB --> SM
        LIB --> SO
        SO --> SM
    end

    AM -->|"AskForApproval"| PROT["coder-protocol"]
    SM -->|"SandboxMode"| PROT
    RC -->|"ThreadId, shlex_join"| SHELL["coder-shell-command / coder-protocol"]
    CO -->|"toml::Value"| TOML["toml"]
    AM & SM & SO & CO -->|"ValueEnum, Args, Parser"| CLAP["clap"]
```

## 6. Diagramme de flux (application d'overrides de configuration)

```mermaid
flowchart TD
    A["CliConfigOverrides::apply_on_value(target)"] --> B["parse_overrides()"]
    B --> C["Pour chaque raw_override\n'key=value'"]
    C --> D["split sur premier '='"]
    D --> E["parse_toml_value(value_str)"]
    E --> F{"TOML valide ?"}
    F -->|oui| G["toml::Value parse"]
    F -->|non| H["Value::String(trim_quotes)"]
    G --> I["canonicalize_override_key(key)"]
    H --> I
    I --> J["apply_single_override(target, path, value)"]
    J --> K["Descend path.split('.'), cree tables"]
    K --> L["Insere valeur en feuille"]
    L --> M{"Autres overrides ?"}
    M -->|oui| C
    M -->|non| N["Ok(())"]
```

## 7. Diagramme de séquence (héritage d'options CLI entre contextes)

```mermaid
sequenceDiagram
    participant Root as CLI racine
    participant Sub as Sous-commande
    participant Opt as SharedCliOptions

    Root->>Opt: parse root flags (model, sandbox, profile...)
    Sub->>Opt: parse subcommand flags
    Root->>Opt: prepend_root_overrides(root_config_overrides)
    Sub->>Opt: inherit_exec_root_options(root_options)
    note over Opt: model, oss, profile herites si non definis
    note over Opt: images et add_dir fusionnes (root en tete)
    Sub->>Opt: apply_subcommand_overrides(sub_options)
    note over Opt: sandbox n'est ecrase que si\nsub l'a explicitement selectionne
    Opt-->>Sub: SharedCliOptions final unifie
```

## 8. Points d'attention

- **`format_env_display` est `pub(crate)`** dans son module mais réexporté
  `pub` depuis `lib.rs` — la fonction est donc accessible à l'extérieur bien
  que le module soit restreint.
- **Logique de priorité sandbox complexe** : `SharedCliOptions` maintient deux
  champs interdépendants (`sandbox_mode` et `dangerously_bypass_approvals_and_sandbox`).
  L'héritage et l'override ne propagent le sandbox racine que si la sous-commande
  n'en a pas sélectionné explicitement. C'est correct mais subtil ; cf.
  `self_selected_sandbox_mode` dans `inherit_exec_root_options`.
- **`apply_single_override` sur un nœud non-Table** : si un chemin traverse un
  nœud qui n'est pas une `Table`, le nœud est silencieusement remplacé par une
  nouvelle table. Cela peut écraser des valeurs scalaires existantes sans
  avertissement.
- **Alias `use_legacy_landlock`** : `canonicalize_override_key` est la seule
  transformation de clé — un alias de migration codé en dur. À supprimer
  lorsque les utilisateurs auront migré vers `features.use_legacy_landlock`.
- **Pas d'`unsafe`**, pas de `unwrap` dans le code de production.
- **`ProfileV2Name` réexporté depuis `coder-protocol`** : les crates dépendantes
  n'ont pas besoin d'importer `coder-protocol` directement pour ce type.
