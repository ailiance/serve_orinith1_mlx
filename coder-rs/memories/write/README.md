# coder-memories-write

Pipeline d'écriture des mémoires persistantes de Coder.

## Rôle

Cette crate implémente le **chemin d'écriture** du système de mémoires. À chaque démarrage d'une
session racine, elle déclenche en arrière-plan un pipeline en deux phases :

- **Phase 1 — Extraction** : un modèle léger (`gpt-5.4-mini`) analyse chaque rollout (session
  passée) éligible et produit un résumé structuré (`raw_memory`, `rollout_summary`).
- **Phase 2 — Consolidation** : un agent (`gpt-5.4`) réécrit les artefacts de mémoire fichier
  (`MEMORY.md`, `memory_summary.md`, `skills/`) dans un workspace git-baseline dédié.

## Usage

Le point d'entrée principal est `start_memories_startup_task`, appelé par `coder-app-server` et
`coder-cli` au démarrage d'une session racine :

```rust,no_run
coder_memories_write::start_memories_startup_task(
    thread_manager,
    auth_manager,
    thread_id,
    thread,
    config,
    &session_source,
);
```

## Dépendants

- `coder-app-server`
- `coder-cli`

## Documentation détaillée

Voir [`docs/crates/coder-memories-write.md`](../../docs/crates/coder-memories-write.md).
