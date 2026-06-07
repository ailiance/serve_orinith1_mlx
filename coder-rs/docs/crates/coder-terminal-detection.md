# coder-terminal-detection

> Détecte le terminal actif à partir des variables d'environnement du processus,
> expose des métadonnées structurées (`TerminalInfo`) et produit un token
> User-Agent sanitisé pour OpenTelemetry et la configuration du TUI.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-terminal-detection` inspecte les variables d'environnement (`TERM_PROGRAM`,
`TERM_PROGRAM_VERSION`, `WEZTERM_VERSION`, `KITTY_WINDOW_ID`, `WT_SESSION`, etc.)
pour identifier le terminal hôte et les multiplexeurs actifs (tmux, Zellij).
Elle produit :

- Un type `TerminalInfo` structuré (nom catégorisé + version + multiplexeur).
- Un accesseur `user_agent()` retournant un token sanitisé (caractères invalides
  remplacés par `_`) utilisable directement dans un en-tête HTTP `User-Agent`.
- Un accesseur `terminal_info()` retournant le `TerminalInfo` complet mis en cache
  via `OnceLock` (détection effectuée une seule fois par processus).

**Frontières** : la crate ne fait **aucune** décision de rendu ou d'UI ; elle ne
dépend d'aucune autre crate du workspace. Elle peut exécuter deux sous-processus
externes (`tmux display-message` et `zellij --version`) en best-effort pour
enrichir les métadonnées du multiplexeur. L'environnement est injectable via le
trait `Environment` pour faciliter les tests.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `tracing` — émission d'un avertissement `warn!` quand une variable
    d'environnement contient une valeur non-UTF-8.
  - `pretty_assertions` (dev) — assertions de test lisibles.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-cli`, `coder-core`, `coder-login`, `coder-memories-write`, `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Définit tous les types publics et privés, l'API publique (`terminal_info`, `user_agent`), la logique de détection et les helpers. |
| `terminal_tests` | privé (`#[cfg(test)]`, chemin `src/terminal_tests.rs`) | Tests unitaires paramétrés via `FakeEnvironment`. |

