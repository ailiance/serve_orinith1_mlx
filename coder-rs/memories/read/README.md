# coder-memories-read

Lecture et classification des mémoires Coder : parsing des citations XML issues
des réponses du modèle, chemin racine des mémoires, et classification des accès
par type de fichier pour la télémétrie.

**Couche 5** — dépend de `coder-protocol`, `coder-shell-command`, `coder-utils-absolute-path`.

## API principale

```rust
// Chemin racine des mémoires
let root = memory_root(&coder_home); // <coder_home>/memories

// Parsing des citations produites par le modèle
let citation = parse_memory_citation(response_strings);
let thread_ids = thread_ids_from_memory_citation(&citation.unwrap());

// Classification d'une commande shell pour la télémétrie
let kinds = memories_usage_kinds_from_command(&["cat", "~/.coder/memories/MEMORY.md"]);
// → vec![MemoriesUsageKind::MemoryMd]
```

## Types de mémoire classifiés

| Variante | Fichier / Dossier |
|----------|-------------------|
| `MemoryMd` | `memories/MEMORY.md` |
| `MemorySummary` | `memories/memory_summary.md` |
| `RawMemories` | `memories/raw_memories.md` |
| `RolloutSummaries` | `memories/rollout_summaries/` |
| `Skills` | `memories/skills/` |

Métrique OTel : `coder.memories.usage` (constante `MEMORIES_USAGE_METRIC`).

Documentation détaillée : [`../../docs/crates/coder-memories-read.md`](../../docs/crates/coder-memories-read.md)
