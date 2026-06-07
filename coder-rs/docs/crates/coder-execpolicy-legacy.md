# coder-execpolicy-legacy

> Moteur de politique d'exécution « legacy » : évalue si une commande
> `execv(3)` proposée est sûre, interdite, ou non vérifiable, en validant son
> programme et ses arguments contre un ensemble de règles décrites dans un
> fichier de politique Starlark.

| | |
|---|---|
| **Couche** | 0 |
| **Type** | lib + bin |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-execpolicy-legacy` est l'implémentation originale du moteur de politique
d'exécution de Coder. Son rôle est de classifier tout appel `execv(3)` proposé
dans l'un des quatre états suivants :

- **`safe`** — la commande passe la politique et n'écrit aucun fichier.
- **`match`** — la commande passe la politique mais pourrait écrire des
  fichiers ; c'est l'appelant qui décide de l'autoriser.
- **`forbidden`** — la commande est explicitement interdite par la politique.
- **`unverified`** — la sûreté ne peut pas être déterminée (erreur de
  correspondance).

La crate expose à la fois une **bibliothèque** (API Rust pour intégration dans
d'autres outils) et un **binaire** CLI (`coder-execpolicy-legacy`) pour les
tests ad hoc.

**Ce que la crate ne fait PAS :**

- Elle ne vérifie pas l'existence réelle des fichiers sur le système de
  fichiers (cette responsabilité incombe à `ExecvChecker` qui reçoit des listes
  de répertoires autorisés en externe).
- Elle ne contient pas le moteur « prefix-rule » plus récent, qui vit dans
  `coder-execpolicy`.
- Elle n'exécute pas de commandes : elle valide uniquement la description d'un
  appel `execv`.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `starlark 0.13.0` — interpréteur Starlark (langage de politique).
  - `regex-lite 0.1.8` — moteur de regex léger pour les règles `forbid_program_regex` et les sous-chaînes interdites.
  - `multimap 0.10.0` — associe plusieurs `ProgramSpec` au même nom de programme.
  - `path-absolutize 3.1.1` — résolution de chemins relatifs en chemins absolus dans `ExecvChecker`.
  - `clap 4` — interface CLI du binaire.
  - `serde 1` + `serde_json 1` + `serde_with 3.17` — sérialisation JSON des résultats.
  - `allocative 0.3.3` + `derive_more 2` — outillage Starlark (traits requis par `StarlarkValue`).
  - `anyhow 1`, `log 0.4`, `env_logger 0.11.9` — gestion d'erreurs et journalisation.
  - `tempfile` (dev) — création de répertoires temporaires dans les tests.
- **Crates dépendantes** (qui l'utilisent) : **aucune dans le workspace**.
  Ce point est significatif : la crate n'est référencée par aucune autre crate
  du workspace. Elle est probablement en cours de dépréciation au profit de
  `coder-execpolicy` (moteur « prefix-rule »). À confirmer avant tout retrait.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade publique : déclare tous les modules privés, réexporte l'API, héberge `get_default_policy()` et la constante `DEFAULT_POLICY`. |
| `main.rs` (bin) | bin | Point d'entrée CLI : parse les arguments `clap`, charge la politique, appelle `policy.check()`, sérialise le résultat en JSON, sort avec le code ad hoc. |
| `policy` | privé | Struct `Policy` : vérifie un `ExecCall` contre les règles (programme interdit, sous-chaîne interdite, liste de `ProgramSpec`). |
| `policy_parser` | privé | `PolicyParser` : évalue le source Starlark via `starlark-rust` et construit un `Policy`. Expose `ForbiddenProgramRegex`. Héberge `PolicyBuilder` et les builtins Starlark (`define_program`, `flag`, `opt`, `forbid_substrings`, `forbid_program_regex`). |
| `program` | privé | `ProgramSpec` : spécification d'un programme (options, patterns d'args, exemples de test). `MatchedExec`, `Forbidden`, `PositiveExampleFailedCheck`, `NegativeExamplePassedCheck`. |
| `valid_exec` | privé | `ValidExec` : résultat d'un appel validé. `MatchedArg`, `MatchedOpt`, `MatchedFlag`. |
| `arg_matcher` | privé | `ArgMatcher` : enum des patterns de correspondance d'arguments (Literal, OpaqueNonFile, ReadableFile, WriteableFile, …). Implémente `StarlarkValue`. `ArgMatcherCardinality`. |
| `arg_resolver` | privé | `resolve_observed_args_with_patterns` : algo de partition préfixe/vararg/suffixe pour associer les arguments positionnels aux patterns. `PositionalArg`. |
| `arg_type` | privé | `ArgType` : type concret d'un argument validé. Méthodes `validate` et `might_write_file`. Implémente `StarlarkValue`. |
| `opt` | privé | `Opt` et `OptMeta` : représentation d'une option CLI (flag sans valeur ou option avec valeur typée). Implémentent `StarlarkValue`. |
| `sed_command` | privé | `parse_sed_command` : validateur bespoke de commandes `sed` ; n'accepte que la forme `N,Mp`. |
| `execv_checker` | privé | `ExecvChecker` : couche d'intégration qui combine la vérification de politique et la validation des chemins (répertoires lisibles/écrivables, résolution absolue). Macro interne `check_file_in_folders!`. |
| `error` | privé | `Error` (enum) et alias `Result`. |

> `src/default.policy` est un fichier Starlark inclus à la compilation via
> `include_str!` et exposé via `get_default_policy()`.

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct Policy` | **pub** | `policy` | Contient la `MultiMap<String, ProgramSpec>`, les regexs de programmes interdits et le pattern de sous-chaînes interdites. Méthodes `new`, `check`, `check_each_good_list_individually`, `check_each_bad_list_individually`. |
| `struct PolicyParser` | **pub** | `policy_parser` | Parse un source Starlark et produit un `Policy`. |
| `struct ForbiddenProgramRegex` | `pub` intra-crate (non réexporté depuis `lib.rs`) | `policy_parser` | Paire `(regex: Regex, reason: String)` pour un programme interdit par regex. Déclarée `pub` dans son module mais **absente des `pub use` de `lib.rs`** : inaccessible aux consommateurs externes de la crate. |
| `struct PolicyBuilder` | privé | `policy_parser` | Accumulateur mutable (via `RefCell`) utilisé pendant l'évaluation Starlark. Implémente `ProvidesStaticType` pour être passé en `eval.extra`. |
| `struct ProgramSpec` | **pub** | `program` | Spécification complète d'un programme : options, patterns d'arguments, listes `should_match`/`should_not_match`, flag `forbidden`. |
| `enum MatchedExec` | **pub** | `program` | `Match { exec: ValidExec }` ou `Forbidden { cause, reason }`. |
| `enum Forbidden` | **pub** | `program` | `Program { program, exec_call }`, `Arg { arg, exec_call }`, `Exec { exec }`. |
| `struct PositiveExampleFailedCheck` | **pub** | `program` | Exemple `should_match` qui a échoué la vérification. |
| `struct NegativeExamplePassedCheck` | **pub** | `program` | Exemple `should_not_match` qui a passé la vérification (violation). |
| `struct ValidExec` | **pub** | `valid_exec` | Résultat d'un appel validé : `program`, `flags`, `opts`, `args`, `system_path`. `Default` implémenté. |
| `struct MatchedArg` | **pub** | `valid_exec` | Argument positionnel validé : `index`, `type`, `value`. |
| `struct MatchedOpt` | **pub** | `valid_exec` | Option avec valeur validée : `name`, `value`, `type`. |
| `struct MatchedFlag` | **pub** | `valid_exec` | Flag (option sans valeur) validé : `name`. |
| `enum ArgMatcher` | **pub** | `arg_matcher` | Variants : `Literal(String)`, `OpaqueNonFile`, `ReadableFile`, `WriteableFile`, `ReadableFiles`, `ReadableFilesOrCwd`, `PositiveInteger`, `SedCommand`, `UnverifiedVarargs`. Implémente `StarlarkValue`, `UnpackValue`, `AllocValue`. |
| `enum ArgMatcherCardinality` | **pub** | `arg_matcher` | `One`, `AtLeastOne`, `ZeroOrMore`. |
| `struct PositionalArg` | **pub** | `arg_resolver` | Argument positionnel brut : `index`, `value`. |
| `struct ParitionedArgs` | privé | `arg_resolver` | Résultat interne de la partition préfixe/vararg/suffixe [sic — typo dans le source]. |
| `enum ArgType` | **pub** | `arg_type` | `Literal(String)`, `OpaqueNonFile`, `ReadableFile`, `WriteableFile`, `PositiveInteger`, `SedCommand`, `Unknown`. Implémente `StarlarkValue`. |
| `struct Opt` | **pub** | `opt` | Option CLI : `opt` (nom), `meta`, `required`. Implémente `StarlarkValue`, `UnpackValue`, `AllocValue`. |
| `enum OptMeta` | **pub** | `opt` | `Flag` ou `Value(ArgType)`. Implémente `StarlarkValue`. |
| `struct ExecvChecker` | **pub** | `execv_checker` | Combine politique + validation de chemins. |
| `struct ExecCall` | **pub** | `exec_call` | Appel `execv` brut : `program: String`, `args: Vec<String>`. |
| `enum Error` | **pub** | `error` | 22 variantes d'erreur (voir §4.2). Implémente `Serialize`. |
| `struct Args` | privé (bin) | `main.rs` | Arguments CLI `clap` du binaire. |
| `enum Command` | privé (bin) | `main.rs` | `Check { command }` et `CheckJson { exec }`. |
| `struct ExecArg` | privé (bin) | `main.rs` | `{ program: String, args: Vec<String> }` — DTO du binaire. |
| `enum Output` | privé (bin) | `main.rs` | `Safe`, `Match`, `Forbidden`, `Unverified` — sortie JSON du binaire. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `get_default_policy() -> starlark::Result<Policy>` | **pub** | racine | Parse et retourne la politique par défaut intégrée. |
| `Policy::new(programs, forbidden_program_regexes, forbidden_substrings) -> Result<Self, RegexError>` | **pub** | `policy` | Construit la policy et compile le pattern de sous-chaînes interdites. |
| `Policy::check(&self, exec_call: &ExecCall) -> Result<MatchedExec>` | **pub** | `policy` | Point d'entrée principal : vérifie programme interdit → sous-chaîne interdite → specs. |
| `Policy::check_each_good_list_individually(&self) -> Vec<PositiveExampleFailedCheck>` | **pub** | `policy` | Vérifie tous les exemples `should_match` de toutes les specs. |
| `Policy::check_each_bad_list_individually(&self) -> Vec<NegativeExamplePassedCheck>` | **pub** | `policy` | Vérifie tous les exemples `should_not_match` de toutes les specs. |
| `PolicyParser::new(policy_source: &str, unparsed_policy: &str) -> Self` | **pub** | `policy_parser` | Constructeur. |
| `PolicyParser::parse(&self) -> starlark::Result<Policy>` | **pub** | `policy_parser` | Évalue le Starlark, injecte les constantes `ARG_*`, construit la `Policy`. |
| `PolicyBuilder::new() -> Self` | privé | `policy_parser` | Crée l'accumulateur vide. |
| `PolicyBuilder::build(self) -> Result<Policy, regex_lite::Error>` | privé | `policy_parser` | Consomme le builder et produit la `Policy`. |
| `PolicyBuilder::add_program_spec(&self, program_spec: ProgramSpec)` | privé | `policy_parser` | Ajoute une spec au `MultiMap`. |
| `PolicyBuilder::add_forbidden_substrings(&self, substrings: &[String])` | privé | `policy_parser` | Ajoute des sous-chaînes interdites. |
| `PolicyBuilder::add_forbidden_program_regex(&self, regex: Regex, reason: String)` | privé | `policy_parser` | Ajoute un pattern de programme interdit. |
| `define_program(program, system_path, option_bundling, combined_format, options, args, forbidden, should_match, should_not_match, eval) -> anyhow::Result<NoneType>` | privé (builtin Starlark) | `policy_parser` | Builtin Starlark qui construit et enregistre un `ProgramSpec`. |
| `forbid_substrings(strings, eval) -> anyhow::Result<NoneType>` | privé (builtin Starlark) | `policy_parser` | Builtin Starlark pour enregistrer des sous-chaînes interdites dans tout argument. |
| `forbid_program_regex(regex, reason, eval) -> anyhow::Result<NoneType>` | privé (builtin Starlark) | `policy_parser` | Builtin Starlark pour interdire un programme par regex. |
| `opt(name: String, type: ArgMatcher, required: Option<bool>) -> anyhow::Result<Opt>` | privé (builtin Starlark) | `policy_parser` | Builtin Starlark : crée un `Opt` avec valeur typée. |
| `flag(name: String) -> anyhow::Result<Opt>` | privé (builtin Starlark) | `policy_parser` | Builtin Starlark : crée un `Opt` flag (sans valeur). |
| `ProgramSpec::new(program, system_path, option_bundling, combined_format, allowed_options, arg_patterns, forbidden, should_match, should_not_match) -> Self` | **pub** | `program` | Constructeur ; calcule `required_options` depuis `allowed_options`. |
| `ProgramSpec::check(&self, exec_call: &ExecCall) -> Result<MatchedExec>` | **pub** | `program` | Analyse les args de l'appel : extrait flags/opts/args positionnels, vérifie les options requises, appelle `resolve_observed_args_with_patterns`. |
| `ProgramSpec::verify_should_match_list(&self) -> Vec<PositiveExampleFailedCheck>` | **pub** | `program` | Vérifie les exemples positifs de la spec. |
| `ProgramSpec::verify_should_not_match_list(&self) -> Vec<NegativeExamplePassedCheck>` | **pub** | `program` | Vérifie les exemples négatifs de la spec. |
| `ValidExec::new(program: &str, args: Vec<MatchedArg>, system_path: &[&str]) -> Self` | **pub** | `valid_exec` | Constructeur sans flags ni opts. |
| `ValidExec::might_write_files(&self) -> bool` | **pub** | `valid_exec` | Retourne `true` si au moins un opt ou arg est de type `WriteableFile` ou `Unknown`. |
| `MatchedArg::new(index: usize, type: ArgType, value: &str) -> Result<Self>` | **pub** | `valid_exec` | Construit en validant `value` via `type.validate`. |
| `MatchedOpt::new(name: &str, value: &str, type: ArgType) -> Result<Self>` | **pub** | `valid_exec` | Construit en validant `value` via `type.validate`. |
| `MatchedOpt::name(&self) -> &str` | **pub** | `valid_exec` | Retourne le nom de l'option. |
| `MatchedFlag::new(name: &str) -> Self` | **pub** | `valid_exec` | Constructeur. |
| `ArgMatcher::cardinality(&self) -> ArgMatcherCardinality` | **pub** | `arg_matcher` | Retourne la cardinalité du matcher. |
| `ArgMatcher::arg_type(&self) -> ArgType` | **pub** | `arg_matcher` | Convertit le matcher en `ArgType` concret. |
| `ArgMatcherCardinality::is_exact(&self) -> Option<usize>` | **pub** | `arg_matcher` | `Some(1)` pour `One`, `None` pour varargs. |
| `ArgMatcher::unpack_value_impl(value: Value<'v>) -> starlark::Result<Option<Self>>` | privé (trait) | `arg_matcher` | Dépaquette depuis une valeur Starlark : string → `Literal`, sinon downcast. |
| `ArgType::validate(&self, value: &str) -> Result<()>` | **pub** | `arg_type` | Valide une valeur selon le type : littéral exact, non-vide pour fichiers, entier > 0, commande sed. |
| `ArgType::might_write_file(&self) -> bool` | **pub** | `arg_type` | `true` pour `WriteableFile` et `Unknown`. |
| `Opt::new(opt: String, meta: OptMeta, required: bool) -> Self` | **pub** | `opt` | Constructeur. |
| `Opt::name(&self) -> &str` | **pub** | `opt` | Retourne la clé de l'option (ex. `"-n"`). |
| `resolve_observed_args_with_patterns(program: &str, args: Vec<PositionalArg>, arg_patterns: &Vec<ArgMatcher>) -> Result<Vec<MatchedArg>>` | **pub** | `arg_resolver` | Partition préfixe/vararg/suffixe puis matching des args positionnels. |
| `partition_args(program: &str, arg_patterns: &Vec<ArgMatcher>) -> Result<ParitionedArgs>` | privé | `arg_resolver` | Scinde la liste de patterns en préfixe (cardinalité exacte), vararg unique, suffixe. |
| `get_range_checked<T>(vec: &[T], range: Range<usize>) -> Result<&[T]>` | privé | `arg_resolver` | Accès borné avec erreurs explicites. |
| `parse_sed_command(sed_command: &str) -> Result<()>` | **pub** | `sed_command` | Accepte uniquement la forme `N,Mp` (print de plage). |
| `ExecvChecker::new(execv_policy: Policy) -> Self` | **pub** | `execv_checker` | Constructeur. |
| `ExecvChecker::match(&self, exec_call: &ExecCall) -> Result<MatchedExec>` | **pub** | `execv_checker` | Délègue à `Policy::check`. |
| `ExecvChecker::check(&self, valid_exec: ValidExec, cwd: &Option<OsString>, readable_folders: &[PathBuf], writeable_folders: &[PathBuf]) -> Result<String>` | **pub** | `execv_checker` | Vérifie que tous les `ReadableFile`/`WriteableFile` sont dans les répertoires autorisés ; retourne le chemin système du programme à utiliser. |
| `ensure_absolute_path(path: &str, cwd: &Option<OsString>) -> Result<PathBuf>` | privé | `execv_checker` | Résout un chemin relatif via `path_absolutize` ou retourne l'absolu. |
| `is_executable_file(path: &str) -> bool` | privé | `execv_checker` | Vérifie existence + bit exécutable (Unix) ou existence simple (Windows). |
| `ExecCall::new(program: &str, args: &[&str]) -> Self` | **pub** | `exec_call` | Constructeur. |
| `impl Display for ExecCall` | **pub** (trait) | `exec_call` | Formate `program arg1 arg2 …`. |
| `check_command(policy: &Policy, exec: ExecArg, check: bool) -> (Output, i32)` | privé (bin) | `main.rs` | Appelle `policy.check`, mappe le résultat en `Output` et code de sortie. |
| `deserialize_from_json<D>(deserializer: D) -> Result<ExecArg, D::Error>` | privé (bin) | `main.rs` | Désérialise un `ExecArg` depuis une chaîne JSON (utilisé par `--check-json`). |
| `impl FromStr for ExecArg` | privé (bin) | `main.rs` | Parse depuis JSON. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `DEFAULT_POLICY` | privé `const &str` | racine | Contenu de `src/default.policy` inclus à la compilation via `include_str!`. |
| `MATCHED_BUT_WRITES_FILES_EXIT_CODE` | privé `const i32` | `main.rs` | `12` — code de sortie quand `--require-safe` et résultat `match`. |
| `MIGHT_BE_SAFE_EXIT_CODE` | privé `const i32` | `main.rs` | `13` — code de sortie quand `--require-safe` et résultat `unverified`. |
| `FORBIDDEN_EXIT_CODE` | privé `const i32` | `main.rs` | `14` — code de sortie quand `--require-safe` et résultat `forbidden`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `ArgMatcher` | `arg_matcher::ArgMatcher` |
| `PositionalArg` | `arg_resolver::PositionalArg` |
| `ArgType` | `arg_type::ArgType` |
| `Error` | `error::Error` |
| `Result` | `error::Result` |
| `ExecCall` | `exec_call::ExecCall` |
| `ExecvChecker` | `execv_checker::ExecvChecker` |
| `Opt` | `opt::Opt` |
| `Policy` | `policy::Policy` |
| `PolicyParser` | `policy_parser::PolicyParser` |
| `Forbidden` | `program::Forbidden` |
| `MatchedExec` | `program::MatchedExec` |
| `NegativeExamplePassedCheck` | `program::NegativeExamplePassedCheck` |
| `PositiveExampleFailedCheck` | `program::PositiveExampleFailedCheck` |
| `ProgramSpec` | `program::ProgramSpec` |
| `parse_sed_command` | `sed_command::parse_sed_command` |
| `MatchedArg` | `valid_exec::MatchedArg` |
| `MatchedFlag` | `valid_exec::MatchedFlag` |
| `MatchedOpt` | `valid_exec::MatchedOpt` |
| `ValidExec` | `valid_exec::ValidExec` |

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_execpolicy_legacy"]
        ROOT["lib.rs (façade pub use)"]
        DEFPOL["DEFAULT_POLICY\n(include_str! default.policy)"]
        ROOT --> DEFPOL
    end

    subgraph parsing["Parsing de politique"]
        PP["PolicyParser\n(policy_parser)"]
        PB["PolicyBuilder\n(privé — RefCell)"]
        BUILTINS["Builtins Starlark\ndefine_program / flag / opt\nforbid_substrings / forbid_program_regex"]
        PP --> PB
        PP --> BUILTINS
        BUILTINS --> PB
    end

    subgraph model["Modèle de données"]
        POL["Policy\n(MultiMap programs\nforbidden_regexes\nforbidden_substrings)"]
        SPEC["ProgramSpec\n(options, arg_patterns\nshould_match, should_not_match)"]
        EXEC["ExecCall\n(program, args)"]
        VEXEC["ValidExec\n(flags, opts, args, system_path)"]
        MARG["MatchedArg / MatchedOpt / MatchedFlag"]
        MEX["MatchedExec\n(Match | Forbidden)"]
        POL --> SPEC
        SPEC --> VEXEC
        VEXEC --> MARG
        SPEC --> MEX
    end

    subgraph types["Système de types d'arguments"]
        AM["ArgMatcher\n(Starlark value)"]
        AT["ArgType\n(Starlark value)"]
        OPT["Opt / OptMeta\n(Starlark value)"]
        CARD["ArgMatcherCardinality"]
        SED["parse_sed_command"]
        AM --> AT
        AM --> CARD
        AT --> SED
    end

    subgraph resolve["Résolution des arguments"]
        AR["resolve_observed_args_with_patterns\n(arg_resolver)"]
        PA["partition_args\n(privé)"]
        AR --> PA
    end

    subgraph checker["Vérification des chemins"]
        EC["ExecvChecker\n(execv_checker)"]
        EC --> POL
    end

    subgraph error["Gestion d'erreurs"]
        ERR["Error (22 variantes)\nResult alias"]
    end

    PP --> POL
    SPEC --> AR
    AR --> MARG
    OPT --> SPEC
    AM --> SPEC
    ERR -.->|utilisé par| AR
    ERR -.->|utilisé par| SPEC
    ERR -.->|utilisé par| AT
    ERR -.->|utilisé par| EC
