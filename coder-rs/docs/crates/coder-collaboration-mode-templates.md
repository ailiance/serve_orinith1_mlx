# coder-collaboration-mode-templates

> Bibliothèque de constantes contenant les templates Markdown des quatre modes
> de collaboration de Coder, embarqués à la compilation via `include_str!`.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne ni externe) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |
| **Tests** | désactivés (`test = false`) |

---

## 1. Rôle et responsabilité

`coder-collaboration-mode-templates` expose quatre constantes `pub` de type
`&'static str`, chacune contenant le contenu d'un fichier Markdown de template
embarqué à la compilation. Ces templates définissent le comportement de
l'assistant Coder selon le mode de collaboration choisi par l'utilisateur :

| Constante | Fichier source | Mode |
|-----------|---------------|------|
| `PLAN` | `templates/plan.md` | Mode planification |
| `DEFAULT` | `templates/default.md` | Mode par défaut |
| `EXECUTE` | `templates/execute.md` | Mode exécution |
| `PAIR_PROGRAMMING` | `templates/pair_programming.md` | Mode pair programming |

**Frontières** : la crate ne charge rien depuis le disque à l'exécution, ne
modifie pas les templates, et n'expose aucune logique de sélection de mode. Le
choix du template est entièrement délégué aux consommateurs.

**Statut** : aucune dépendance externe, aucun test — crate de données pure.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** : **aucune** (stdlib uniquement via
  `include_str!`).
- **Crates dépendantes** (qui l'utilisent) : `coder-models-manager`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Quatre constantes `pub` via `include_str!`. Aucun sous-module. |
| `templates/plan.md` | — | Template Markdown du mode planification (données). |
| `templates/default.md` | — | Template Markdown du mode par défaut (données). |
| `templates/execute.md` | — | Template Markdown du mode exécution (données). |
| `templates/pair_programming.md` | — | Template Markdown du mode pair programming (données). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

_Aucun type défini._

### 4.2 Fonctions et méthodes

_Aucune fonction définie._

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `PLAN` | **pub** `&'static str` | racine | Contenu de `templates/plan.md` embarqué à la compilation. |
| `DEFAULT` | **pub** `&'static str` | racine | Contenu de `templates/default.md` embarqué à la compilation. |
| `EXECUTE` | **pub** `&'static str` | racine | Contenu de `templates/execute.md` embarqué à la compilation. |
| `PAIR_PROGRAMMING` | **pub** `&'static str` | racine | Contenu de `templates/pair_programming.md` embarqué à la compilation. |

### 4.4 API publique exportée (`pub use`)

_Aucun réexport — les constantes sont définies directement à la racine._

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_collaboration_mode_templates (lib.rs)"]
        PLAN["const PLAN: &'static str"]
        DEFAULT["const DEFAULT: &'static str"]
        EXECUTE["const EXECUTE: &'static str"]
        PP["const PAIR_PROGRAMMING: &'static str"]
    end

    subgraph files["Fichiers Markdown (embarqués à la compilation)"]
        FPLAN["templates/plan.md"]
        FDEFAULT["templates/default.md"]
        FEXECUTE["templates/execute.md"]
        FPP["templates/pair_programming.md"]
    end

    FPLAN -->|"include_str!"| PLAN
    FDEFAULT -->|"include_str!"| DEFAULT
    FEXECUTE -->|"include_str!"| EXECUTE
    FPP -->|"include_str!"| PP

    MM["coder-models-manager"] --> PLAN
    MM --> DEFAULT
    MM --> EXECUTE
    MM --> PP
```

## 6. Diagramme de flux (sélection de template à l'exécution)

```mermaid
flowchart TD
    A["coder-models-manager\nrequête de template"] --> B{"Mode de collaboration ?"}
    B -->|"plan"| C["PLAN (constante statique)"]
    B -->|"default"| D["DEFAULT (constante statique)"]
    B -->|"execute"| E["EXECUTE (constante statique)"]
    B -->|"pair_programming"| F["PAIR_PROGRAMMING (constante statique)"]
    C --> G["&'static str transmis au modèle"]
    D --> G
    E --> G
    F --> G
```

## 7. Diagramme de séquence (accès au template)

```mermaid
sequenceDiagram
    participant MM as "coder-models-manager"
    participant TMPL as "coder_collaboration_mode_templates"

    MM->>TMPL: Accès à PLAN / DEFAULT / EXECUTE / PAIR_PROGRAMMING
    note over TMPL: "Constantes statiques embarquées à la compilation"
    TMPL-->>MM: "&'static str (zéro allocation, zéro I/O)"
    MM->>MM: Utiliser le template pour construire le prompt
```

## 8. Points d'attention

- **Contenu des templates non inspecté ici** : les fichiers `.md` n'ont pas été
  lus dans ce document — seule la structure de la crate a été analysée. Toute
  modification des templates (ajout d'un mode, refonte du prompt) impacte
  directement les constantes sans changement de code Rust.
- **Pas de vérification à la compilation** : `include_str!` échoue à la
  compilation si les fichiers sont absents, mais ne valide pas le contenu. Une
  erreur dans un template ne sera détectée qu'à l'exécution (comportement du
  modèle incorrect).
- **Tests désactivés** (`test = false`) : aucune vérification automatique du
  contenu des templates. Si un template devenait invalide (ex. variable de
  prompt manquante), aucun test ne le détecterait.
- **Un seul dépendant** (`coder-models-manager`) : si ce dépendant disparaît ou
  change d'approche, la crate devient obsolète.
- **Nommage `DEFAULT`** : `DEFAULT` est un identifiant que Rust réserve dans
  certains contextes (ex. trait `Default`). Ici c'est une constante de module,
  donc sans ambiguïté, mais le nommage peut prêter à confusion.
