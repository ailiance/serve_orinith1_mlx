# coder-execpolicy

> Moteur de politique d'exécution de commandes : parse des fichiers de règles
> au format Starlark, évalue chaque commande (ou liste de commandes) contre ces
> règles et retourne une décision `allow` / `prompt` / `forbidden`.
> Expose également un binaire CLI `coder-execpolicy` pour les tests manuels.

| | |
|---|---|
| **Couche** | 1 |
| **Type** | lib + bin |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-execpolicy` est le **cœur décisionnel** du sandbox de commandes de
Coder. Son rôle est de répondre à la question : « est-ce que ce programme avec
ces arguments peut s'exécuter ? ». Elle remplace un moteur de règles legacy
(référencé comme `codex-execpolicy-legacy` dans la documentation).

La crate réalise quatre responsabilités distinctes :

1. **Parsing** — lit un ou plusieurs fichiers `.rules` (syntaxe Starlark) et
   construit un objet `Policy`. Deux primitives Starlark sont reconnues :
   `prefix_rule(...)` et `network_rule(...)`, plus l'annotation
   `host_executable(...)`.
2. **Évaluation** — pour une commande `[program, arg…]` donnée, recherche
   toutes les règles dont le préfixe correspond, agrège les décisions et
   renvoie une `Evaluation` (décision la plus sévère + liste des correspondances).
3. **Mutation** — permet d'ajouter une règle à chaud dans un fichier `.rules`
   existant via un accès I/O verrouillé (`blocking_append_allow_prefix_rule`,
   `blocking_append_network_rule`).
4. **CLI** — le binaire `coder-execpolicy check` évalue une commande contre
   un ou plusieurs fichiers de règles et imprime le résultat en JSON.

**Ce que la crate ne fait PAS :**
- Elle ne décide pas si un processus a le droit de se lancer (c'est l'affaire
  de `coder-core` ou `coder-protocol`) ; elle émet seulement une décision.
- Elle ne gère pas les règles réseau au niveau TCP/IP (elle stocke les règles
  et les compile en listes de domaines autorisés/refusés, mais n'intercepte
  aucun paquet).
- Elle ne valide pas l'existence des exécutables sur le système hôte sauf via
  `host_executable()`.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-utils-absolute-path` — newtype `AbsolutePathBuf` utilisé pour
    valider et stocker les chemins absolus des `host_executable`.
