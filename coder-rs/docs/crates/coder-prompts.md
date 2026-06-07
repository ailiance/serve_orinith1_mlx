# coder-prompts

> Bibliothèque de prompts système et d'instructions de permissions : constantes
> textuelles et fonctions de rendu paramétrées qui assemblent les messages
> envoyés au modèle (sandbox, politique d'approbation, objectifs, revue de code,
> résumé de conversation, etc.).

| | |
|---|---|
| **Couche** | 5 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-prompts` centralise tous les textes et la logique d'assemblage des
messages destinés au modèle de langage :

- **Instructions de permissions** (`PermissionsInstructions`) : description du
  mode sandbox filesystem (`danger-full-access`, `workspace-write`, `read-only`),
  accès réseau, politique d'approbation (`never`, `unless-trusted`, `on-failure`,
  `on-request`, `granular`), chemins écriture/blocage. Implémente
  `ContextualUserFragment` pour l'injection dans le contexte utilisateur.
- **Prompts de gestion d'objectifs** (`goals`) : prompts de continuation,
  de limite de budget, et de mise à jour d'objectif. Utilise `coder-utils-template`
  avec échappement XML pour les champs `objective`.
- **Prompts de revue de code** (`review_request`) : résolution du type de
  revue (`UncommittedChanges`, `BaseBranch`, `Commit`, `Custom`), génération du
  prompt et du hint utilisateur. Calcule le `merge_base` via `coder-git-utils`.
- **Résultats de revue** (`review_exit`) : rendu des templates XML
  `exit_success.xml` et `exit_interrupted.xml` avec normalisation des fins de
  ligne.
- **Constantes textuelles embarquées** : `HIERARCHICAL_AGENTS_MESSAGE`,
  `APPLY_PATCH_TOOL_INSTRUCTIONS`, `SUMMARIZATION_PROMPT`, `SUMMARY_PREFIX`,
  `BACKEND_PROMPT`, `START_INSTRUCTIONS`, `END_INSTRUCTIONS`, `REVIEW_PROMPT`.

Tous les textes de prompts sont stockés dans `templates/` et chargés par
`include_str!` (embedding à la compilation). La crate ne fait **aucun** I/O,
aucun appel réseau, et ne maintient aucun état mutable global hormis des
`LazyLock<Template>` (initialisés une seule fois, en lecture seule ensuite).

**Frontières** : la crate ne construit pas de payloads API, ne gère pas les
tours de conversation, et ne connaît pas les sessions.

## 2. Position architecturale

- **Dépendances internes** :
  - `coder-context-fragments` — trait `ContextualUserFragment`.
  - `coder-execpolicy` — `Policy` (liste des préfixes de commandes approuvés).
  - `coder-git-utils` — `merge_base_with_head`.
  - `coder-protocol` — types de configuration (`AskForApproval`,
    `GranularApprovalConfig`, `NetworkAccess`, `WritableRoot`, `ReviewRequest`,
    `ReviewTarget`, `ThreadGoal`, `PermissionProfile`, politiques FS/réseau).
  - `coder-utils-absolute-path` — `AbsolutePathBuf`.
  - `coder-utils-template` — `Template` (moteur de rendu `{{variable}}`).
- **Dépendances externes notables** : `anyhow` (propagation d'erreurs dans
  `review_request`).
- **Crates dépendantes** : `coder-core`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade : déclare les modules privés, réexporte l'API publique. |
| `agents` | privé (`mod`) | Constante `HIERARCHICAL_AGENTS_MESSAGE` (template embarqué). |
| `apply_patch` | privé (`mod`) | Constante `APPLY_PATCH_TOOL_INSTRUCTIONS` (template embarqué). |
| `compact` | privé (`mod`) | Constantes `SUMMARIZATION_PROMPT` et `SUMMARY_PREFIX`. |
| `goals` | privé (`mod`) | Fonctions `continuation_prompt`, `budget_limit_prompt`, `objective_updated_prompt` + helper `escape_xml_text`. |
| `goals_tests` | privé (`cfg(test)`, module externe) | Tests unitaires des prompts de gestion d'objectifs. |
| `permissions_instructions` | privé (`mod`) | Type `PermissionsInstructions`, logique d'assemblage sandbox + approbation + chemins. |
| `permissions_instructions_tests` | privé (`cfg(test)`, module externe) | Tests unitaires des instructions de permissions. |
| `realtime` | privé (`mod`) | Constantes `BACKEND_PROMPT`, `END_INSTRUCTIONS`, `START_INSTRUCTIONS`. |
| `review_exit` | privé (`mod`) | `render_review_exit_success`, `render_review_exit_interrupted`. |
| `review_exit_tests` | privé (`cfg(test)`, module externe) | Tests unitaires du rendu de sortie de revue. |
| `review_request` | privé (`mod`) | `resolve_review_request`, `review_prompt`, `user_facing_hint`, `ResolvedReviewRequest`. |
| `review_request_tests` | privé (`cfg(test)`, module externe) | Tests unitaires du rendu des prompts de revue. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct PermissionsInstructions` | **pub** | `permissions_instructions` | Texte assemblé des instructions de permissions (`text: String`). Implémente `ContextualUserFragment`. |
| `impl PermissionsInstructions` | **pub** / privé | `permissions_instructions` | `from_permission_profile(...)` (pub), `body()` (pub), `from_permissions_with_network(...)` (cfg(test)), `from_permissions_with_network_and_denied_reads(...)` (privé). |
| `impl ContextualUserFragment for PermissionsInstructions` | **pub** | `permissions_instructions` | `role() = "developer"`, `markers() = ("<permissions instructions>", "</permissions instructions>")`, `type_markers()`, `body()`. |
| `struct PermissionsPromptConfig<'a>` | privé | `permissions_instructions` | Configuration interne : `approval_policy`, `approvals_reviewer`, `exec_policy`, `exec_permission_approvals_enabled`, `request_permissions_tool_enabled`. |
| `struct ResolvedReviewRequest` | **pub** | `review_request` | `target: ReviewTarget`, `prompt: String`, `user_facing_hint: String`. |
| `impl From<ResolvedReviewRequest> for ReviewRequest` | **pub** | `review_request` | Conversion inverse avec `user_facing_hint` wrappé en `Some`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `continuation_prompt(goal: &ThreadGoal) -> String` | **pub** | `goals` | Rendu du template `goals/continuation.md` avec `objective` (échappé XML), `tokens_used`, `token_budget`, `remaining_tokens`. |
| `budget_limit_prompt(goal: &ThreadGoal) -> String` | **pub** | `goals` | Rendu du template `goals/budget_limit.md` avec budget épuisé. |
| `objective_updated_prompt(goal: &ThreadGoal) -> String` | **pub** | `goals` | Rendu du template `goals/objective_updated.md` après édition de l'objectif. |
| `escape_xml_text(input: &str) -> String` | privé | `goals` | Échappe `&`, `<`, `>` en entités XML. Protège contre l'injection dans les balises `<objective>`. |
| `PermissionsInstructions::from_permission_profile(permission_profile, approval_policy, approvals_reviewer, exec_policy, cwd, exec_permission_approvals_enabled, request_permissions_tool_enabled) -> Self` | **pub** | `permissions_instructions` | Point d'entrée principal : dérive le mode sandbox et l'accès réseau depuis le `PermissionProfile`. |
| `PermissionsInstructions::body(&self) -> String` | **pub** | `permissions_instructions` | Retourne le texte assemblé. |
| `PermissionsInstructions::from_permissions_with_network_and_denied_reads(sandbox_mode, network_access, config, writable_roots, denied_reads) -> Self` | privé | `permissions_instructions` | Assembleur interne : concatène sandbox_text, approval_text, writable_roots_text, denied_reads_text. |
| `sandbox_prompt_from_policy(file_system_policy, cwd) -> (SandboxMode, Option<Vec<WritableRoot>>)` | privé | `permissions_instructions` | Dérive le `SandboxMode` et les racines inscriptibles depuis la politique FS. |
| `network_access_from_policy(network_policy: NetworkSandboxPolicy) -> NetworkAccess` | privé | `permissions_instructions` | Mappe `NetworkSandboxPolicy` vers `NetworkAccess`. |
| `append_section(text: &mut String, section: &str)` | privé | `permissions_instructions` | Ajoute une section avec séparateur `\n` si nécessaire. |
| `approval_text(approval_policy, approvals_reviewer, exec_policy, exec_permission_approvals_enabled, request_permissions_tool_enabled) -> String` | privé | `permissions_instructions` | Sélectionne et assemble le texte d'approbation selon la politique. |
| `sandbox_text(mode: SandboxMode, network_access: NetworkAccess) -> String` | privé | `permissions_instructions` | Rendu du template de sandbox sélectionné. |
| `writable_roots_text(writable_roots: Option<Vec<WritableRoot>>) -> Option<String>` | privé | `permissions_instructions` | Formate la liste des racines inscriptibles (triées). |
| `denied_reads_text(file_system_policy, cwd) -> Option<String>` | privé | `permissions_instructions` | Formate les chemins/globs de lecture refusée. |
| `approved_command_prefixes_text(exec_policy: &Policy) -> Option<String>` | privé | `permissions_instructions` | Formate les préfixes de commandes approuvés depuis la `Policy`. |
| `granular_prompt_intro_text() -> &'static str` | privé | `permissions_instructions` | Texte d'introduction pour le mode `granular`. |
| `request_permissions_tool_prompt_section() -> &'static str` | privé | `permissions_instructions` | Section statique décrivant l'outil `request_permissions`. |
| `granular_instructions(granular_config, exec_policy, exec_permission_approvals_enabled, request_permissions_tool_enabled) -> String` | privé | `permissions_instructions` | Assemble les instructions granulaires : catégories autorisées/rejetées + sections optionnelles. |
| `resolve_review_request(request: ReviewRequest, cwd: &AbsolutePathBuf) -> anyhow::Result<ResolvedReviewRequest>` | **pub** | `review_request` | Résout le prompt, le target et le hint utilisateur depuis un `ReviewRequest`. |
| `review_prompt(target: &ReviewTarget, cwd: &AbsolutePathBuf) -> anyhow::Result<String>` | **pub** | `review_request` | Génère le prompt de revue selon le `ReviewTarget` (uncommitted, base branch, commit, custom). |
| `user_facing_hint(target: &ReviewTarget) -> String` | **pub** | `review_request` | Description courte lisible du target (pour l'interface). |
| `render_review_prompt<'a, const N>(template, variables) -> String` | privé | `review_request` | Rendu d'un `Template` avec panique sur erreur (templates embarqués). |
| `render_review_exit_success(results: &str) -> String` | **pub** | `review_exit` | Rendu de `review/exit_success.xml` avec le champ `results`. |
| `render_review_exit_interrupted() -> String` | **pub** | `review_exit` | Retourne le contenu de `review/exit_interrupted.xml` (normalisé CRLF→LF). |
| `normalize_review_template_line_endings(template: &str) -> Cow<'_, str>` | privé | `review_exit` | Normalise `\r\n` et `\r` en `\n`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `HIERARCHICAL_AGENTS_MESSAGE` | **pub** `const &str` | `agents` | `include_str!("../templates/agents/hierarchical.md")` |
| `APPLY_PATCH_TOOL_INSTRUCTIONS` | **pub** `const &str` | `apply_patch` | `include_str!("../templates/apply_patch_tool_instructions.md")` |
| `SUMMARIZATION_PROMPT` | **pub** `const &str` | `compact` | `include_str!("../templates/compact/prompt.md")` |
| `SUMMARY_PREFIX` | **pub** `const &str` | `compact` | `include_str!("../templates/compact/summary_prefix.md")` |
| `BACKEND_PROMPT` | **pub** `const &str` | `realtime` | `include_str!("../templates/realtime/backend_prompt.md")` |
| `END_INSTRUCTIONS` | **pub** `const &str` | `realtime` | `include_str!("../templates/realtime/realtime_end.md")` |
| `START_INSTRUCTIONS` | **pub** `const &str` | `realtime` | `include_str!("../templates/realtime/realtime_start.md")` |
| `REVIEW_PROMPT` | **pub** `const &str` | `review_request` | `include_str!("../templates/review/rubric.md")` |
| `APPROVAL_POLICY_NEVER` | privé `const &str` | `permissions_instructions` | `include_str!("../templates/permissions/approval_policy/never.md")` |
| `APPROVAL_POLICY_UNLESS_TRUSTED` | privé `const &str` | `permissions_instructions` | `include_str!("../templates/permissions/approval_policy/unless_trusted.md")` |
| `APPROVAL_POLICY_ON_FAILURE` | privé `const &str` | `permissions_instructions` | `include_str!("../templates/permissions/approval_policy/on_failure.md")` |
| `APPROVAL_POLICY_ON_REQUEST_RULE` | privé `const &str` | `permissions_instructions` | `include_str!("../templates/permissions/approval_policy/on_request.md")` |
| `APPROVAL_POLICY_ON_REQUEST_RULE_REQUEST_PERMISSION` | privé `const &str` | `permissions_instructions` | `include_str!("../templates/permissions/approval_policy/on_request_rule_request_permission.md")` |
| `AUTO_REVIEW_APPROVAL_SUFFIX` | privé `const &str` | `permissions_instructions` | Suffixe statique ajouté pour `ApprovalsReviewer::AutoReview` (sauf `AskForApproval::Never`). |
| `SANDBOX_MODE_DANGER_FULL_ACCESS` | privé `const &str` | `permissions_instructions` | `include_str!("../templates/permissions/sandbox_mode/danger_full_access.md")` |
| `SANDBOX_MODE_WORKSPACE_WRITE` | privé `const &str` | `permissions_instructions` | `include_str!("../templates/permissions/sandbox_mode/workspace_write.md")` |
| `SANDBOX_MODE_READ_ONLY` | privé `const &str` | `permissions_instructions` | `include_str!("../templates/permissions/sandbox_mode/read_only.md")` |
| `SANDBOX_MODE_DANGER_FULL_ACCESS_TEMPLATE` | privé `static LazyLock<Template>` | `permissions_instructions` | Template parsé depuis `danger_full_access.md`. Panique si invalide. |
| `SANDBOX_MODE_WORKSPACE_WRITE_TEMPLATE` | privé `static LazyLock<Template>` | `permissions_instructions` | Template parsé depuis `workspace_write.md`. |
| `SANDBOX_MODE_READ_ONLY_TEMPLATE` | privé `static LazyLock<Template>` | `permissions_instructions` | Template parsé depuis `read_only.md`. |
| `CONTINUATION_PROMPT_TEMPLATE` | privé `static LazyLock<Template>` | `goals` | Template parsé depuis `goals/continuation.md`. |
| `BUDGET_LIMIT_PROMPT_TEMPLATE` | privé `static LazyLock<Template>` | `goals` | Template parsé depuis `goals/budget_limit.md`. |
| `OBJECTIVE_UPDATED_PROMPT_TEMPLATE` | privé `static LazyLock<Template>` | `goals` | Template parsé depuis `goals/objective_updated.md`. |
| `REVIEW_EXIT_SUCCESS_TEMPLATE` | privé `static LazyLock<Template>` | `review_exit` | Template parsé depuis `review/exit_success.xml`. |
| `BASE_BRANCH_PROMPT_BACKUP` | privé `const &str` | `review_request` | Template littéral de fallback pour revue base-branch (sans merge-base). |
| `BASE_BRANCH_PROMPT` | privé `const &str` | `review_request` | Template littéral pour revue base-branch (avec merge-base SHA). |
| `BASE_BRANCH_PROMPT_BACKUP_TEMPLATE` | privé `static LazyLock<Template>` | `review_request` | Template parsé depuis `BASE_BRANCH_PROMPT_BACKUP`. |
| `BASE_BRANCH_PROMPT_TEMPLATE` | privé `static LazyLock<Template>` | `review_request` | Template parsé depuis `BASE_BRANCH_PROMPT`. |
| `COMMIT_PROMPT_WITH_TITLE` | privé `const &str` | `review_request` | Template littéral pour revue d'un commit avec titre. |
| `COMMIT_PROMPT` | privé `const &str` | `review_request` | Template littéral pour revue d'un commit sans titre. |
| `COMMIT_PROMPT_WITH_TITLE_TEMPLATE` | privé `static LazyLock<Template>` | `review_request` | Template parsé depuis `COMMIT_PROMPT_WITH_TITLE`. |
| `COMMIT_PROMPT_TEMPLATE` | privé `static LazyLock<Template>` | `review_request` | Template parsé depuis `COMMIT_PROMPT`. |
| `UNCOMMITTED_PROMPT` | privé `const &str` | `review_request` | Prompt statique pour la revue des changements non commités. |
| `REVIEW_EXIT_INTERRUPTED_TEMPLATE_TEXT` | privé `const &str` | `review_exit` | `include_str!("../templates/review/exit_interrupted.xml")` |
| `REVIEW_EXIT_SUCCESS_TEMPLATE_TEXT` | privé `const &str` | `review_exit` | `include_str!("../templates/review/exit_success.xml")` |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `HIERARCHICAL_AGENTS_MESSAGE` | `agents::HIERARCHICAL_AGENTS_MESSAGE` |
| `APPLY_PATCH_TOOL_INSTRUCTIONS` | `apply_patch::APPLY_PATCH_TOOL_INSTRUCTIONS` |
| `SUMMARIZATION_PROMPT` | `compact::SUMMARIZATION_PROMPT` |
| `SUMMARY_PREFIX` | `compact::SUMMARY_PREFIX` |
| `budget_limit_prompt` | `goals::budget_limit_prompt` |
| `continuation_prompt` | `goals::continuation_prompt` |
| `objective_updated_prompt` | `goals::objective_updated_prompt` |
| `PermissionsInstructions` | `permissions_instructions::PermissionsInstructions` |
| `BACKEND_PROMPT` | `realtime::BACKEND_PROMPT` |
| `END_INSTRUCTIONS` | `realtime::END_INSTRUCTIONS` |
| `START_INSTRUCTIONS` | `realtime::START_INSTRUCTIONS` |
| `render_review_exit_interrupted` | `review_exit::render_review_exit_interrupted` |
| `render_review_exit_success` | `review_exit::render_review_exit_success` |
| `REVIEW_PROMPT` | `review_request::REVIEW_PROMPT` |
| `ResolvedReviewRequest` | `review_request::ResolvedReviewRequest` |
| `resolve_review_request` | `review_request::resolve_review_request` |
| `review_prompt` | `review_request::review_prompt` |
| `user_facing_hint` | `review_request::user_facing_hint` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_prompts"]
        LIB["lib.rs (façade pub use)"]

        subgraph const_modules["Modules de constantes (include_str!)"]
            AGENTS["mod agents\nHIERARCHICAL_AGENTS_MESSAGE"]
            PATCH["mod apply_patch\nAPPLY_PATCH_TOOL_INSTRUCTIONS"]
            COMPACT["mod compact\nSUMMARIZATION_PROMPT\nSUMMARY_PREFIX"]
            RT["mod realtime\nBACKEND_PROMPT\nSTART/END_INSTRUCTIONS"]
        end

        subgraph logic_modules["Modules avec logique de rendu"]
            GOALS["mod goals\ncontinuation_prompt\nbudget_limit_prompt\nobjective_updated_prompt\nescape_xml_text"]
            PERMS["mod permissions_instructions\nPermissionsInstructions\nassemblage sandbox + approbation"]
            REXIT["mod review_exit\nrender_review_exit_success\nrender_review_exit_interrupted"]
            RREQ["mod review_request\nresolve_review_request\nreview_prompt\nuser_facing_hint"]
        end

        LIB --> AGENTS
        LIB --> PATCH
        LIB --> COMPACT
        LIB --> RT
        LIB --> GOALS
        LIB --> PERMS
        LIB --> REXIT
        LIB --> RREQ
    end

    subgraph templates["templates/ (embed à la compilation)"]
        T_AGENTS["agents/hierarchical.md"]
        T_PATCH["apply_patch_tool_instructions.md"]
        T_COMPACT["compact/prompt.md\ncompact/summary_prefix.md"]
        T_RT["realtime/backend_prompt.md\nrealtime_start.md\nrealtime_end.md"]
        T_GOALS["goals/continuation.md\nbudget_limit.md\nobjective_updated.md"]
        T_PERMS["permissions/sandbox_mode/*.md\npermissions/approval_policy/*.md"]
        T_REVIEW["review/rubric.md\nexit_success.xml\nexit_interrupted.xml"]
    end

    AGENTS -.->|include_str| T_AGENTS
    PATCH -.->|include_str| T_PATCH
    COMPACT -.->|include_str| T_COMPACT
    RT -.->|include_str| T_RT
    GOALS -.->|include_str + LazyLock Template| T_GOALS
    PERMS -.->|include_str + LazyLock Template| T_PERMS
    RREQ -.->|include_str + LazyLock Template| T_REVIEW
    REXIT -.->|include_str + LazyLock Template| T_REVIEW

    subgraph deps["Dépendances internes"]
        CTX["coder-context-fragments\nContextualUserFragment"]
        EXEC["coder-execpolicy\nPolicy"]
        GIT["coder-git-utils\nmerge_base_with_head"]
        PROTO["coder-protocol\nAskForApproval / ThreadGoal\nReviewRequest / PermissionProfile\npolitiques FS/réseau"]
        ABSPATH["coder-utils-absolute-path\nAbsolutePathBuf"]
        TMPL["coder-utils-template\nTemplate"]
    end

    PERMS -.-> CTX
    PERMS -.-> EXEC
    PERMS -.-> PROTO
    PERMS -.-> ABSPATH
    PERMS -.-> TMPL
    GOALS -.-> PROTO
    GOALS -.-> TMPL
    RREQ -.-> GIT
    RREQ -.-> PROTO
    RREQ -.-> ABSPATH
    RREQ -.-> TMPL
    REXIT -.-> TMPL
```

## 6. Diagramme de flux (assemblage des instructions de permissions)

```mermaid
flowchart TD
    A["PermissionsInstructions::from_permission_profile(profile, approval_policy, approvals_reviewer, exec_policy, cwd, ...)"] --> B["sandbox_prompt_from_policy(fs_policy, cwd)\n→ (SandboxMode, Option writable_roots)"]
    B --> C["network_access_from_policy(network_policy)\n→ NetworkAccess"]
    C --> D["from_permissions_with_network_and_denied_reads(mode, access, config, roots, denied)"]
    D --> E["sandbox_text(mode, access)\n→ rendu template sandbox"]
    E --> F["approval_text(policy, reviewer, exec_policy, ...)\n→ texte approbation"]
    F --> G{"writable_roots ?"}
    G -->|Oui| H["writable_roots_text → section racines inscriptibles"]
    G -->|Non| I["(ignoré)"]
    H --> J{"denied_reads ?"}
    I --> J
    J -->|Oui| K["denied_reads_text → section lectures refusées"]
    J -->|Non| L["(ignoré)"]
    K --> M["PermissionsInstructions { text }"]
    L --> M

    subgraph "approval_text (détail)"
        AP1{"AskForApproval ?"}
        AP1 -->|Never| AP2["APPROVAL_POLICY_NEVER"]
        AP1 -->|UnlessTrusted| AP3["APPROVAL_POLICY_UNLESS_TRUSTED\n+ section request_permissions si activé"]
        AP1 -->|OnFailure| AP4["APPROVAL_POLICY_ON_FAILURE\n+ section request_permissions si activé"]
        AP1 -->|OnRequest| AP5["on_request_instructions()\n→ règle + préfixes approuvés + outil optionnel"]
        AP1 -->|Granular| AP6["granular_instructions()\n→ catégories autorisées/rejetées"]
        AP2 --> AP7{"ApprovalsReviewer == AutoReview\net policy != Never ?"}
        AP3 --> AP7
        AP4 --> AP7
        AP5 --> AP7
        AP6 --> AP7
        AP7 -->|Oui| AP8["Ajoute AUTO_REVIEW_APPROVAL_SUFFIX"]
        AP7 -->|Non| AP9["texte final"]
        AP8 --> AP9
    end
```

## 7. Diagramme de séquence (génération d'un prompt de revue de code)

```mermaid
sequenceDiagram
    participant Core as "coder-core"
    participant Lib as "coder_prompts"
    participant RReq as "review_request"
    participant Git as "coder-git-utils"

    Core->>Lib: resolve_review_request(ReviewRequest { target: BaseBranch { branch }, .. }, cwd)
    Lib->>RReq: review_prompt(target, cwd)
    RReq->>Git: merge_base_with_head(cwd, "main")
    Git-->>RReq: Some("abc123def") ou None

    alt merge base trouvé
        RReq->>RReq: render_review_prompt(BASE_BRANCH_PROMPT_TEMPLATE, [base_branch, merge_base_sha])
        RReq-->>Lib: "Review … merge base abc123def. Run git diff abc123def …"
    else merge base introuvable
        RReq->>RReq: render_review_prompt(BASE_BRANCH_PROMPT_BACKUP_TEMPLATE, [branch])
        RReq-->>Lib: "Review … Start by finding the merge diff …"
    end

    Lib->>RReq: user_facing_hint(target)
    RReq-->>Lib: "changes against 'main'"
    Lib-->>Core: ResolvedReviewRequest { target, prompt, user_facing_hint }
```

## 8. Points d'attention

- **Paniques sur templates invalides** : tous les `LazyLock<Template>` utilisent
  `unwrap_or_else(|err| panic!(...))` à l'initialisation, et les fonctions de
  rendu utilisent également `unwrap_or_else(|err| panic!(...))`. C'est
  intentionnel : un template embarqué invalide est une erreur de programmation
  détectée à la première utilisation (et donc couverte par les tests). En
  production, les templates étant `include_str!`, l'échec ne peut survenir qu'à
  la compilation si les fichiers sont absents.
- **Échappement XML dans les prompts d'objectifs** : `escape_xml_text` protège
  contre l'injection XML dans les balises `<objective>` /
  `<untrusted_objective>`. Les tests vérifient explicitement ce cas (test
  `goal_prompts_escape_objective_delimiters`).
- **Normalisation des fins de ligne** dans `review_exit` : les templates XML
  peuvent contenir `\r\n` selon l'OS de build. `normalize_review_template_line_endings`
  est appliqué systématiquement pour garantir des sorties déterministes.
- **Templates review_request littéraux** : `BASE_BRANCH_PROMPT`, `COMMIT_PROMPT`
  etc. sont des constantes `&str` inline (pas de fichier `include_str!`), parsées
  en `LazyLock<Template>`. Toute modification doit mettre à jour les tests
  correspondants dans `review_request_tests.rs`.
- **`PermissionsInstructions::from_permissions_with_network`** est marqué
  `#[cfg(test)]` : elle n'est accessible qu'aux tests, évitant une API publique
  de test dans le binaire de production.
- **Pas de gestion d'erreur sur `format_allow_prefixes`** : la fonction retourne
  `Option<String>` et le résultat vide est filtré silencieusement.
  `approved_command_prefixes_text` applique `.filter(|s| !s.is_empty())` pour
  éviter une section vide.
- **Arborescence de templates** : 21 fichiers dans `templates/` couvrant 7
  sous-répertoires. Les fichiers `.xml` (review) et `.md` (tout le reste)
  utilisent le même moteur `coder-utils-template` basé sur `{{variable}}`.
