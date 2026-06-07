# coder-prompts

Bibliothèque de prompts système et d'instructions de permissions : constantes
textuelles et fonctions de rendu paramétrées pour les messages envoyés au
modèle (sandbox, politique d'approbation, objectifs, revue de code, résumé de
conversation).

Documentation détaillée : [`../docs/crates/coder-prompts.md`](../docs/crates/coder-prompts.md)

## Responsabilités

- **Instructions de permissions** (`PermissionsInstructions`) : sandbox mode,
  accès réseau, politique d'approbation (`never` / `unless-trusted` /
  `on-failure` / `on-request` / `granular`), racines inscriptibles, lectures
  refusées. Implémente `ContextualUserFragment`.
- **Prompts d'objectifs** : continuation, limite de budget, mise à jour
  d'objectif — avec échappement XML du champ `objective`.
- **Prompts de revue de code** : résolution par `ReviewTarget`
  (`UncommittedChanges`, `BaseBranch`, `Commit`, `Custom`), calcul du
  merge-base via `coder-git-utils`.
- **Résultats de revue** : rendu XML des templates `exit_success` et
  `exit_interrupted`.
- **Constantes embarquées** : `HIERARCHICAL_AGENTS_MESSAGE`,
  `APPLY_PATCH_TOOL_INSTRUCTIONS`, `SUMMARIZATION_PROMPT`, `SUMMARY_PREFIX`,
  `BACKEND_PROMPT`, `START_INSTRUCTIONS`, `END_INSTRUCTIONS`, `REVIEW_PROMPT`.

Tous les textes sont stockés dans `templates/` (21 fichiers, `include_str!` à
la compilation). Aucun I/O, aucun appel réseau.

## Modules

| Module | Contenu principal |
|--------|------------------|
| `agents` | `HIERARCHICAL_AGENTS_MESSAGE` |
| `apply_patch` | `APPLY_PATCH_TOOL_INSTRUCTIONS` |
| `compact` | `SUMMARIZATION_PROMPT`, `SUMMARY_PREFIX` |
| `goals` | `continuation_prompt`, `budget_limit_prompt`, `objective_updated_prompt` |
| `permissions_instructions` | `PermissionsInstructions` |
| `realtime` | `BACKEND_PROMPT`, `START_INSTRUCTIONS`, `END_INSTRUCTIONS` |
| `review_exit` | `render_review_exit_success`, `render_review_exit_interrupted` |
| `review_request` | `resolve_review_request`, `review_prompt`, `user_facing_hint`, `ResolvedReviewRequest`, `REVIEW_PROMPT` |

## Dépendances internes

- `coder-context-fragments` — trait `ContextualUserFragment`
- `coder-execpolicy` — `Policy` (préfixes de commandes approuvés)
- `coder-git-utils` — `merge_base_with_head`
- `coder-protocol` — types de configuration et de permissions
- `coder-utils-absolute-path` — `AbsolutePathBuf`
- `coder-utils-template` — moteur de rendu `{{variable}}`

## Crates dépendantes

- `coder-core`
