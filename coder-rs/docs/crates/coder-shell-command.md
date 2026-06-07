<!--
Documentation détaillée de la crate coder-shell-command (monorepo coder-rs, ex-Codex).
Inventaire exhaustif extrait du code réel (src/*.rs). Identifiants Rust conservés.
-->

# coder-shell-command

> Parsing et classification de sécurité des commandes shell pilotées par le
> modèle : extraction du script depuis un wrapper `bash -lc` / `pwsh -Command`,
> lecture AST (tree-sitter-bash pour POSIX, processus PowerShell long-lived pour
> Windows), résumé lisible des actions (`Read` / `ListFiles` / `Search` /
> `Unknown`) et heuristiques « commande sûre » / « commande dangereuse ».

| | |
|---|---|
| **Couche** | 4 |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-shell-command` est la **couche d'analyse statique des commandes shell**
que le modèle propose d'exécuter. Une commande arrive sous la forme d'un argv
déjà tokenisé (`&[String]`), typiquement un wrapper du genre
`["bash", "-lc", "<script>"]` ou `["pwsh", "-NoProfile", "-Command", "<script>"]`.
La crate sert trois objectifs distincts mais reliés :

1. **Extraction et parsing du script** (`bash`, `powershell`, `parse_command`) :
   reconnaître le wrapper du shell, en extraire le corps de script, puis le
   décomposer en une séquence de commandes simples argv-only à l'aide d'un
   arbre tree-sitter (Bash/Zsh/Sh) ou d'un parseur AST PowerShell. Le parsing
   est volontairement **conservateur** : tout ce qui introduit dynamisme,
   substitution, redirection ou effet de bord arbitraire est rejeté (`None`)
   plutôt que deviné.

2. **Résumé lisible des actions** (`parse_command`) : transformer une commande
   arbitraire en une liste de [`ParsedCommand`] (réexporté de `coder-protocol`)
   décrivant ce que la commande *fait* du point de vue utilisateur — lire un
   fichier (`Read`), lister un répertoire (`ListFiles`), chercher (`Search`),
   ou indéterminé (`Unknown`). Le parsing est *lossy* par conception : il vise
   un résumé d'IHM, pas une exécution fidèle.

3. **Classification de sécurité** (`command_safety`) : décider si une commande
   est *connue comme sûre* (lecture seule, auto-approuvable —
   `is_known_safe_command`) ou *potentiellement dangereuse* (`rm -rf`,
   `Remove-Item -Force`, lancement GUI avec URL, suppression CMD `del /f`…
   — `command_might_be_dangerous`). Sur Windows, ces décisions s'appuient sur
   un **processus PowerShell persistant** qui parse le script via l'AST .NET
   (`powershell_parser.ps1`).

**Frontières (ce que la crate ne fait PAS)** :

- elle n'**exécute** aucune commande métier (le seul `spawn` est celui du
  *parseur* PowerShell sur Windows, et quelques sondes `which` / `$PSHOME`) ;
- elle ne décide pas de la **politique d'approbation** finale — elle fournit la
  matière (sûr / dangereux / résumé) que `coder-core` (`exec_policy`) combine ;
- elle ne couvre **pas** un shell complet : seuls `bash`/`zsh`/`sh`/`pwsh`/
  `powershell`/`cmd` sont reconnus, et seule une grammaire restreinte de scripts
  est acceptée.

## 2. Position architecturale

- **Couche** : 4.
- **Dépendances internes** (crates du workspace) :
  - `coder-protocol` — fournit l'enum [`ParsedCommand`]
    (`coder_protocol::parse_command::ParsedCommand`), type de retour de
    `parse_command`.
  - `coder-utils-absolute-path` — fournit `AbsolutePathBuf`
    (résolution / localisation des exécutables `powershell.exe` / `pwsh.exe`).
- **Dépendances externes notables** (depuis `Cargo.toml`) :
  - `tree-sitter` (0.25) + `tree-sitter-bash` (0.25) — parsing AST des scripts
    Bash/Zsh/Sh.
  - `shlex` (1.3) — découpe (`split`) et jointure (`try_join`) sûres de tokens
    shell.
  - `serde` + `serde_json` — protocole JSON requête/réponse avec le parseur
    PowerShell.
  - `base64` (0.22) — encodage UTF-16LE → base64 du script envoyé au parseur
    PowerShell (`-EncodedCommand`).
  - `regex` (1.12) + `once_cell` (1.20) — détection d'URL dans les heuristiques
    dangereuses Windows (`looks_like_url`).
  - `url` (2) — validation du schéma (`http` / `https`) des URL détectées.
  - `which` (8) — localisation des exécutables PowerShell dans le `PATH`.
  - `anyhow`, `pretty_assertions` (dev) — tests.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-core`, `coder-tui`, `coder-app-server`, `coder-app-server-protocol`,
  `coder-mcp-server`, `coder-memories-read`, `coder-utils-cli`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade : déclare les modules et réexporte les deux sous-modules de `command_safety` (`is_dangerous_command`, `is_safe_command`). |
| `shell_detect` | privé (`mod`) | Détection du type de shell à partir du chemin de l'exécutable : enum `ShellType` + `detect_shell_type`. |
| `bash` | **pub** (`pub mod`) | Parsing tree-sitter-bash : `try_parse_shell`, séquence de commandes argv-only (`try_parse_word_only_commands_sequence`), extraction `bash -lc`, helpers heredoc/quotes. |
| `powershell` | **pub** (`pub mod`) | Extraction et préfixage UTF-8 des invocations PowerShell, localisation des exécutables, parsing du corps via l'AST PowerShell. |
| `parse_command` | **pub** (`pub mod`) | Cœur du résumé lisible : `parse_command`, `parse_command_impl` et toute la logique de classification `Read`/`ListFiles`/`Search`/`Unknown`. |
| `command_safety` | `pub(crate)` (`mod`) | Conteneur des sous-modules de sécurité. |
| `command_safety::is_safe_command` | **pub** (réexporté) | Liste blanche lecture-seule (`is_known_safe_command`, `is_safe_git_command`, `is_safe_powershell_words`). |
| `command_safety::is_dangerous_command` | **pub** (réexporté) | Heuristiques de danger (`command_might_be_dangerous`, `find_git_subcommand`, `executable_name_lookup_key`). |
| `command_safety::powershell_parser` | privé (`mod`) | Pont vers le processus PowerShell persistant (protocole JSON, cache de processus). |
| `command_safety::windows_safe_commands` | `pub(crate)` (`#[cfg(windows)]`) | Liste blanche PowerShell Windows (parse l'invocation, valide les cmdlets read-only). |
| `command_safety::windows_dangerous_commands` | privé (`#[path]` + `#[cfg(windows)]`) | Heuristiques de danger Windows (PowerShell / CMD / lancement GUI). |

> Les modules `bash`, `powershell`, `parse_command` sont **publics** et
> directement accessibles (`coder_shell_command::bash::…`). `command_safety` est
> `pub(crate)`, mais ses deux sous-modules `is_dangerous_command` et
> `is_safe_command` sont **réexportés** par `lib.rs` (voir §4.4) : l'API publique
> de sécurité est donc `coder_shell_command::is_safe_command::…` et
> `coder_shell_command::is_dangerous_command::…`.

## 4. Inventaire complet (pub + privé)

> Inventaire exhaustif par module. La colonne *Visibilité* indique la visibilité
> réelle au point de définition. Les blocs de tests `#[cfg(test)]` ne sont pas
> inventoriés (helpers `vec_str` / `parse_seq` / fonctions `#[test]`), sauf les
> `mod tests` eux-mêmes signalés en §4.5. Le fichier `powershell_parser.ps1`
> (script PowerShell intégré via `include_str!`) est décrit en §8.

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum ShellType { Zsh, Bash, PowerShell, Sh, Cmd }` | `pub(crate)` | `shell_detect` | Type de shell détecté ; `#[derive(Debug, PartialEq, Eq, Clone, Copy)]`. |
| `struct PowershellParserProcess` | privé | `command_safety::powershell_parser` | Un processus parseur PowerShell long-lived (champs `child`, `stdin`, `stdout`, `next_request_id`). |
| `impl PowershellParserProcess` | privé | `command_safety::powershell_parser` | Méthodes `spawn` / `parse`. |
| `impl Drop for PowershellParserProcess` | privé | `command_safety::powershell_parser` | `drop` tue le processus enfant (`kill_child`). |
| `enum PowershellParseOutcome { Commands(Vec<Vec<String>>), Unsupported, Failed }` | `pub(super)` | `command_safety::powershell_parser` | Résultat d'un parse PowerShell ; `#[derive(Debug, PartialEq, Eq)]`. |
| `struct PowershellParserRequest { id: u64, payload: String }` | privé | `command_safety::powershell_parser` | Requête JSON (`#[derive(Serialize)]`) ; `payload` = script base64 UTF-16LE. |
| `struct PowershellParserResponse { id: u64, status: String, commands: Option<Vec<Vec<String>>> }` | privé | `command_safety::powershell_parser` | Réponse JSON (`#[derive(Deserialize)]`, `#[serde(deny_unknown_fields)]`). |
| `impl PowershellParserResponse` | privé | `command_safety::powershell_parser` | Méthode `into_outcome` (mappe `status` → `PowershellParseOutcome`). |
| `enum GitOptionPattern { Exact(&'static str), ShortWithInlineValue(&'static str), Prefix(&'static str) }` | privé | `command_safety::is_safe_command` | Motif de reconnaissance d'option git ; `#[derive(Clone, Copy)]`. |
| `impl GitOptionPattern` | privé | `command_safety::is_safe_command` | Méthode `matches(self, arg: &str) -> bool`. |
| `struct ParsedPowershell { tokens: Vec<String> }` | privé | `command_safety::windows_dangerous_commands` | Tokens à plat issus d'une invocation PowerShell (best-effort shlex). |

> **Type externe central** : [`ParsedCommand`]
> (`coder_protocol::parse_command::ParsedCommand`), enum à 4 variantes —
> `Read { cmd, name, path }`, `ListFiles { cmd, path }`,
> `Search { cmd, query, path }`, `Unknown { cmd }`. Il n'est **pas** défini dans
> cette crate (il vient de `coder-protocol`) mais constitue le type de retour de
> tout le module `parse_command`.

### 4.2 Fonctions et méthodes

#### Module `shell_detect`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `detect_shell_type(shell_path: &PathBuf) -> Option<ShellType>` | `pub(crate)` | Mappe `zsh`/`sh`/`cmd`/`bash`/`pwsh`/`powershell` → `ShellType` ; sinon retombe récursivement sur le `file_stem` du chemin. |

#### Module `bash`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `try_parse_shell(shell_lc_arg: &str) -> Option<Tree>` | **pub** | Parse une source shell via tree-sitter-bash ; `None` si échec. (`expect("load bash grammar")` toléré par `#[expect(clippy::expect_used)]`.) |
| `try_parse_word_only_commands_sequence(tree: &Tree, src: &str) -> Option<Vec<Vec<String>>>` | **pub** | Valide que l'arbre ne contient que des nœuds/opérateurs autorisés (`&&`, `\|\|`, `;`, `\|`) puis extrait la séquence de commandes argv-only ; `None` si construit interdit (sous-shell, redirection, substitution…). |
| `extract_bash_command(command: &[String]) -> Option<(&str, &str)>` | **pub** | Reconnaît `[shell, "-lc"\|"-c", script]` pour `zsh`/`bash`/`sh` ; retourne `(shell, script)`. |
| `parse_shell_lc_plain_commands(command: &[String]) -> Option<Vec<Vec<String>>>` | **pub** | Combine `extract_bash_command` + `try_parse_shell` + `try_parse_word_only_commands_sequence`. |
| `parse_shell_lc_single_command_prefix(command: &[String]) -> Option<Vec<String>>` | **pub** | Cas heredoc (`<<`) : retourne l'argv de l'unique commande si le script contient exactement un nœud `command` avec heredoc et pas de `file_redirect`. |
| `parse_plain_command_from_node(cmd: Node, src: &str) -> Option<Vec<String>>` | privé | Extrait les mots d'un nœud `command` (word/number/string/raw_string/concatenation) ; rejette toute expansion. |
| `parse_heredoc_command_words(cmd: Node, src: &str) -> Option<Vec<String>>` | privé | Variante heredoc : n'accepte que des mots/nombres littéraux + attachements heredoc autorisés. |
| `is_literal_word_or_number(node: Node) -> bool` | privé | Vrai si le nœud est un `word`/`number` sans enfant nommé (pas d'expansion). |
| `is_allowed_heredoc_attachment_kind(kind: &str) -> bool` | privé | Liste blanche de nœuds heredoc (`heredoc_body`, `heredoc_redirect`, `redirected_statement`…). |
| `find_single_command_node(root: Node) -> Option<Node>` | privé | Retourne l'unique nœud `command` ; `None` s'il y en a 0 ou ≥ 2. |
| `has_named_descendant_kind(node: Node, kind: &str) -> bool` | privé | DFS : présence d'un descendant nommé d'un `kind` donné. |
| `parse_double_quoted_string(node: Node, src: &str) -> Option<String>` | privé | Décode un `string` ne contenant que du `string_content` (sinon `None`). |
| `parse_raw_string(node: Node, src: &str) -> Option<String>` | privé | Décode un `raw_string` (simple quotes). |

#### Module `powershell`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `prefix_powershell_script_with_utf8(command: &[String]) -> Vec<String>` | **pub** | Préfixe le corps de script PowerShell par `UTF8_OUTPUT_PREFIX` (idempotent) pour forcer la sortie console UTF-8. |
| `extract_powershell_command(command: &[String]) -> Option<(&str, &str)>` | **pub** | Reconnaît `[pwsh\|powershell, flags…, -Command\|-c, script]` ; valide chaque flag contre `POWERSHELL_FLAGS` ; retourne `(shell, script)`. |
| `parse_powershell_command_into_plain_commands(command: &[String]) -> Option<Vec<Vec<String>>>` | **pub** | Déballe le corps `-Command` puis délègue à `try_parse_powershell_ast_commands`. |
| `try_find_powershell_executable_blocking() -> Option<AbsolutePathBuf>` | **pub** | Localise `powershell.exe` dans le `PATH` (Windows PowerShell 5.x). |
| `try_find_pwsh_executable_blocking() -> Option<AbsolutePathBuf>` | **pub** | Localise `pwsh.exe` (PowerShell Core 6+) via `$PSHOME` puis `PATH`. |
| `try_find_powershellish_executable_in_path(candidates: &[&str]) -> Option<AbsolutePathBuf>` | privé | Résout les candidats via `which`, vérifie qu'ils répondent, convertit en `AbsolutePathBuf`. |
| `is_powershellish_executable_available(powershell_or_pwsh_exe: &Path) -> bool` | privé | Sonde `-Command "Write-Output ok"` et vérifie le succès. |

#### Module `parse_command`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `shlex_join(tokens: &[String]) -> String` | **pub** | Jointure shlex sûre ; fallback `"<command included NUL byte>"`. |
| `extract_shell_command(command: &[String]) -> Option<(&str, &str)>` | **pub** | `extract_bash_command` sinon `extract_powershell_command`. |
| `parse_command(command: &[String]) -> Vec<ParsedCommand>` | **pub** | Point d'entrée : appelle `parse_command_impl`, déduplique les commandes consécutives, et collapse en un seul `Unknown` si une seule l'est. |
| `parse_command_impl(command: &[String]) -> Vec<ParsedCommand>` | **pub** | Cœur : bash-lc → `parse_shell_lc_commands` ; powershell → `Unknown` ; sinon normalise, découpe sur connecteurs, suit les `cd`, résume puis simplifie en boucle. |
| `single_unknown_for_command(command: &[String]) -> ParsedCommand` | privé | Construit le `Unknown` final (corps du script si wrapper reconnu, sinon `shlex_join`). |
| `simplify_once(commands: &[ParsedCommand]) -> Option<Vec<ParsedCommand>>` | privé | Une passe de simplification (drop `echo …`, drop `cd …` suivi, drop `true`, drop `nl -flags`). |
| `is_valid_sed_n_arg(arg: Option<&str>) -> bool` | privé | Valide un argument `sed -n` du type `N,Mp` / `Np`. |
| `sed_read_path(args: &[String]) -> Option<String>` | privé | Extrait le fichier lu par un `sed -n <range> file`. |
| `normalize_tokens(cmd: &[String]) -> Vec<String>` | privé | Retire les préfixes `yes\|`/`no\|`, ou re-shlex le corps `bash -c`/`-lc`. |
| `contains_connectors(tokens: &[String]) -> bool` | privé | Détecte `&&`/`\|\|`/`\|`/`;`. |
| `split_on_connectors(tokens: &[String]) -> Vec<Vec<String>>` | privé | Découpe en segments sur les connecteurs. |
| `trim_at_connector(tokens: &[String]) -> Vec<String>` | privé | Tronque au premier connecteur. |
| `short_display_path(path: &str) -> String` | privé | Raccourcit un chemin au dernier composant utile (ignore `build`/`dist`/`node_modules`/`src`). |
| `skip_flag_values<'a>(args: &'a [String], flags_with_vals: &[&str]) -> Vec<&'a String>` | privé | Filtre les valeurs consommées par des flags ; gère `--` et `--flag=val`. |
| `first_non_flag_operand(args: &[String], flags_with_vals: &[&str]) -> Option<String>` | privé | Premier opérande positionnel. |
| `single_non_flag_operand(args: &[String], flags_with_vals: &[&str]) -> Option<String>` | privé | Opérande positionnel unique (`None` s'il y en a 0 ou ≥ 2). |
| `positional_operands<'a>(args: &'a [String], flags_with_vals: &[&str]) -> Vec<&'a String>` | privé | Tous les opérandes positionnels. |
| `parse_grep_like(main_cmd: &[String], args: &[String]) -> ParsedCommand` | privé | Résume grep/egrep/fgrep/git-grep en `Search { query, path }`. |
| `awk_data_file_operand(args: &[String]) -> Option<String>` | privé | Détecte le fichier de données d'un `awk`. |
| `python_walks_files(args: &[String]) -> bool` | privé | Heuristique `python -c` parcourant des fichiers (`os.walk`, `glob.glob`, `pathlib.Path`…). |
| `is_python_command(cmd: &str) -> bool` | privé | Vrai pour `python`/`python2`/`python3`/`python3.x`. |
| `cd_target(args: &[String]) -> Option<String>` | privé | Cible d'un `cd` (gère `--`, `-L`/`-P`). |
| `is_pathish(s: &str) -> bool` | privé | Heuristique « ressemble à un chemin ». |
| `parse_fd_query_and_path(tail: &[String]) -> (Option<String>, Option<String>)` | privé | Sépare requête/chemin pour `fd`. |
| `parse_find_query_and_path(tail: &[String]) -> (Option<String>, Option<String>)` | privé | Sépare requête/chemin pour `find` (`-name`/`-iname`/`-path`/`-regex`). |
| `parse_shell_lc_commands(original: &[String]) -> Option<Vec<ParsedCommand>>` | privé | Pipeline bash-lc complet : parse, drop des helpers de formatage, suivi des `cd`, simplification, ré-attribution du `cmd`. |
| `is_small_formatting_command(tokens: &[String]) -> bool` | privé | Vrai pour helpers de pipe (`wc`/`tr`/`cut`/`head`/`tail`/`sed`/`awk`/`xargs`…) sans opérande fichier clair. |
| `is_mutating_xargs_command(tokens: &[String]) -> bool` | privé | Vrai si le sous-commande `xargs` mute (sed/perl in-place, `rg --replace`). |
| `xargs_subcommand(tokens: &[String]) -> Option<&[String]>` | privé | Extrait la sous-commande après les flags `xargs`. |
| `xargs_is_mutating_subcommand(tokens: &[String]) -> bool` | privé | Teste perl/ruby/sed/rg pour mutation. |
| `xargs_has_in_place_flag(tokens: &[String]) -> bool` | privé | Détecte `-i`/`-pi`/`--in-place`. |
| `drop_small_formatting_commands(commands: Vec<Vec<String>>) -> Vec<Vec<String>>` | privé | Retire les commandes de formatage de la séquence. |
| `summarize_main_tokens(main_cmd: &[String]) -> ParsedCommand` | privé | **Le grand `match`** : classe ls/eza/tree/du/rg/git/fd/find/grep/ag/cat/bat/less/more/head/tail/awk/nl/sed/python → `Read`/`ListFiles`/`Search`/`Unknown`. |
| `is_abs_like(path: &str) -> bool` | privé | Vrai si chemin absolu (POSIX, drive Windows `C:\`, UNC `\\`). |
| `join_paths(base: &str, rel: &str) -> String` | privé | Joint `base`+`rel` sauf si `rel` est absolu. |

#### Module `command_safety::is_safe_command`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `is_known_safe_command(command: &[String]) -> bool` | **pub** | Liste blanche lecture-seule (alias `zsh`→`bash`) : exec direct, Windows safelist, ou `bash -lc` dont **toutes** les sous-commandes sont sûres. |
| `is_safe_powershell_words(command: &[String]) -> bool` | **pub** | Délègue à la safelist PowerShell Windows ; `false` hors Windows. |
| `is_safe_to_call_with_exec(command: &[String]) -> bool` | privé | Liste blanche par exécutable (cat/grep/head/ls/sed/git/find/rg/base64…) avec garde-fous d'options. |
| `is_safe_git_command(command: &[String]) -> bool` | `pub(crate)` | `git status\|log\|diff\|show\|branch` en lecture seule (refuse options globales/sous-commande dangereuses). |
| `git_branch_is_read_only(branch_args: &[String]) -> bool` | privé | `git branch` sans mutation (n'accepte que `--list`/`-a`/`-r`/`-v`/`--format=`…). |
| `git_matches_option_pattern(arg: &str, patterns: &[GitOptionPattern]) -> bool` | privé | Teste un arg contre une liste de motifs. |
| `git_has_unsafe_global_option(global_args: &[String]) -> bool` | privé | Détecte option globale git dangereuse (`-c`/`-C`/`--git-dir`/`--paginate`…). |
| `git_subcommand_args_are_read_only(args: &[String]) -> bool` | privé | Refuse `--output`/`--ext-diff`/`--exec`… dans la sous-commande. |
| `is_valid_sed_n_arg(arg: Option<&str>) -> bool` | privé | (Doublon local) valide `sed -n` du type `(\d+,)?\d+p`. |

#### Module `command_safety::is_dangerous_command`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `command_might_be_dangerous(command: &[String]) -> bool` | **pub** | Heuristiques de danger : Windows, exec direct (`rm -f`/`-rf`, `sudo …`), ou n'importe quelle sous-commande d'un `bash -lc`. |
| `is_dangerous_powershell_words(command: &[String]) -> bool` | **pub** | Délègue aux heuristiques Windows sur tokens PowerShell ; `false` hors Windows. |
| `is_git_global_option_with_value(arg: &str) -> bool` | privé | Option git globale consommant la valeur suivante. |
| `is_git_global_option_with_inline_value(arg: &str) -> bool` | privé | Option git globale `--opt=val` ou `-Cval`/`-cval`. |
| `executable_name_lookup_key(raw: &str) -> Option<String>` | `pub(crate)` | Basename normalisé (Windows : lowercase + strip `.exe`/`.cmd`/`.bat`/`.com`). |
| `find_git_subcommand<'a>(command: &'a [String], subcommands: &[&str]) -> Option<(usize, &'a str)>` | `pub(crate)` | Localise la sous-commande git en sautant les options globales ; partagé avec `is_safe_command`. |
| `is_dangerous_to_call_with_exec(command: &[String]) -> bool` | privé | `rm -f`/`rm -rf` ; déballe `sudo <cmd>`. |

#### Module `command_safety::powershell_parser`

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `parse_with_powershell_ast(executable: &str, script: &str) -> PowershellParseOutcome` | `pub(super)` | Point d'entrée : cache `static` de processus parseurs (mutex) par exécutable. |
| `try_parse_powershell_ast_commands(executable: &str, script: &str) -> Option<Vec<Vec<String>>>` | `pub(crate)` | Convertit `PowershellParseOutcome` en `Option`. |
| `parse_with_cached_process(parser_processes: &mut HashMap<…>, executable: &str, script: &str) -> PowershellParseOutcome` | privé | Réutilise/relance le processus ; retry une fois si stdio cassée. |
| `encode_powershell_base64(script: &str) -> String` | privé | Encode un script en UTF-16LE → base64. |
| `encoded_parser_script() -> &'static str` | privé | Script `powershell_parser.ps1` encodé une fois (`LazyLock`). |
| `PowershellParserProcess::spawn(executable: &str) -> io::Result<Self>` | privé | Lance `powershell -EncodedCommand <parseur>` avec stdin/stdout pipés. |
| `PowershellParserProcess::parse(&mut self, script: &str) -> io::Result<PowershellParseOutcome>` | privé | Envoie une requête JSON, lit la réponse, vérifie l'`id`. |
| `take_child_stdin(child: &mut Child) -> io::Result<ChildStdin>` | privé | Récupère le stdin du processus. |
| `take_child_stdout(child: &mut Child) -> io::Result<BufReader<ChildStdout>>` | privé | Récupère le stdout (bufferisé). |
| `serialize_request(request: &PowershellParserRequest) -> io::Result<String>` | privé | Sérialise la requête JSON. |
| `deserialize_response(response_line: &str) -> io::Result<PowershellParserResponse>` | privé | Désérialise la réponse JSON. |
| `PowershellParserResponse::into_outcome(self) -> PowershellParseOutcome` | privé | `status` "ok"/"unsupported"/autre → variante d'outcome ; rejette commandes/mots vides. |
| `kill_child(child: &mut Child)` | privé | `kill()` + `wait()` best-effort. |

#### Module `command_safety::windows_safe_commands` (`#[cfg(windows)]`)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `is_safe_command_windows(command: &[String]) -> bool` | **pub** | Vrai si l'invocation PowerShell se décompose en commandes **toutes** read-only. |
| `is_safe_powershell_words(words: &[String]) -> bool` | `pub(crate)` | Safelist de cmdlets read-only (echo/ls/cat/select-string/git/rg…) ; rejette cmdlets à effet de bord même imbriquées. |
| `try_parse_powershell_command_sequence(command: &[String]) -> Option<Vec<Vec<String>>>` | privé | Décompose une invocation commençant par un binaire PowerShell. |
| `parse_powershell_invocation(executable: &str, args: &[String]) -> Option<Vec<Vec<String>>>` | privé | Analyse les flags (`-Command`/`-NoProfile`…), rejette `-EncodedCommand`/`-File`…. |
| `parse_powershell_script(executable: &str, script: &str) -> Option<Vec<Vec<String>>>` | privé | Délègue au parseur AST. |
| `is_powershell_executable(exe: &str) -> bool` | privé | Basename ∈ {powershell(.exe), pwsh(.exe)}. |
| `join_arguments_as_script(args: &[String]) -> String` | privé | Recompose un script à partir d'args (quoting). |
| `quote_argument(arg: &str) -> String` | privé | Quote PowerShell simple (`'…'` si espace). |
| `is_safe_ripgrep(words: &[String]) -> bool` | privé | Refuse `rg --pre`/`--hostname-bin`/`--search-zip`/`-z`. |

#### Module `command_safety::windows_dangerous_commands` (`#[cfg(windows)]`)

| Signature | Visibilité | Rôle |
|-----------|-----------|------|
| `is_dangerous_command_windows(command: &[String]) -> bool` | **pub** | Agrège PowerShell + CMD + lancement GUI direct. |
| `is_dangerous_powershell_words(words: &[String]) -> bool` | `pub(crate)` | URL + `Start-Process`/`Invoke-Item`/ShellExecute, ou `Remove-Item -Force`… |
| `is_dangerous_powershell(command: &[String]) -> bool` | privé | Parse l'invocation PowerShell puis applique `is_dangerous_powershell_words`. |
| `is_dangerous_cmd(command: &[String]) -> bool` | privé | `cmd /c … start <url>`, `del /f`, `rd /s /q`… (split des opérateurs CMD). |
| `is_direct_gui_launch(command: &[String]) -> bool` | privé | `explorer`/`mshta`/`rundll32`/navigateur + URL. |
| `split_embedded_cmd_operators(token: &str) -> Vec<String>` | privé | Découpe `echo hi&del` → `["echo hi", "&", "del"]`. |
| `has_force_delete_cmdlet(tokens: &[String]) -> bool` | privé | Détecte cmdlet de suppression + `-Force` dans le même segment. |
| `has_force_flag_cmd(args: &[String]) -> bool` | privé | Flag `/f` (CMD). |
| `has_recursive_flag_cmd(args: &[String]) -> bool` | privé | Flag `/s` (CMD). |
| `has_quiet_flag_cmd(args: &[String]) -> bool` | privé | Flag `/q` (CMD). |
| `args_have_url(args: &[String]) -> bool` | privé | Au moins un arg ressemble à une URL. |
| `looks_like_url(token: &str) -> bool` | privé | Extrait/valide une URL `http(s)` via regex + `Url::parse`. |
| `executable_basename(exe: &str) -> Option<String>` | privé | Basename lowercase. |
| `is_powershell_executable(exe: &str) -> bool` | privé | Basename ∈ {powershell(.exe), pwsh(.exe)}. |
| `is_browser_executable(name: &str) -> bool` | privé | chrome/msedge/firefox/iexplore (.exe). |
| `parse_powershell_invocation(args: &[String]) -> Option<ParsedPowershell>` | privé | Best-effort shlex du corps `-Command` → `ParsedPowershell`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `POWERSHELL_FLAGS: &[&str]` | privé `const` | `powershell` | `["-nologo", "-noprofile", "-command", "-c"]` — flags PowerShell tolérés avant `-Command`. |
| `UTF8_OUTPUT_PREFIX: &str` | **pub** `const` | `powershell` | Préfixe `try { [Console]::OutputEncoding=…UTF8 } catch {}\n` forçant la sortie UTF-8. |
| `ALLOWED_KINDS: &[&str]` | privé `const` (local fn) | `bash` | Nœuds tree-sitter autorisés dans une séquence argv-only. |
| `ALLOWED_PUNCT_TOKENS: &[&str]` | privé `const` (local fn) | `bash` | Tokens de ponctuation/opérateurs autorisés (`&&`, `\|\|`, `;`, `\|`, `"`, `'`). |
| `POWERSHELL_PARSER_SCRIPT: &str` | privé `const` | `command_safety::powershell_parser` | `include_str!("powershell_parser.ps1")` — corps du parseur PowerShell. |
| `PARSER_PROCESSES: LazyLock<Mutex<HashMap<String, PowershellParserProcess>>>` | privé `static` (local fn) | `command_safety::powershell_parser` | Cache des processus parseurs par exécutable. |
| `ENCODED: LazyLock<String>` | privé `static` (local fn) | `command_safety::powershell_parser` | Script parseur encodé base64 (mémoïsé). |
| `UNSAFE_BASE64_OPTIONS: &[&str]` | privé `const` (local fn) | `is_safe_command` | `["-o", "--output"]`. |
| `UNSAFE_FIND_OPTIONS: &[&str]` | privé `const` (local fn) | `is_safe_command` | `-exec`/`-delete`/`-fprintf`… interdisant l'auto-approbation de `find`. |
| `UNSAFE_RIPGREP_OPTIONS_WITH_ARGS: &[&str]` | privé `const` (local fn) | `is_safe_command` | `["--pre", "--hostname-bin"]`. |
| `UNSAFE_RIPGREP_OPTIONS_WITHOUT_ARGS: &[&str]` | privé `const` (local fn) | `is_safe_command` | `["--search-zip", "-z"]`. |
| `UNSAFE_GIT_GLOBAL_OPTIONS: &[GitOptionPattern]` | privé `const` | `is_safe_command` | Options git globales dangereuses (`-c`/`-C`/`--git-dir`/`--paginate`…). |
| `UNSAFE_GIT_SUBCOMMAND_OPTIONS: &[GitOptionPattern]` | privé `const` | `is_safe_command` | `--output`/`--ext-diff`/`--textconv`/`--exec`. |
| `CMD_SEPARATORS: &[&str]` | privé `const` (local fn) | `windows_dangerous_commands` | `["&", "&&", "\|", "\|\|"]`. |
| `DELETE_CMDLETS: &[&str]` | privé `const` (local fn) | `windows_dangerous_commands` | `remove-item`/`ri`/`rm`/`del`/`erase`/`rd`/`rmdir`. |
| `SEG_SEPS: &[char]` | privé `const` (local fn) | `windows_dangerous_commands` | `[';', '\|', '&', '\n', '\r', '\t']`. |
| `SOFT_SEPS: &[char]` | privé `const` (local fn) | `windows_dangerous_commands` | `['{', '}', '(', ')', '[', ']', ',', ';']`. |
| `RE: Lazy<Option<Regex>>` | privé `static` (local fn) | `windows_dangerous_commands` | Regex d'extraction d'URL inline. |
| `UNSAFE_RIPGREP_OPTIONS_WITH_ARGS` / `…_WITHOUT_ARGS` | privé `const` (local fn) | `windows_safe_commands` | Variante Windows du garde-fou ripgrep. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source | Nature |
|----------|--------|--------|
| `is_dangerous_command` | `command_safety::is_dangerous_command` | **module** (donne accès à `command_might_be_dangerous`, `is_dangerous_powershell_words`, `find_git_subcommand`, `executable_name_lookup_key`). |
| `is_safe_command` | `command_safety::is_safe_command` | **module** (donne accès à `is_known_safe_command`, `is_safe_powershell_words`, `is_safe_git_command`). |

> Les modules `bash`, `powershell`, `parse_command` sont `pub mod` : leur API est
> consommée directement (ex. `coder_shell_command::parse_command::parse_command`,
> `coder_shell_command::bash::parse_shell_lc_plain_commands`,
> `coder_shell_command::powershell::prefix_powershell_script_with_utf8`).

### 4.5 Modules de tests

`mod tests` (`#[cfg(test)]`) présents dans : `bash`, `powershell`,
`command_safety::is_safe_command`, `command_safety::is_dangerous_command`,
`command_safety::powershell_parser` (`#[cfg(all(test, windows))]`),
`command_safety::windows_safe_commands` (`#[cfg(all(test, windows))]`), et le
bloc de tests volumineux **en tête** de `parse_command` (lignes 62-1272, placé
délibérément juste sous `parse_command` plutôt qu'en fin de fichier — cf. le
commentaire « DO NOT REVIEW THIS CODE BY HAND »).

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_shell_command (lib.rs)"]
        PC["parse_command (pub)"]
        BASH["bash (pub)"]
        PWSH["powershell (pub)"]
        SD["shell_detect (privé)"]
        REEX["pub use is_safe_command / is_dangerous_command"]
    end

    subgraph cs["command_safety (pub crate)"]
        ISC["is_safe_command (pub)"]
        IDC["is_dangerous_command (pub)"]
        PSP["powershell_parser (privé)"]
        WSC["windows_safe_commands (cfg windows)"]
        WDC["windows_dangerous_commands (cfg windows)"]
    end

    PC -->|"extract / parse bash"| BASH
    PC -->|"extract powershell"| PWSH
    PC -->|"ParsedCommand"| PROTO["coder_protocol (ParsedCommand)"]

    BASH -->|"detect_shell_type"| SD
    PWSH -->|"detect_shell_type"| SD
    PWSH -->|"AbsolutePathBuf"| ABS["coder_utils_absolute_path"]
    PWSH -->|"try_parse_powershell_ast_commands"| PSP

    ISC -->|"parse_shell_lc_plain_commands"| BASH
    ISC -->|"find_git_subcommand / lookup_key"| IDC
    IDC -->|"parse_shell_lc_plain_commands"| BASH
    ISC -.->|"cfg windows"| WSC
    IDC -.->|"cfg windows"| WDC
    WSC -->|"is_safe_git_command"| ISC
    WSC -->|"parse_with_powershell_ast"| PSP

    PSP -->|"spawn -EncodedCommand"| PS1["powershell_parser.ps1 (include_str!)"]

    REEX --> ISC
    REEX --> IDC

    BASH -.->|"tree-sitter-bash"| TS["tree-sitter"]
    PSP -.->|"serde_json / base64"| SER["serde_json + base64"]
```

## 6. Diagramme de flux (analyse d'une commande `bash -lc`)

```mermaid
flowchart TD
    A["parse_command(command: &[String])"] --> B["parse_command_impl(command)"]
    B --> C{"parse_shell_lc_commands(command) ?<br/>(extract_bash_command réussit ?)"}
    C -->|"oui"| D["try_parse_shell(script)<br/>(tree-sitter-bash)"]
    D --> E{"try_parse_word_only_commands_sequence ?<br/>(que des nœuds/opérateurs autorisés)"}
    E -->|"None (construit interdit)"| F["vec [ ParsedCommand::Unknown { cmd: script } ]"]
    E -->|"Some(commands)"| G["drop_small_formatting_commands<br/>(retire wc/head/tail/awk…)"]
    G --> H["pour chaque segment : suivre cd,<br/>summarize_main_tokens → Read/ListFiles/Search/Unknown"]
    H --> I["simplify_once en boucle<br/>(drop echo / cd / true / nl)"]
    I --> J["ré-attribution du champ cmd<br/>(script complet vs commande primaire)"]
    C -->|"non"| K{"extract_powershell_command ?"}
    K -->|"oui"| L["vec [ Unknown { cmd: script } ]"]
    K -->|"non"| M["normalize_tokens → split_on_connectors<br/>→ summarize_main_tokens → simplify_once"]
    J --> N["dédup consécutive +<br/>collapse en Unknown unique si présent"]
    F --> N
    L --> N
    M --> N
    N --> Z["Vec&lt;ParsedCommand&gt;"]
```

## 7. Diagramme de séquence (classification de sécurité PowerShell sur Windows)

```mermaid
sequenceDiagram
    participant Core as "coder-core (exec_policy)"
    participant ISC as "is_safe_command::is_known_safe_command"
    participant WSC as "windows_safe_commands"
    participant PSP as "powershell_parser (cache mutex)"
    participant Child as "Processus PowerShell (powershell_parser.ps1)"

    Core->>ISC: is_known_safe_command(["pwsh","-Command","Get-Content foo.txt"])
    ISC->>WSC: is_safe_command_windows(command)
    WSC->>WSC: parse_powershell_invocation (flags, -Command)
    WSC->>PSP: parse_with_powershell_ast(exe, script)
    PSP->>PSP: lock(PARSER_PROCESSES) ; spawn si absent
    PSP->>Child: { id, payload: base64(UTF-16LE script) } + \n
    Child->>Child: Parser::ParseInput + flatten AST argv-like
    Child-->>PSP: { id, status: "ok", commands: [["Get-Content","foo.txt"]] }
    PSP->>PSP: vérifie response.id == request.id
    PSP-->>WSC: PowershellParseOutcome::Commands(...)
    WSC->>WSC: is_safe_powershell_words(["Get-Content","foo.txt"]) → true
    WSC-->>ISC: true
    ISC-->>Core: true (auto-approuvable)
```

## 8. Points d'attention

- **Parsing conservateur, échec = refus.** Toute la philosophie est « en cas de
  doute, retourner `None` / `Unknown` / non-sûr ». Sous-shells, substitutions
  (`$(…)`, backticks), expansions (`$VAR`, `${VAR}`), redirections (`>`),
  assignations de préfixe (`FOO=bar cmd`), `&` background, et le marqueur PowerShell
  « stop-parsing » `--%` sont systématiquement rejetés. Les tests le verrouillent
  (`rejects_*` dans `bash`, `rejects_stop_parsing_*` dans le parseur PowerShell).

- **`parse_command` est *lossy* et non destiné à la revue manuelle.** Le
  commentaire en tête (`DO NOT REVIEW THIS CODE BY HAND`) et le placement
  inhabituel des tests *au-dessus* de l'implémentation sont intentionnels :
  itérer en ajoutant des tests, pas en relisant le `match` géant
  (`summarize_main_tokens`). Le résultat alimente l'IHM (résumé d'action), pas
  l'exécution.

- **Processus PowerShell long-lived (Windows uniquement).** `powershell_parser`
  garde **un processus par exécutable** dans un `HashMap` derrière un `Mutex`
  (`LazyLock`), pour amortir le coût de démarrage de PowerShell sur des contrôles
  répétés. Le protocole est une ligne JSON par requête/réponse, avec un `id`
  monotone pour détecter une désynchronisation de stdout ; en cas d'EOF ou de
  stdio cassée, le processus est jeté et **relancé une fois** avant abandon.
  `powershell.exe` (5.x) et `pwsh.exe` (Core 6+) ont des surfaces de langage
  différentes : chacun garde son propre processus et son flux de requêtes.

- **Encodage du script PowerShell.** Le script est transmis en **UTF-16LE →
  base64** (`encode_powershell_base64`), aussi bien pour le `-EncodedCommand`
  lançant le parseur que pour le `payload` de chaque requête, afin d'éviter tout
  problème d'encodage console.

- **Double définition de `is_valid_sed_n_arg`.** La fonction existe en deux
  exemplaires privés quasi identiques (`parse_command` et `is_safe_command`),
  chacun local à son module. Ce n'est pas une réexport : duplication assumée
  (modules indépendants, pas de dépendance croisée souhaitée).

- **Le code Windows est compilé sous `#[cfg(windows)]`.** Sur les plateformes
  non-Windows, `is_safe_powershell_words` / `is_dangerous_powershell_words`
  renvoient `false` (le `command` est explicitement consommé via `let _ =`), et
  `windows_safe_commands` / `windows_dangerous_commands` ne sont pas compilés.
  Sur Linux, `numfmt` et `tac` sont ajoutés à la safelist (`cfg!(target_os =
  "linux")`).

- **Alias `zsh` → `bash`.** `is_known_safe_command` remplace tout token `zsh`
  par `bash` avant analyse, pour réutiliser le même chemin de parsing
  (les deux shells partagent la grammaire argv-only acceptée par tree-sitter).

- **`expect` toléré une fois.** `try_parse_shell` charge la grammaire bash avec
  `expect("load bash grammar")` sous `#[expect(clippy::expect_used)]` :
  l'échec ne peut survenir que si la version du crate de grammaire est
  incompatible (erreur de build, pas d'exécution).

- **Détection d'URL best-effort.** `looks_like_url` (Windows) nettoie la
  ponctuation PowerShell autour d'une URL inline via regex puis valide le schéma
  avec `url::Url::parse` (seuls `http`/`https` comptent). C'est une heuristique
  destinée à repérer les lancements GUI (`Start-Process https://…`,
  `cmd /c start <url>`), pas une validation d'URL stricte.

- **`ParsedCommand` vient de `coder-protocol`.** Le type de retour central
  n'est pas défini ici : toute évolution de ses variantes
  (`Read`/`ListFiles`/`Search`/`Unknown`) se fait dans `coder-protocol`, et cette
  crate ne fait qu'en produire des valeurs.