```

## 6. Diagramme de flux (vérification d'un ExecCall)

```mermaid
flowchart TD
    A["policy.check(exec_call)"] --> B{"Programme\nmatche une\nforbidden regex ?"}
    B -->|oui| Z1["MatchedExec::Forbidden\ncause=Program"]
    B -->|non| C{"Un argument\ncontient une\nsous-chaîne interdite ?"}
    C -->|oui| Z2["MatchedExec::Forbidden\ncause=Arg"]
    C -->|non| D{"Existe une\nProgramSpec\npour ce programme ?"}
    D -->|non| E["Err(NoSpecForProgram)"]
    D -->|oui| F["Pour chaque ProgramSpec\n(MultiMap, ordre d'insertion)"]
    F --> G["ProgramSpec::check(exec_call)"]
    G --> H{"Parsing options\nflags, opts\nexpecting_option_value"}
    H -->|erreur option| I["Err(OptionMissingValue\n/ UnknownOption\n/ OptionFollowedByOption)"]
    H -->|ok| J["resolve_observed_args_with_patterns\n(préfixe / vararg / suffixe)"]
    J -->|erreur| K["Err(NotEnoughArgs\n/ UnexpectedArguments\n/ PrefixOverlapsSuffix…)"]
    J -->|ok| L{"Options requises\nprésentes ?"}
    L -->|non| M["Err(MissingRequiredOptions)"]
    L -->|oui| N{"forbidden\nrenseigné ?"}
    N -->|oui| Z3["MatchedExec::Forbidden\ncause=Exec"]
    N -->|non| Z4["MatchedExec::Match\nexec=ValidExec"]
    G -->|Err| F2{"Autre spec\ndisponible ?"}
    F2 -->|oui| F
    F2 -->|non| E2["Err(dernière erreur)"]
