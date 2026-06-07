# coder-execpolicy

> Moteur de politique d'exécution : parse des fichiers de règles Starlark
> (`prefix_rule`, `network_rule`, `host_executable`) et évalue chaque commande
> pour produire une décision `allow` / `prompt` / `forbidden`.
> Expose également un binaire CLI `coder-execpolicy check`.

- **Couche** : 1 · **Type** : lib + bin
- **Dépend de** (interne) : `coder-utils-absolute-path`
- **Utilisée par** : `coder-cli`, `coder-config`, `coder-core`, `coder-prompts`, `coder-protocol`

📖 Documentation détaillée : [../docs/crates/coder-execpolicy.md](../docs/crates/coder-execpolicy.md)
