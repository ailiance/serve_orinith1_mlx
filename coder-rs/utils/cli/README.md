# coder-utils-cli

Types et utilitaires CLI partagés entre les points d'entrée de Coder : arguments
`clap` normalisés, overrides de configuration, options communes et helpers de
formatage.

**Couche 5** — dépend de `coder-protocol`, `coder-shell-command`.

## Exports principaux

| Type / Fonction | Rôle |
|----------------|------|
| `SharedCliOptions` | Struct `#[clap(flatten)]` avec tous les flags partagés |
| `CliConfigOverrides` | Collecte et applique les overrides `-c key=value` (TOML) |
| `ApprovalModeCliArg` | Enum `--approval-mode` → `AskForApproval` |
| `SandboxModeCliArg` | Enum `--sandbox` → `SandboxMode` |
| `resume_command` | Génère `"coder resume <target>"` correctement échappé |
| `resume_hint` | Variante avec indication de sélection interactive |
| `format_env_display` | Formate un env map avec valeurs masquées (`KEY=*****`) |

## Utilisation typique

```rust
#[derive(Parser)]
struct Cli {
    #[clap(flatten)]
    shared: SharedCliOptions,
    #[clap(flatten)]
    config: CliConfigOverrides,
}

// Héritage d'options depuis le contexte racine
subcommand_opts.inherit_exec_root_options(&root_opts);

// Application d'overrides sur la config TOML
config.apply_on_value(&mut config_value)?;
```

Documentation détaillée : [`../../docs/crates/coder-utils-cli.md`](../../docs/crates/coder-utils-cli.md)