```

## 7. Diagramme de séquence (CLI check en mode require-safe)

```mermaid
sequenceDiagram
    participant User as Appelant CLI
    participant Main as main.rs
    participant PP as PolicyParser
    participant Pol as Policy
    participant Spec as ProgramSpec
    participant AR as arg_resolver
    participant VE as ValidExec

    User->>Main: coder-execpolicy-legacy --require-safe check cp src dest
    Main->>PP: PolicyParser::new("#default", DEFAULT_POLICY)
    PP->>PP: starlark eval (define_program x N)
    PP-->>Main: Policy
    Main->>Pol: policy.check(ExecCall{cp, [src,dest]})
    Pol->>Pol: vérifie forbidden_program_regexes
    Pol->>Pol: vérifie forbidden_substrings
    Pol->>Spec: spec.check(exec_call)
    Spec->>Spec: parse flags/opts (aucun ici)
    Spec->>AR: resolve_observed_args_with_patterns(cp, [src,dest], [ARG_RFILES, ARG_WFILE])
    AR->>AR: partition_args → prefix=[], vararg=ARG_RFILES, suffix=[ARG_WFILE]
    AR->>AR: vararg: src → MatchedArg(ReadableFile)
    AR->>AR: suffix: dest → MatchedArg(WriteableFile)
    AR-->>Spec: Vec[MatchedArg]
    Spec-->>Pol: MatchedExec::Match { exec: ValidExec }
    Pol-->>Main: Ok(MatchedExec::Match)
    Main->>VE: exec.might_write_files()
    VE-->>Main: true (WriteableFile présent)
    Main->>Main: exit_code = 12 (MATCHED_BUT_WRITES_FILES)
    Main->>Main: serde_json::to_string(Output::Match)
    Main-->>User: stdout JSON {"result":"match",...}\nexit 12