- **Dépendances externes notables** :
  - `starlark` — moteur d'évaluation Starlark (parseur + évaluateur) ;
    c'est la dépendance la plus lourde.
  - `multimap` — `MultiMap<String, RuleRef>` pour indexer plusieurs règles
    par premier token de commande.
  - `serde` + `serde_json` — sérialisation de `Decision`, `RuleMatch`,
    `Evaluation` et des sorties CLI.
  - `shlex` — tokenisation shell des exemples fournis sous forme de chaîne
    dans `match` / `not_match`.
  - `thiserror` — dérivation de `Display` / `Error` pour `AmendError`.
  - `anyhow` — gestion d'erreurs dans le binaire CLI et `ExecPolicyCheckCommand`.
  - `clap` (feature `derive`) — définition des sous-commandes CLI.
  - `pretty_assertions` (dev) + `tempfile` (dev) — tests.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-cli`, `coder-config`, `coder-core`, `coder-prompts`, `coder-protocol`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Façade publique : déclare tous les modules et réexporte l'API via `pub use`. |
| `decision` | `pub(crate)` | Enum `Decision` (`Allow`, `Prompt`, `Forbidden`) avec `Ord`, `Serialize`/`Deserialize` et `parse`. |
| `rule` | `pub` | Types de règles (`PrefixRule`, `NetworkRule`), patron de correspondance (`PrefixPattern`, `PatternToken`), trait objet `Rule`, type alias `RuleRef`, enum `RuleMatch`, enum `NetworkRuleProtocol`. Fonctions de validation des exemples. |
| `policy` | `pub(crate)` | `Policy` (collection de règles indexées) et `Evaluation` (résultat d'évaluation). Logique de correspondance exacte et de résolution par basename. |
| `parser` | `pub(crate)` | `PolicyParser` (façade publique) et `PolicyBuilder` (privé). Enregistre les builtins Starlark `prefix_rule`, `network_rule`, `host_executable` et valide les exemples à la fin du parsing. |
| `amend` | `pub(crate)` | `blocking_append_allow_prefix_rule` et `blocking_append_network_rule` : I/O bloquant verrouillé pour ajouter une règle dans un fichier existant. `AmendError`. |
| `error` | `pub(crate)` | `Error`, `Result`, `ErrorLocation`, `TextPosition`, `TextRange` : types d'erreur du moteur de parsing/évaluation. |
| `execpolicycheck` | `pub(crate)` | `ExecPolicyCheckCommand` (struct clap), `load_policies`, `format_matches_json` : pont entre le CLI et le moteur. |
| `executable_name` | privé (`mod`) | `executable_lookup_key` et `executable_path_lookup_key` : normalisation des noms d'exécutables (suppression des suffixes Windows `.exe`/`.cmd`/`.bat`/`.com` ; no-op sur les autres plateformes). |
| `amend::tests` | privé (`cfg(test)`) | Tests unitaires de la mutation de fichiers de règles. |
| `tests/basic.rs` | test d'intégration | Couverture complète du parsing, de l'évaluation, de la résolution `host_executable`, des exemples `match`/`not_match`, du déduplication et des règles réseau. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum Decision` | **pub** | `decision` | Décision de politique : `Allow < Prompt < Forbidden` (ordre strict via `Ord`). Sérialisée en camelCase JSON. |
| `impl Decision` | **pub** | `decision` | `parse(raw: &str) -> Result<Self>` — parse `"allow"`, `"prompt"`, `"forbidden"`. |
| `enum PatternToken` | **pub** | `rule` | Jeton de patron : `Single(String)` (valeur exacte) ou `Alts(Vec<String>)` (alternatives). |
| `impl PatternToken` | **pub** | `rule` | `matches(&str) -> bool`, `alternatives() -> &[String]`. |
| `struct PrefixPattern` | **pub** | `rule` | Patron de préfixe : `first: Arc<str>` (premier token, clé d'index) + `rest: Arc<[PatternToken]>`. |
| `impl PrefixPattern` | **pub** | `rule` | `matches_prefix(cmd: &[String]) -> Option<Vec<String>>` : vérifie que `cmd` commence par le patron et renvoie le préfixe correspondant. |
| `enum RuleMatch` | **pub** | `rule` | Résultat de correspondance d'une règle : `PrefixRuleMatch { matched_prefix, decision, resolved_program, justification }` ou `HeuristicsRuleMatch { command, decision }`. Sérialisé en camelCase JSON. |
| `impl RuleMatch` | **pub** | `rule` | `decision() -> Decision`, `with_resolved_program(&AbsolutePathBuf) -> Self`. |
| `struct PrefixRule` | **pub** | `rule` | Règle de préfixe : `pattern: PrefixPattern`, `decision: Decision`, `justification: Option<String>`. |
| `impl Rule for PrefixRule` | **pub** (trait impl) | `rule` | Implémente `program()`, `matches()`, `as_any()`. |
| `enum NetworkRuleProtocol` | **pub** | `rule` | Protocole réseau : `Http`, `Https`, `Socks5Tcp`, `Socks5Udp`. |
| `impl NetworkRuleProtocol` | **pub** | `rule` | `parse(raw: &str) -> Result<Self>` (accepte aussi `"https_connect"`, `"http-connect"`), `as_policy_string(self) -> &'static str`. |
| `struct NetworkRule` | **pub** | `rule` | Règle réseau : `host: String`, `protocol: NetworkRuleProtocol`, `decision: Decision`, `justification: Option<String>`. |
| `trait Rule` | **pub** | `rule` | Trait objet (`Any + Debug + Send + Sync`) : `program(&self) -> &str`, `matches(&self, cmd: &[String]) -> Option<RuleMatch>`, `as_any(&self) -> &dyn Any`. |
| `type RuleRef` | **pub** | `rule` | `Arc<dyn Rule>` — référence comptée sur une règle polymorphe. |
| `struct MatchOptions` | **pub** | `policy` | Options d'évaluation : `resolve_host_executables: bool`. |
| `struct Policy` | **pub** | `policy` | Collection de règles indexées par premier token + règles réseau + table `host_executable`. |
| `impl Policy` | **pub** | `policy` | Voir §4.2. |
| `struct Evaluation` | **pub** | `policy` | Résultat d'une évaluation : `decision: Decision`, `matched_rules: Vec<RuleMatch>`. Sérialisé en camelCase JSON. |
| `impl Evaluation` | **pub** | `policy` | `is_match() -> bool`, `from_matches(Vec<RuleMatch>) -> Self` (privé). |
| `type HeuristicsFallback<'a>` | privé | `policy` | `Option<&'a dyn Fn(&[String]) -> Decision>` — alias de type interne. |
| `struct PolicyParser` | **pub** | `parser` | Façade du parsing : encapsule un `PolicyBuilder` dans un `RefCell`. |
| `impl PolicyParser` | **pub** | `parser` | `new()`, `parse(policy_identifier, policy_file_contents) -> Result<()>`, `build() -> Policy`. |
| `struct PolicyBuilder` | privé | `parser` | Accumulateur interne des règles, règles réseau, `host_executable` et validations d'exemples en attente. Implémente `ProvidesStaticType` pour être stocké dans `Evaluator::extra`. |
| `impl PolicyBuilder` | privé | `parser` | `new()`, `add_rule`, `add_network_rule`, `add_host_executable`, `add_pending_example_validation`, `validate_pending_examples_from`, `build`. |
| `struct PendingExampleValidation` | privé | `parser` | `rules`, `matches`, `not_matches`, `location` — validation d'exemples différée à la fin du parsing d'un fichier. |
| `enum AmendError` | **pub** | `amend` | Erreurs I/O et de validation lors de la mutation de fichiers de règles (12 variantes). |
| `enum Error` | **pub** | `error` | Erreurs du moteur : `InvalidDecision`, `InvalidPattern`, `InvalidExample`, `InvalidRule`, `ExampleDidNotMatch`, `ExampleDidMatch`, `Starlark`. |
| `impl Error` | **pub** | `error` | `with_location(ErrorLocation) -> Self`, `location() -> Option<ErrorLocation>`. |
| `struct TextPosition` | **pub** | `error` | Position ligne/colonne (1-indexé) dans un fichier source. |
| `struct TextRange` | **pub** | `error` | Plage `start..end` de positions textuelles. |
| `struct ErrorLocation` | **pub** | `error` | `path: String`, `range: TextRange` — localisation d'une erreur dans un fichier de règles. |
| `type Result<T>` | **pub** | `error` | `std::result::Result<T, Error>`. |
| `struct ExecPolicyCheckCommand` | **pub** | `execpolicycheck` | Arguments clap pour `coder-execpolicy check` : `rules`, `pretty`, `resolve_host_executables`, `command`. |
| `impl ExecPolicyCheckCommand` | **pub** | `execpolicycheck` | `run() -> anyhow::Result<()>`. |
| `struct ExecPolicyCheckOutput<'a>` | privé | `execpolicycheck` | DTO de sérialisation JSON de la sortie CLI : `matched_rules`, `decision`. |
| `enum Cli` | privé | `main` | Enum clap racine : variante `Check(ExecPolicyCheckCommand)`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `Decision::parse(raw: &str) -> Result<Self>` | **pub** | `decision` | Parse `"allow"` / `"prompt"` / `"forbidden"`. |
| `PatternToken::matches(&self, token: &str) -> bool` | privé | `rule` | Vérifie si `token` correspond au jeton. |
| `PatternToken::alternatives(&self) -> &[String]` | **pub** | `rule` | Renvoie les alternatives du jeton (slice d'un seul élément pour `Single`). |
| `PrefixPattern::matches_prefix(cmd: &[String]) -> Option<Vec<String>>` | **pub** | `rule` | Vérifie que `cmd` commence par le patron ; renvoie le préfixe si oui. |
| `RuleMatch::decision(&self) -> Decision` | **pub** | `rule` | Décision de la correspondance. |
| `RuleMatch::with_resolved_program(self, &AbsolutePathBuf) -> Self` | **pub** | `rule` | Enrichit un `PrefixRuleMatch` avec le chemin absolu résolu. |
| `NetworkRuleProtocol::parse(raw: &str) -> Result<Self>` | **pub** | `rule` | Parse le protocole réseau. |
| `NetworkRuleProtocol::as_policy_string(self) -> &'static str` | **pub** | `rule` | Sérialise en chaîne canonique pour les fichiers `.rules`. |
| `normalize_network_rule_host(raw: &str) -> Result<String>` | `pub(crate)` | `rule` | Normalise un hôte réseau : supprime crochets IPv6, port optionnel, point final, passe en minuscules ; rejette les wildcards et les URL complètes. |
| `validate_match_examples(policy, rules, matches) -> Result<()>` | `pub(crate)` | `rule` | Vérifie que chaque exemple dans `matches` correspond à au moins une règle. |
| `validate_not_match_examples(policy, _rules, not_matches) -> Result<()>` | `pub(crate)` | `rule` | Vérifie qu'aucun exemple dans `not_matches` ne correspond à une règle. |
| `Policy::new(rules_by_program) -> Self` | **pub** | `policy` | Construit une politique sans règles réseau ni `host_executable`. |
| `Policy::from_parts(rules_by_program, network_rules, host_executables_by_name) -> Self` | **pub** | `policy` | Constructeur complet. |
| `Policy::empty() -> Self` | **pub** | `policy` | Politique vide (aucune règle). |
| `Policy::rules(&self) -> &MultiMap<String, RuleRef>` | **pub** | `policy` | Accès en lecture à l'index des règles. |
| `Policy::network_rules(&self) -> &[NetworkRule]` | **pub** | `policy` | Accès en lecture aux règles réseau. |
| `Policy::host_executables(&self) -> &HashMap<String, Arc<[AbsolutePathBuf]>>` | **pub** | `policy` | Accès en lecture à la table des chemins d'exécutables hôtes. |
| `Policy::get_allowed_prefixes(&self) -> Vec<Vec<String>>` | **pub** | `policy` | Renvoie tous les préfixes des règles `Allow`, triés et dédupliqués. |
| `Policy::add_prefix_rule(&mut self, prefix: &[String], decision: Decision) -> Result<()>` | **pub** | `policy` | Ajoute une règle de préfixe à la politique en mémoire. |
| `Policy::add_network_rule(&mut self, host, protocol, decision, justification) -> Result<()>` | **pub** | `policy` | Ajoute une règle réseau à la politique en mémoire. |
| `Policy::set_host_executable_paths(&mut self, name, paths)` | **pub** | `policy` | Enregistre les chemins absolus d'un exécutable hôte. |
| `Policy::merge_overlay(&self, overlay: &Policy) -> Policy` | **pub** | `policy` | Fusionne deux politiques (les règles de `overlay` sont ajoutées en fin). |
| `Policy::compiled_network_domains(&self) -> (Vec<String>, Vec<String>)` | **pub** | `policy` | Compile les règles réseau en `(allowed_domains, denied_domains)` en appliquant les annulations (dernier `Allow` remplace un `Forbidden` précédent, et vice-versa). |
| `Policy::check<F>(&self, cmd: &[String], heuristics_fallback: &F) -> Evaluation` | **pub** | `policy` | Évalue une commande avec les options par défaut. |
| `Policy::check_with_options<F>(&self, cmd, fallback, options) -> Evaluation` | **pub** | `policy` | Évalue une commande avec des options explicites. |
| `Policy::check_multiple<Commands, F>(&self, commands, fallback) -> Evaluation` | **pub** | `policy` | Évalue plusieurs commandes et agrège les résultats. |
| `Policy::check_multiple_with_options<Commands, F>(&self, commands, fallback, options) -> Evaluation` | **pub** | `policy` | Idem avec des options explicites. |
| `Policy::matches_for_command(&self, cmd, heuristics_fallback) -> Vec<RuleMatch>` | **pub** | `policy` | Renvoie les règles correspondantes ; si aucune et `heuristics_fallback.is_some()`, renvoie un `HeuristicsRuleMatch`. |
| `Policy::matches_for_command_with_options(&self, cmd, heuristics_fallback, options) -> Vec<RuleMatch>` | **pub** | `policy` | Idem avec des options explicites. |
| `Policy::match_exact_rules(&self, cmd) -> Option<Vec<RuleMatch>>` | privé | `policy` | Recherche les règles dont le premier token correspond exactement. |
| `Policy::match_host_executable_rules(&self, cmd) -> Vec<RuleMatch>` | privé | `policy` | Résolution par basename : si `cmd[0]` est un chemin absolu, tente de le faire correspondre aux règles du basename, sous réserve de la table `host_executables`. |
| `upsert_domain(entries: &mut Vec<String>, host: &str)` | privé | `policy` | Supprime les doublons et ajoute `host` en fin de liste. |
| `render_pattern_token(token: &PatternToken) -> String` | privé | `policy` | Sérialise un `PatternToken` en chaîne lisible (`[alt1|alt2]` pour `Alts`). |
| `Evaluation::is_match(&self) -> bool` | **pub** | `policy` | `true` si au moins une correspondance n'est pas de type `HeuristicsRuleMatch`. |
| `Evaluation::from_matches(matched_rules: Vec<RuleMatch>) -> Self` | privé | `policy` | Construit une `Evaluation` : décision = max des décisions (invariant : `matched_rules` non vide). |
| `PolicyParser::new() -> Self` | **pub** | `parser` | Constructeur. |
| `PolicyParser::parse(&mut self, policy_identifier, policy_file_contents) -> Result<()>` | **pub** | `parser` | Parse un fichier de règles Starlark et l'accumule dans le `PolicyBuilder`. Valide les exemples du fichier courant avant de retourner. |
| `PolicyParser::build(self) -> Policy` | **pub** | `parser` | Consomme le parseur et produit la `Policy` finale. |
| `PolicyBuilder::new() -> Self` | privé | `parser` | Constructeur interne. |
| `PolicyBuilder::add_rule(&mut self, rule: RuleRef)` | privé | `parser` | Indexe une règle par son premier token. |
| `PolicyBuilder::add_network_rule(&mut self, rule: NetworkRule)` | privé | `parser` | Enregistre une règle réseau. |
| `PolicyBuilder::add_host_executable(&mut self, name, paths)` | privé | `parser` | Enregistre ou remplace la liste de chemins d'un exécutable. |
| `PolicyBuilder::add_pending_example_validation(rules, matches, not_matches, location)` | privé | `parser` | Diffère la validation des exemples. |
| `PolicyBuilder::validate_pending_examples_from(&self, start: usize) -> Result<()>` | privé | `parser` | Valide les exemples en attente depuis l'indice `start`. |
| `PolicyBuilder::build(self) -> Policy` | privé | `parser` | Consomme le builder. |
| `policy_builder<'v, 'a>(eval: &Evaluator) -> RefMut<PolicyBuilder>` | privé | `parser` | Extrait le `PolicyBuilder` de `Evaluator::extra` (deux `expect` gardés par invariant). |
| `parse_pattern<'v>(pattern: UnpackList<Value<'v>>) -> Result<Vec<PatternToken>>` | privé | `parser` | Parse la liste Starlark d'un patron. |
| `parse_pattern_token<'v>(value: Value<'v>) -> Result<PatternToken>` | privé | `parser` | Parse un jeton de patron (chaîne → `Single`, liste → `Alts` ou `Single` si un seul élément). |
| `parse_examples<'v>(examples: UnpackList<Value<'v>>) -> Result<Vec<Vec<String>>>` | privé | `parser` | Parse la liste d'exemples Starlark. |
| `parse_example<'v>(value: Value<'v>) -> Result<Vec<String>>` | privé | `parser` | Parse un exemple unique (chaîne shlex ou liste de tokens). |
| `parse_string_example(raw: &str) -> Result<Vec<String>>` | privé | `parser` | Tokenise une chaîne via `shlex::split`. |
| `parse_list_example(list: &ListRef) -> Result<Vec<String>>` | privé | `parser` | Parse une liste Starlark de tokens. |
| `parse_literal_absolute_path(raw: &str) -> Result<AbsolutePathBuf>` | privé | `parser` | Valide et convertit un chemin absolu littéral. |
| `validate_host_executable_name(name: &str) -> Result<()>` | privé | `parser` | Vérifie que `name` est un nom de fichier bare (sans séparateur de chemin). |
| `parse_network_rule_decision(raw: &str) -> Result<Decision>` | privé | `parser` | Parse la décision d'une règle réseau ; accepte `"deny"` en alias de `"forbidden"`. |
| `error_location_from_file_span(span: FileSpan) -> ErrorLocation` | privé | `parser` | Convertit un `FileSpan` Starlark en `ErrorLocation` (lignes 1-indexées). |
| `attach_validation_location(error: Error, location: Option<ErrorLocation>) -> Error` | privé | `parser` | Enrichit une erreur de validation avec sa localisation. |
| `blocking_append_allow_prefix_rule(policy_path: &Path, prefix: &[String]) -> Result<(), AmendError>` | **pub** | `amend` | Ajoute une règle `prefix_rule(pattern=[...], decision="allow")` à la fin du fichier, en créant les répertoires manquants. I/O bloquant + verrouillage advisory. |
| `blocking_append_network_rule(policy_path, host, protocol, decision, justification) -> Result<(), AmendError>` | **pub** | `amend` | Ajoute une règle `network_rule(...)` à la fin du fichier. I/O bloquant + verrouillage advisory. |
| `append_rule_line(policy_path: &Path, rule: &str) -> Result<(), AmendError>` | privé | `amend` | Crée le répertoire parent si absent, puis délègue à `append_locked_line`. |
| `append_locked_line(policy_path: &Path, line: &str) -> Result<(), AmendError>` | privé | `amend` | Ouvre/crée le fichier, le verrouille, lit son contenu, déduplique, puis écrit la nouvelle ligne. |
| `ExecPolicyCheckCommand::run(&self) -> anyhow::Result<()>` | **pub** | `execpolicycheck` | Charge les politiques, évalue la commande, imprime le JSON résultat. |
| `format_matches_json(matched_rules: &[RuleMatch], pretty: bool) -> anyhow::Result<String>` | **pub** | `execpolicycheck` | Sérialise les correspondances et la décision agrégée en JSON. |
| `load_policies(policy_paths: &[PathBuf]) -> anyhow::Result<Policy>` | **pub** | `execpolicycheck` | Lit et parse plusieurs fichiers de règles via `PolicyParser`. |
| `executable_lookup_key(raw: &str) -> String` | `pub(crate)` | `executable_name` | Normalise un nom d'exécutable : sur Windows, supprime les suffixes `.exe`/`.cmd`/`.bat`/`.com` et passe en minuscules ; identité sur les autres plateformes. |
| `executable_path_lookup_key(path: &Path) -> Option<String>` | `pub(crate)` | `executable_name` | Extrait le nom de fichier d'un chemin et applique `executable_lookup_key`. |
| `fn main() -> anyhow::Result<()>` | privé | `main` | Point d'entrée du binaire CLI. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `WINDOWS_EXECUTABLE_SUFFIXES` | privé `const [&str; 4]` (`#[cfg(windows)]`) | `executable_name` | `[".exe", ".cmd", ".bat", ".com"]` — suffixes à supprimer lors de la normalisation sur Windows. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `AmendError` | `amend::AmendError` |
| `blocking_append_allow_prefix_rule` | `amend::blocking_append_allow_prefix_rule` |
| `blocking_append_network_rule` | `amend::blocking_append_network_rule` |
| `Decision` | `decision::Decision` |
| `Error` | `error::Error` |
| `ErrorLocation` | `error::ErrorLocation` |
| `Result` | `error::Result` |
| `TextPosition` | `error::TextPosition` |
| `TextRange` | `error::TextRange` |
| `ExecPolicyCheckCommand` | `execpolicycheck::ExecPolicyCheckCommand` |
| `PolicyParser` | `parser::PolicyParser` |
| `Evaluation` | `policy::Evaluation` |
| `MatchOptions` | `policy::MatchOptions` |
| `Policy` | `policy::Policy` |
| `NetworkRuleProtocol` | `rule::NetworkRuleProtocol` |
| `PatternToken` | `rule::PatternToken` |
| `PrefixPattern` | `rule::PrefixPattern` |
| `PrefixRule` | `rule::PrefixRule` |
| `Rule` | `rule::Rule` |
| `RuleMatch` | `rule::RuleMatch` |
| `RuleRef` | `rule::RuleRef` |

> `policy::Evaluation`, `execpolicycheck::load_policies` et
> `execpolicycheck::format_matches_json` sont publics mais non réexportés à
> la racine via `pub use` ; ils restent accessibles via leur chemin de module.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_execpolicy"]
        LIB["lib.rs\npub use (façade)"]

        subgraph decision_mod["mod decision (pub crate)"]
            DEC["enum Decision\nAllow / Prompt / Forbidden"]
        end

        subgraph rule_mod["mod rule (pub)"]
            PT["enum PatternToken\nSingle / Alts"]
            PP["struct PrefixPattern"]
            PR["struct PrefixRule"]
            NR["struct NetworkRule"]
            NRP["enum NetworkRuleProtocol"]
            RM["enum RuleMatch\nPrefixRuleMatch / HeuristicsRuleMatch"]
            RT["trait Rule\n+ type RuleRef"]
            PP --> PT
            PR --> PP
            PR --> DEC
            NR --> NRP
            NR --> DEC
            RM --> DEC
            RT -.->|impl| PR
        end

        subgraph policy_mod["mod policy (pub crate)"]
            POL["struct Policy\nMultiMap rules_by_program\nVec network_rules\nHashMap host_executables"]
            EVA["struct Evaluation\ndecision + matched_rules"]
            MO["struct MatchOptions"]
            POL --> RM
            POL --> NR
            EVA --> DEC
            EVA --> RM
        end

        subgraph parser_mod["mod parser (pub crate)"]
            PPA["struct PolicyParser\n(public)"]
            PB["struct PolicyBuilder\n(privé, ProvidesStaticType)"]
            PEV["struct PendingExampleValidation\n(privé)"]
            BUILTINS["#starlark_module\nprefix_rule\nnetwork_rule\nhost_executable"]
            PPA --> PB
            PB --> PEV
            BUILTINS --> PB
        end

        subgraph amend_mod["mod amend (pub crate)"]
            AE["enum AmendError"]
            BAAPR["blocking_append_allow_prefix_rule"]
            BANR["blocking_append_network_rule"]
            BAAPR --> AE
            BANR --> AE
        end

        subgraph error_mod["mod error (pub crate)"]
            ERR["enum Error"]
            EL["struct ErrorLocation"]
            TR["struct TextRange"]
            TP["struct TextPosition"]
            EL --> TR
            TR --> TP
        end

        subgraph execcheck_mod["mod execpolicycheck (pub crate)"]
            EPC["struct ExecPolicyCheckCommand\n(clap)"]
            LP["fn load_policies"]
            FMJ["fn format_matches_json"]
            EPC --> POL
            LP --> PPA
        end

        subgraph exename_mod["mod executable_name (privé)"]
            ELK["fn executable_lookup_key\n(normalise .exe/.cmd… sur Windows)"]
            EPLK["fn executable_path_lookup_key"]
            EPLK --> ELK
        end

        LIB --> DEC
        LIB --> PR
        LIB --> POL
        LIB --> PPA
        LIB --> BAAPR
        LIB --> ERR
        LIB --> EPC
        POL --> ELK
        PB --> ELK
    end

    STARLARK["starlark (crate externe)"]
    MULTIMAP["multimap (crate externe)"]
    ABSPATH["coder-utils-absolute-path\n(crate interne)"]

    BUILTINS -.->|eval via| STARLARK
    PB -.->|ProvidesStaticType| STARLARK
    POL -.->|MultiMap| MULTIMAP
    PB -.->|MultiMap| MULTIMAP
    POL -.->|AbsolutePathBuf| ABSPATH
    PB -.->|AbsolutePathBuf| ABSPATH
```

## 6. Diagramme de flux (évaluation d'une commande)

```mermaid
flowchart TD
    A["Policy::check_with_options\ncmd, heuristics_fallback, options"]
    --> B["matches_for_command_with_options"]

    B --> C["match_exact_rules(cmd)\nrecherche rules_by_program[cmd[0]]"]
    C --> D{"correspondances\nnon vides ?"}
    D -->|oui| G["Evaluation::from_matches\ndécision = max des décisions"]

    D -->|non| E{"options.resolve_host_executables\net cmd[0] est chemin absolu ?"}
    E -->|non| F{"heuristics_fallback\npresente ?"}
    E -->|oui| H["match_host_executable_rules(cmd)\nbasename lookup + vérif host_executables"]
    H --> I{"correspondances\nnon vides ?"}
    I -->|oui| G
    I -->|non| F

    F -->|oui| J["RuleMatch::HeuristicsRuleMatch\ndecision = heuristics_fallback(cmd)"]
    J --> G
    F -->|non| K["Vec vide\n(pas de match, pas de fallback)"]
    K --> G
```

## 7. Diagramme de séquence (parsing d'un fichier de règles)

```mermaid
sequenceDiagram
    participant Caller as Crate appelante
    participant PP as PolicyParser
    participant PB as PolicyBuilder (RefCell)
    participant SL as starlark::Evaluator
    participant BF as policy_builtins (prefix_rule / network_rule / host_executable)
    participant VAL as validate_pending_examples_from

    Caller->>PP: parse("file.rules", contents)
    PP->>SL: AstModule::parse(contents, Dialect::Extended+f_strings)
    PP->>SL: eval.extra = &RefCell(PolicyBuilder)
    PP->>SL: eval_module(ast, globals=policy_builtins)

    loop pour chaque appel de builtin dans le fichier
        SL->>BF: prefix_rule(pattern, decision, match, not_match, justification)
        BF->>PB: add_rule(PrefixRule { ... })
        BF->>PB: add_pending_example_validation(rules, matches, not_matches, location)
        alt network_rule(...)
            SL->>BF: network_rule(host, protocol, decision, justification)
            BF->>PB: add_network_rule(NetworkRule { ... })
        else host_executable(...)
            SL->>BF: host_executable(name, paths)
            BF->>PB: add_host_executable(name, Vec<AbsolutePathBuf>)
        end
    end

    PP->>VAL: validate_pending_examples_from(pending_count_before)
    VAL->>VAL: pour chaque PendingExampleValidation : construit Policy locale,\nappelle validate_not_match_examples puis validate_match_examples
    VAL-->>PP: Ok(()) ou Err(Error::ExampleDid[Not]Match)

    PP-->>Caller: Ok(()) ou Err(Error)
    Caller->>PP: build()
    PP->>PB: into_inner().build()
    PB-->>Caller: Policy { rules_by_program, network_rules, host_executables_by_name }
```

## 8. Points d'attention

### Invariant `from_matches` et `#[expect(clippy::expect_used)]`

`Evaluation::from_matches` utilise `.expect(...)` avec `#[expect(clippy::expect_used)]`
pour garantir que `matched_rules` est non vide. Tous les appels depuis `check`,
`check_with_options`, `check_multiple` et `check_multiple_with_options` garantissent
cet invariant : si aucune règle ne correspond, un `HeuristicsRuleMatch` est injecté
dès lors que `heuristics_fallback` est présent. Si `heuristics_fallback` est
`None` et la liste est vide, `from_matches` n'est pas appelé (le vecteur vide
est retourné directement depuis `matches_for_command`).

### `policy_builder` — deux `expect` gardés par invariant Starlark

Dans `parser.rs`, `policy_builder(eval)` contient deux `expect` protégés par
`#[expect(clippy::expect_used)]` : l'un vérifie que `eval.extra` est peuplé,
l'autre que le type est bien `RefCell<PolicyBuilder>`. Ces invariants sont
garantis par le fait que `Evaluator::extra` est positionné juste avant
`eval_module` dans `PolicyParser::parse` et n'est jamais modifié par les
builtins eux-mêmes.

### Sémantique `max` pour la décision

`Decision` dérive `Ord` avec l'ordre `Allow < Prompt < Forbidden`. L'évaluation
agrège toutes les correspondances avec `.max()` : la décision la plus restrictive
l'emporte. Cela signifie qu'une règle `forbidden` sur un sous-préfixe écrase
toujours une règle `allow` ou `prompt` sur un préfixe plus court du même programme.

### Résolution `host_executable` — trois cas distincts

1. **Pas d'entrée `host_executable`** : le fallback par basename est autorisé
   pour tous les chemins absolus de cet exécutable.
2. **Entrée `host_executable` avec liste non vide** : le fallback n'est autorisé
   que si le chemin absolu figure dans la liste.
3. **Entrée `host_executable` avec liste vide** : le fallback est explicitement
   désactivé (le comportement de l'ancien moteur était différent ; ce choix est
   documenté dans les tests).

### Mutation de fichier — I/O bloquant et contexte async

`blocking_append_allow_prefix_rule` et `blocking_append_network_rule` utilisent
un verrouillage advisory (`file.lock()`) et sont **bloquants**. Leurs doc
comments précisent explicitement qu'ils doivent être exécutés via
`tokio::task::spawn_blocking` depuis un contexte async.

La déduplication est effectuée par comparaison de lignes complètes : deux appels
consécutifs avec le même préfixe ne produisent qu'une seule ligne dans le fichier.

### Aliasing du premier token uniquement

Quand le premier token d'un `prefix_rule` est une liste d'alternatives (`Alts`),
le parser crée **une règle distincte par alternative** (expansion cartésienne
sur le premier token). Les tokens suivants (`rest`) sont stockés en `Arc` partagé
entre toutes les règles générées. Les tokens `rest` ne sont, eux, jamais
cartésianement expansés : `PatternToken::Alts` dans `rest` représente « n'importe
laquelle de ces valeurs pour ce token ».

### Format de fichier `.rules` — Starlark étendu

Le dialecte utilisé est `Dialect::Extended` avec `enable_f_strings = true`. La
crate n'expose pas de schéma JSON ou TOML pour les règles ; le seul format
supporté est le Starlark avec les builtins `prefix_rule`, `network_rule` et
`host_executable`. Le fichier d'exemple se trouve dans
`execpolicy/examples/example.codexpolicy`.

### `network_rule` : alias `deny` → `Forbidden`

La décision `"deny"` est acceptée uniquement pour les `network_rule` (via
`parse_network_rule_decision`), pas pour les `prefix_rule`. C'est un choix
délibéré de compatibilité de vocabulaire avec les systèmes de proxy réseau.

### Absence de `unsafe`

La crate est entièrement `safe` : aucun `unsafe` n'est présent. Elle respecte
le `#![forbid(unsafe_code)]` du workspace.

### Dette et TODO observés

- La bibliothèque de règles est décrite dans l'existant README comme étant
  « en preview » (API instable, breaking changes possibles).
- Le commentaire dans `README.md` mentionne un moteur legacy `codex-execpolicy-legacy`
  qui n'est pas dans ce workspace ; la migration est apparemment en cours.
- `format_matches_json` et `load_policies` dans `execpolicycheck` sont `pub`
  mais non réexportés à la racine de la crate, ce qui peut surprendre les
  consommateurs qui s'attendent à une API plate.