> La crate ne comporte qu'un seul fichier de production (`lib.rs`) ; toute la
> logique y est regroupée.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct TerminalInfo` | **pub** | racine | Métadonnées structurées du terminal détecté : `name`, `term_program`, `version`, `term`, `multiplexer`. |
| `enum TerminalName` | **pub** | racine | Catégorie de terminal connue : `AppleTerminal`, `Ghostty`, `Iterm2`, `WarpTerminal`, `VsCode`, `WezTerm`, `Kitty`, `Alacritty`, `Konsole`, `GnomeTerminal`, `Vte`, `WindowsTerminal`, `Dumb`, `Unknown`. |
| `enum Multiplexer` | **pub** | racine | Multiplexeur détecté : `Tmux { version }` ou `Zellij { version }`. |
| `struct TmuxClientInfo` | privé | racine | Valeurs `#{client_termtype}` et `#{client_termname}` issues de `tmux display-message`. Implémente `Default`. |
| `impl TerminalInfo` | — | racine | Constructeurs et méthode `user_agent_token`. |
| `trait Environment` | privé | racine | Abstraction d'accès aux variables d'environnement (injectable pour les tests). |
| `struct ProcessEnvironment` | privé | racine | Implémentation de `Environment` lisant le vrai environnement du processus via `std::env::var`. |
| `struct FakeEnvironment` | privé (test) | `terminal_tests` | Implémentation de `Environment` basée sur une `HashMap` pour les tests. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `user_agent() -> String` | **pub** | racine | Retourne le token User-Agent sanitisé du terminal courant (délègue à `terminal_info().user_agent_token()`). |
| `terminal_info() -> TerminalInfo` | **pub** | racine | Retourne les métadonnées du terminal, initialisées une fois via `TERMINAL_INFO: OnceLock`. |
| `TerminalInfo::new(name, term_program, version, term, multiplexer) -> Self` | privé | racine | Constructeur canonique. |
| `TerminalInfo::from_term_program(name, term_program, version, multiplexer) -> Self` | privé | racine | Construit depuis un `TERM_PROGRAM` reconnu (sans `term`). |
| `TerminalInfo::from_term_program_and_term(name, term_program, version, term, multiplexer) -> Self` | privé | racine | Construit depuis `TERM_PROGRAM` + `TERM` (cas tmux client). |
| `TerminalInfo::from_name(name, version, multiplexer) -> Self` | privé | racine | Construit depuis un nom connu sans `term_program` (détection par variable dédiée). |
| `TerminalInfo::from_term(term, multiplexer) -> Self` | privé | racine | Construit depuis la variable `TERM` (fallback de capacité) ; dérive `TerminalName` de valeurs connues (`"dumb"`, `"wezterm"`, `"wezterm-mux"`). |
| `TerminalInfo::unknown(multiplexer) -> Self` | privé | racine | Construit un `TerminalInfo` avec `TerminalName::Unknown` et tous les champs optionnels à `None`. |
| `TerminalInfo::user_agent_token(&self) -> String` | privé | racine | Formate le token User-Agent : `program/version`, `term`, ou nom fixe selon la variante ; sanitise via `sanitize_header_value`. |
| `TerminalInfo::is_zellij(&self) -> bool` | **pub** | racine | Retourne `true` si le multiplexeur actif est Zellij. |
| `detect_terminal_info_from_env(env: &dyn Environment) -> TerminalInfo` | privé | racine | Cœur de la détection : orchestre toutes les sondes dans l'ordre de priorité. |
| `detect_multiplexer(env: &dyn Environment) -> Option<Multiplexer>` | privé | racine | Détecte tmux (`TMUX`/`TMUX_PANE`) ou Zellij (`ZELLIJ`/`ZELLIJ_SESSION_NAME`/`ZELLIJ_VERSION`). |
| `is_tmux_term_program(value: &str) -> bool` | privé | racine | Retourne `true` si `value` est `"tmux"` (insensible à la casse ASCII). |
| `terminal_from_tmux_client_info(client_info: TmuxClientInfo, multiplexer: Option<Multiplexer>) -> Option<TerminalInfo>` | privé | racine | Construit un `TerminalInfo` depuis les infos tmux client ; retourne `None` si les deux champs sont vides. |
| `tmux_version_from_env(env: &dyn Environment) -> Option<String>` | privé | racine | Lit `TERM_PROGRAM_VERSION` quand `TERM_PROGRAM=tmux`. |
| `split_term_program_and_version(value: &str) -> (String, Option<String>)` | privé | racine | Découpe `"ghostty 1.2.3"` en `("ghostty", Some("1.2.3"))` par `split_whitespace`. |
| `tmux_client_info() -> TmuxClientInfo` | privé | racine | Exécute `tmux display-message -p #{client_termtype}` et `#{client_termname}`. |
| `tmux_display_message(format: &str) -> Option<String>` | privé | racine | Lance `tmux display-message -p <format>` ; retourne `None` en cas d'échec ou de sortie vide. |
| `zellij_version_from_command() -> Option<String>` | privé | racine | Tente `zellij --version` en best-effort ; retourne `None` si le binaire est absent ou échoue. |
| `parse_zellij_version(value: &str) -> Option<String>` | privé | racine | Extrait la version de la sortie `"zellij 0.44.1"` ou retourne la chaîne brute si le préfixe est absent. |
| `sanitize_header_value(value: String) -> String` | privé | racine | Remplace tout caractère non valide dans un `User-Agent` par `_`. |
| `is_valid_header_value_char(c: char) -> bool` | privé | racine | Accepte `[A-Za-z0-9\-_./]`. |
| `terminal_name_from_term_program(value: &str) -> Option<TerminalName>` | privé | racine | Normalise `value` (minuscules, supprime ` - _ .`) puis effectue une correspondance sur les noms connus. |
| `format_terminal_version(name: &str, version: &Option<String>) -> String` | privé | racine | Formate `"name/version"` ou `"name"` si la version est vide ou absente. |
| `none_if_whitespace(value: String) -> Option<String>` | privé | racine | Retourne `None` si `value.trim()` est vide. |
| `Environment::var(&self, name: &str) -> Option<String>` | privé (trait) | racine | Lit une variable ; retourne `None` si absente ou non-UTF-8. |
| `Environment::has(&self, name: &str) -> bool` | privé (trait, défaut) | racine | `var(name).is_some()`. |
| `Environment::var_non_empty(&self, name: &str) -> Option<String>` | privé (trait, défaut) | racine | `var(name).and_then(none_if_whitespace)`. |
| `Environment::has_non_empty(&self, name: &str) -> bool` | privé (trait, défaut) | racine | `var_non_empty(name).is_some()`. |
| `Environment::tmux_client_info(&self) -> TmuxClientInfo` | privé (trait) | racine | Retourne les infos client tmux. |
| `Environment::zellij_version(&self) -> Option<String>` | privé (trait, défaut) | racine | Lit `ZELLIJ_VERSION`. |
| `ProcessEnvironment::var` | privé (impl) | racine | `std::env::var` avec log warn sur non-UTF-8. |
| `ProcessEnvironment::tmux_client_info` | privé (impl) | racine | Délègue à `tmux_client_info()`. |
| `ProcessEnvironment::zellij_version` | privé (impl) | racine | `var_non_empty("ZELLIJ_VERSION")` avec fallback sur `zellij_version_from_command()`. |
| `FakeEnvironment::new() -> Self` | privé (test) | tests | Crée un environnement vide. |
| `FakeEnvironment::with_var(key, value) -> Self` | privé (test) | tests | Builder : ajoute une variable. |
| `FakeEnvironment::with_tmux_client_info(termtype, termname) -> Self` | privé (test) | tests | Builder : configure les infos client tmux simulées. |
| `FakeEnvironment::with_zellij_version(version) -> Self` | privé (test) | tests | Builder : configure la version Zellij simulée. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `TERMINAL_INFO` | privé `static OnceLock<TerminalInfo>` | racine | Cache de la détection de terminal ; initialisé une seule fois par `terminal_info()`. |

