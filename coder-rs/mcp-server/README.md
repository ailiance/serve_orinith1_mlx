# coder-mcp-server

Serveur MCP (Model Context Protocol) exposé par Coder.

## Rôle

Ce crate fournit un **serveur MCP autonome** qui permet à un LLM hôte de lancer et piloter
des sessions Coder complètes. Le transport est JSON-RPC 2.0 ligne-par-ligne sur stdin/stdout.

## Outils MCP exposés

| Outil | Description |
|-------|-------------|
| `coder` | Démarre une nouvelle session Coder avec un prompt initial et une configuration optionnelle (modèle, répertoire, sandbox, politique d'approbation, instructions, surcharges config). |
| `coder-reply` | Continue une session existante identifiée par son `threadId`. |

Les événements de session (`EventMsg`) sont retransmis au client MCP comme notifications
`coder/event`. Les demandes d'approbation de commandes shell et de patches sont déléguées
au client via `elicitation/create`.

## Usage

Le binaire `coder-mcp-server` est lancé par `coder mcp` :

```sh
coder mcp
```

La lib s'utilise via `run_main` :

```rust,no_run
coder_mcp_server::run_main(
    arg0_paths,
    CliConfigOverrides::default(),
    /*strict_config*/ false,
).await?;
```

## Dépendants

- `coder-cli`

## Documentation détaillée

Voir [`docs/crates/coder-mcp-server.md`](../docs/crates/coder-mcp-server.md).
