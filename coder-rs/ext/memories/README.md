# coder-memories-extension

Extension de couche 15 qui expose la **lecture du store de mémoires** de l'agent Coder.

Les mémoires sont des fichiers Markdown stockés dans `$CODER_HOME/memories/` et accumulés
au fil des sessions. Cette crate enregistre les contributors `coder-extension-api` et fournit :

- **Contribution de contexte prompt** : résumé de mémoire (`memory_summary.md`) tronqué à
  2 500 tokens, injecté comme fragment `developer_policy`
- **Quatre outils dédiés** sous le namespace `memories` :
  - `memories/add_ad_hoc_note` — crée une note ad-hoc à la demande de l'utilisateur
  - `memories/list` — liste fichiers et répertoires du store
  - `memories/read` — lit un fichier mémoire avec pagination par lignes
  - `memories/search` — recherche multi-requêtes (`Any`, `AllOnSameLine`, `AllWithinLines`)
- **`LocalMemoriesBackend`** : implémentation filesystem derrière le trait `MemoriesBackend`

L'accès au FS est sécurisé : symlinks, chemins cachés, `..` et traversées non-répertoire
sont rejetés.

Documentation détaillée : [`docs/crates/coder-memories-extension.md`](../../docs/crates/coder-memories-extension.md)