### 4.4 API publique exportée (`pub use`)

Aucun réexport via `pub use`. Les symboles publics sont définis directement dans
`lib.rs` :

| Symbole public | Type |
|----------------|------|
| `TerminalInfo` | struct |
| `TerminalName` | enum |
| `Multiplexer` | enum |
| `user_agent` | fn |
| `terminal_info` | fn |
| `TerminalInfo::is_zellij` | méthode pub |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_terminal_detection (lib.rs)"]
        PUB_API["API publique<br/>terminal_info() / user_agent()"]
        CACHE["TERMINAL_INFO: OnceLock"]
        DETECT["detect_terminal_info_from_env(env)"]
        MUX["detect_multiplexer(env)"]

        subgraph types["Types publics"]
            TI["TerminalInfo"]
            TN["TerminalName (14 variantes)"]
            MX["Multiplexer (Tmux / Zellij)"]
        end

        subgraph helpers["Helpers privés"]
            FROM_TP["from_term_program / from_name / from_term / unknown"]
            UA_TOKEN["user_agent_token()"]
            SANITIZE["sanitize_header_value / is_valid_header_value_char"]
            NORM["terminal_name_from_term_program"]
            SPLIT["split_term_program_and_version"]
            NONE_WS["none_if_whitespace"]
        end

        subgraph tmux["tmux (subprocess)"]
            TMUX_INFO["tmux_client_info()"]
            TMUX_MSG["tmux_display_message()"]
            TMUX_VER["tmux_version_from_env()"]
            FROM_TMUX["terminal_from_tmux_client_info()"]
        end

        subgraph zellij["Zellij (subprocess)"]
            ZEL_CMD["zellij_version_from_command()"]
            ZEL_PARSE["parse_zellij_version()"]
        end
    end

    subgraph env["trait Environment"]
        PROC["ProcessEnvironment (impl réel)"]
        FAKE["FakeEnvironment (impl test)"]
    end

    PUB_API --> CACHE
    CACHE --> DETECT
    DETECT --> MUX
    DETECT --> FROM_TP
    DETECT --> NORM
    FROM_TP --> TI
    TI --> TN
    TI --> MX
    TI --> UA_TOKEN
    UA_TOKEN --> SANITIZE
    MUX --> TMUX_VER
    MUX --> ZEL_CMD
    ZEL_CMD --> ZEL_PARSE
    DETECT --> FROM_TMUX
    FROM_TMUX --> TMUX_INFO
    TMUX_INFO --> TMUX_MSG
    DETECT -.->|"&dyn Environment"| PROC
    DETECT -.->|"&dyn Environment"| FAKE
    PROC -.->|"warn!"| TRACING["tracing"]
