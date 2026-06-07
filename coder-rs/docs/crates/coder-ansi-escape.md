# coder-ansi-escape

> Conversion de chaînes contenant des séquences d'échappement ANSI en types
> `ratatui` (`Text<'static>` / `Line<'static>`) utilisables dans les widgets
> TUI, avec expansion des tabulations.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne workspace) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |
| **Tests** | désactivés (`test = false`) |

---

## 1. Rôle et responsabilité

`coder-ansi-escape` fournit deux fonctions pour transformer du texte ANSI brut
en valeurs ratatui prêtes à l'affichage :

- `ansi_escape(s)` → `Text<'static>` : convertit l'intégralité d'une chaîne
  (potentiellement multi-lignes) via `ansi-to-tui`.
- `ansi_escape_line(s)` → `Line<'static>` : même conversion mais attend une
  chaîne mono-ligne ; log un warning si plusieurs lignes sont détectées, retourne
  uniquement la première.

Les deux fonctions procèdent d'abord à une **expansion des tabulations** (tab →
4 espaces) pour éviter les artefacts visuels dans les vues transcript TUI où un
caractère de gouttière précède le contenu.

**Frontières** : la crate ne produit pas de rendu terminal final (pas de
`Terminal::draw`), ne gère pas les couleurs 256 ni truecolor au-delà de ce que
`ansi-to-tui` supporte, et ne contient aucun test (désactivés via `test =
false`).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `ansi-to-tui` — parseur ANSI → `ratatui::text::Text` via le trait `IntoText`.
  - `ratatui` (features : `unstable-rendered-line-info`,
    `unstable-widget-ref`) — types `Text<'static>` et `Line<'static>`.
  - `tracing` (feature `log`) — émission de warnings via `tracing::warn!` /
    `tracing::error!`.
- **Crates dépendantes** (qui l'utilisent) : `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | `expand_tabs` (privée), `ansi_escape_line` (pub), `ansi_escape` (pub). Pas de sous-modules ni de tests. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

_Aucun type propre défini._

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `expand_tabs(s: &str) -> std::borrow::Cow<'_, str>` | privé | racine | Remplace chaque `\t` par 4 espaces (allocation uniquement si `\t` présent, sinon `Borrowed`). |
| `ansi_escape_line(s: &str) -> Line<'static>` | **pub** | racine | Appelle `expand_tabs` puis `ansi_escape`. Retourne la première ligne ; log un `tracing::warn!` si plusieurs lignes détectées. Retourne `"".into()` si le résultat est vide. |
| `ansi_escape(s: &str) -> Text<'static>` | **pub** | racine | Appelle `s.into_text()` (trait `IntoText`). En cas d'erreur `NomError` ou `Utf8Error`, log via `tracing::error!` et `panic!()`. |

### 4.3 Constantes / statiques

_Aucune._

### 4.4 API publique exportée (`pub use`)

_Aucun réexport — les fonctions sont directement à la racine._

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_ansi_escape (lib.rs)"]
        ET["expand_tabs(s) → Cow privé"]
        AEL["ansi_escape_line(s) → Line pub"]
        AE["ansi_escape(s) → Text pub"]
        AEL --> ET
        AEL --> AE
    end

    A2T["ansi-to-tui\nIntoText trait"] --> AE
    RAT["ratatui\nLine, Text"] --> AEL
    RAT --> AE
    TR["tracing\nwarn!, error!"] --> AEL
    TR --> AE

    CONSUMER["coder-tui"] --> AEL
    CONSUMER --> AE
```

## 6. Diagramme de flux (ansi_escape_line)

```mermaid
flowchart TD
    A["ansi_escape_line(s: &str)"] --> B["expand_tabs(s) → Cow"]
    B --> C["ansi_escape(cow_str) → Text"]
    C --> D{"text.lines.as_slice()"}
    D -->|"[] vide"| R1["\"\""]
    D -->|"[only] une ligne"| R2["only.clone() → Line"]
    D -->|"[first, rest...] plusieurs"| WARN["tracing::warn!(first, rest)"]
    WARN --> R3["first.clone() → Line"]
```

## 7. Diagramme de séquence (rendu d'une ligne de transcript)

```mermaid
sequenceDiagram
    participant TUI as "coder-tui (widget transcript)"
    participant AEL as "ansi_escape_line"
    participant ET as "expand_tabs"
    participant AE as "ansi_escape"
    participant A2T as "ansi-to-tui (IntoText)"

    TUI->>AEL: ansi_escape_line(raw_ansi_line)
    AEL->>ET: expand_tabs(raw_ansi_line)
    ET-->>AEL: Cow (substitution tabs si besoin)
    AEL->>AE: ansi_escape(expanded)
    AE->>A2T: expanded.into_text()
    alt Parsing OK
        A2T-->>AE: Ok(Text)
        AE-->>AEL: Text
    else NomError ou Utf8Error
        A2T-->>AE: Err(...)
        AE->>AE: tracing::error! + panic!()
    end
    AEL->>AEL: Vérifier nombre de lignes
    AEL-->>TUI: Line (première ligne)
```

## 8. Points d'attention

- **`panic!()` sur erreur de parsing ANSI** : `ansi_escape` panique si
  `into_text()` retourne une erreur. La documentation de `ansi-to-tui` indique
  que `NomError` "ne devrait jamais arriver" ; néanmoins un `panic!` en
  production est risqué. Envisager de retourner un fallback (`Text::from(s)`)
  plutôt que de paniquer.
- **Tests désactivés** (`test = false`) : aucun test unitaire. La correction
  repose entièrement sur les tests de `coder-tui` qui l'utilise.
- **Features instables ratatui** : `unstable-rendered-line-info` et
  `unstable-widget-ref` sont des features non-stables de ratatui, susceptibles
  de changer à chaque release mineure.
- **Expansion de tabulations fixe à 4 espaces** : pas d'alignement sur tab
  stops. Pour les outils comme `nl` (numérotation de lignes), ce comportement
  est acceptable, mais des outputs avec une vraie logique de tabulation (code
  source, TSV) seront mal rendus.
- **`Cow` dans `expand_tabs`** : évite une allocation si la chaîne ne contient
  pas de `\t` (cas majoritaire). Optimisation correcte pour un chemin chaud de
  rendu TUI.