```

## 8. Points d'attention

### Crate sans dépendant dans le workspace

Aucune autre crate du workspace ne dépend de `coder-execpolicy-legacy`. La
crate jumelle `coder-execpolicy` (moteur « prefix-rule ») constitue
vraisemblablement son successeur. Avant tout retrait, il faut s'assurer que
`coder-execpolicy` couvre l'ensemble des cas d'usage testés ici (notamment
les règles `sed`, `rg`, et les exemples `should_match`/`should_not_match`).

### Deux builtins Starlark avec `#[expect(clippy::unwrap_used)]`

Dans `policy_parser.rs`, les fonctions `define_program`, `forbid_substrings` et
`forbid_program_regex` extraient `PolicyBuilder` depuis `eval.extra` via
`unwrap()`. C'est un usage contrôlé : `eval.extra` est **toujours** peuplé
avant l'évaluation du module ; le `unwrap` ne peut pas échouer en pratique.
Le `#[expect(clippy::unwrap_used)]` le documente explicitement.

### Typo dans le source : `ParitionedArgs`

La struct privée `ParitionedArgs` (dans `arg_resolver.rs`) contient une faute
de frappe (« Paritioned » au lieu de « Partitioned »). À corriger si la crate
est maintenue.

### `option_bundling` et `combined_format` : fonctionnalités PLANNED