```

## 6. Diagramme de flux (détection principale)

```mermaid
flowchart TD
    A["detect_terminal_info_from_env(env)"] --> B["detect_multiplexer(env)<br/>→ Option(Multiplexer)"]
    B --> C{"TERM_PROGRAM<br/>non vide ?"}
    C -->|non| D{"WEZTERM_VERSION ?"}
    C -->|oui| E{"TERM_PROGRAM == tmux<br/>ET multiplexer == Tmux ?"}
    E -->|oui| F["terminal_from_tmux_client_info(client_info)"]
    F --> G{"termtype<br/>disponible ?"}
    G -->|oui| H["split_term_program_and_version<br/>→ from_term_program_and_term"]
    G -->|non| I{"termname<br/>disponible ?"}
    I -->|oui| J["from_term(termname)"]
    I -->|non| K["retourne None → continue avec TERM_PROGRAM"]
    E -->|non| L["terminal_name_from_term_program<br/>→ from_term_program(name, tp, ver)"]
    D -->|oui| M["from_name(WezTerm, WEZTERM_VERSION)"]
    D -->|non| N{"ITERM_SESSION_ID /<br/>ITERM_PROFILE ?"}
    N -->|oui| O["from_name(Iterm2)"]
    N -->|non| P{"TERM_SESSION_ID ?"}
    P -->|oui| Q["from_name(AppleTerminal)"]
    P -->|non| R{"KITTY_WINDOW_ID<br/>ou TERM~kitty ?"}
    R -->|oui| S["from_name(Kitty)"]
    R -->|non| T{"ALACRITTY_SOCKET<br/>ou TERM==alacritty ?"}
    T -->|oui| U["from_name(Alacritty)"]
    T -->|non| V{"KONSOLE_VERSION ?"}
    V -->|oui| W["from_name(Konsole, version)"]
    V -->|non| X{"GNOME_TERMINAL_SCREEN ?"}
    X -->|oui| Y["from_name(GnomeTerminal)"]
    X -->|non| Z1{"VTE_VERSION ?"}
    Z1 -->|oui| Z2["from_name(Vte, version)"]
    Z1 -->|non| Z3{"WT_SESSION ?"}
    Z3 -->|oui| Z4["from_name(WindowsTerminal)"]
    Z3 -->|non| Z5{"TERM non vide ?"}
    Z5 -->|oui| Z6["from_term(TERM)"]
    Z5 -->|non| Z7["unknown(multiplexer)"]
```

## 7. Diagramme de séquence (détection sous tmux avec terminal ghostty)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (coder-tui)"
    participant API as "terminal_info()"
    participant Lock as "TERMINAL_INFO: OnceLock"
    participant Detect as "detect_terminal_info_from_env"
    participant Env as "ProcessEnvironment"
    participant Tmux as "tmux display-message"

    Caller->>API: terminal_info()
    API->>Lock: get_or_init(|| detect_terminal_info_from_env(&ProcessEnvironment))
    Lock->>Detect: detect_terminal_info_from_env(&ProcessEnvironment)
    Detect->>Env: var("TMUX") → Some("/tmp/tmux-1000/...")
    Detect->>Env: var("TERM_PROGRAM_VERSION") → Some("3.6a")
    Note over Detect: multiplexer = Tmux { version: Some("3.6a") }
    Detect->>Env: var_non_empty("TERM_PROGRAM") → Some("tmux")
    Detect->>Env: tmux_client_info()
    Env->>Tmux: tmux display-message -p #{client_termtype}
    Tmux-->>Env: "ghostty 1.2.3"
    Env->>Tmux: tmux display-message -p #{client_termname}
    Tmux-->>Env: "xterm-ghostty"
    Note over Detect: split → program="ghostty", version="1.2.3"
    Note over Detect: name = Ghostty
    Detect-->>Lock: TerminalInfo { name: Ghostty, term_program: "ghostty", version: "1.2.3", term: "xterm-ghostty", multiplexer: Tmux }
    Lock-->>API: clone()
    API-->>Caller: TerminalInfo { ... }
```

## 8. Points d'attention

- **Cache `OnceLock` et tests** : `terminal_info()` et `user_agent()` lisent
  `TERMINAL_INFO` qui est initialisé une seule fois par processus. Les tests
  unitaires évitent ce cache en appelant `detect_terminal_info_from_env` directement
  avec un `FakeEnvironment`.
- **Ordre de priorité des sondes** : `TERM_PROGRAM` prend le dessus sur toutes les
  variables dédiées (y compris `WEZTERM_VERSION`, `WT_SESSION`, etc.). Un terminal
  qui pose `TERM_PROGRAM=WarpTerminal` masquera la détection WezTerm même si
  `WEZTERM_VERSION` est aussi présente. Ce comportement est intentionnel et couvert
  par les tests (`term_program_overrides_wezterm_info`).
- **tmux vs terminal sous-jacent** : quand `TERM_PROGRAM=tmux`, la crate interroge
  `tmux display-message` (deux appels subprocess) pour identifier le vrai terminal
  client. Ces appels sont best-effort : en cas d'échec, la détection tombe en
  fallback sur `TERM_PROGRAM=tmux` lui-même comme programme inconnu.
- **Zellij version en deux temps** : `ProcessEnvironment::zellij_version` tente
  d'abord `ZELLIJ_VERSION` (variable d'env), puis `zellij --version` (subprocess)
  en fallback. La version de test injectable évite l'exécution du subprocess.
- **Sanitisation User-Agent** : seuls `[A-Za-z0-9\-_./]` sont autorisés dans le
  token. Les caractères hors de cet ensemble (espaces, parenthèses, etc.) sont
  remplacés par `_`. La valeur brute peut contenir des séparateurs
  (`WarpTerminal/v0.2025.12.10.08.12.stable_03`) ou des tirets (`wezterm-mux`) qui
  passent tels quels.
- **`unwrap_or_default` sur `split_whitespace`** : `split_term_program_and_version`
  utilise `unwrap_or_default()` sur `parts.next()`. Sur une chaîne non vide après
  `trim_start`, ce cas ne se produit jamais — la fonction n'est appelée que depuis
  `terminal_from_tmux_client_info` après un test `none_if_whitespace`.
- **Pas de doctests** (`doctest = false`) : la couverture repose sur
  `terminal_tests.rs` (17 fonctions de test paramétrées).
- **Compatibilité Windows** : `WT_SESSION` est détecté mais aucune logique
  spécifique à Windows n'est présente ; la crate compile sur toutes les plateformes.