Les champs `option_bundling` et `combined_format` de `ProgramSpec` sont
acceptés par `define_program()` mais **ne sont pas implémentés** (marqués
`PLANNED` dans le commentaire de `default.policy`). Passer `option_bundling=True`
n'activera rien à l'heure actuelle.

### `--` (double-tiret) non supporté

`ProgramSpec::check` retourne `Err(DoubleDashNotSupportedYet)` si `--` est
rencontré dans les arguments. Les commandes du type `ls -- -fichier-bizarre`
sont donc systématiquement rejetées.

### `parse_sed_command` très restrictif

Le validateur n'accepte que la forme `N,Mp` (print d'une plage de lignes).
Toute autre commande `sed` (substitutions, suppressions, adresses regex)
retourne `SedCommandNotProvablySafe`. C'est intentionnel pour éviter l'injection
via le flag `e` de GNU sed, mais cela limite l'expressivité.

### `is_executable_file` : branche Windows incomplète

Sur Windows, `is_executable_file` vérifie seulement que le chemin est un
fichier (pas d'équivalent au bit exécutable Unix). Le commentaire
`// TODO(mbolin): Check against PATHEXT environment variable.` indique une
dette connue.

### `#![allow(clippy::type_complexity)]` et `#![allow(clippy::too_many_arguments)]`

Ces deux suppressions globales dans `lib.rs` sont nécessaires à cause des
signatures Starlark multi-paramètres (`define_program` accepte 9 arguments).
Elles ne signalent pas un problème de conception mais une contrainte de l'API
d'interop Starlark.

### Tests d'intégration et intégrité de la politique par défaut

Les tests sous `tests/suite/` vérifient l'intégrité de `default.policy` :
`good.rs` / `bad.rs` testent respectivement des commandes qui doivent passer
ou être rejetées ; les modules `ls`, `cp`, `head`, `sed`, `pwd`, `literal`
testent les règles par programme. `parse_sed_command.rs` teste le validateur
bespoke. `build.rs` déclenche une recompilation si `default.policy` est modifié.

### `starlark` comme dépendance lourde

`starlark 0.13.0` est une dépendance non négligeable (runtime d'interprétation
Starlark complet). Si la crate est retirée, cette dépendance disparaît du
workspace, ce qui peut réduire sensiblement les temps de compilation.
