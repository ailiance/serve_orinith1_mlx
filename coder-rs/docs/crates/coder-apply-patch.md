# coder-apply-patch

> Implémente le format de patch propriétaire `apply_patch` : parsing, validation
> sémantique, application aux fichiers via un système de fichiers abstrait, et
> parsing incrémental (streaming) de patch en cours de génération par un LLM.

| | |
|---|---|
| **Couche** | 1 |
| **Type** | lib + bin (`apply_patch`) |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-apply-patch` est la crate responsable de tout ce qui touche au format
`apply_patch` utilisé par le modèle pour décrire des modifications de fichiers.
Elle couvre quatre surfaces distinctes :

1. **Parsing** (`parser.rs`) — transformer une chaîne texte en liste de `Hunk`
   structurés (Add / Delete / Update), avec deux modes : strict et *lenient*
   (heredoc GPT-4.1).
2. **Application** (`lib.rs`) — appliquer les hunks à un système de fichiers
   abstrait (`ExecutorFileSystem`), gérer les répertoires parents manquants, le
   renommage, et produire un `AppliedPatchDelta` traçant chaque mutation.
3. **Vérification d'invocation** (`invocation.rs`) — détecter si un `argv`
   correspond à un appel `apply_patch` (appel direct ou heredoc shell), extraire
   le corps via Tree-sitter Bash, puis vérifier la cohérence sémantique du patch
   contre le FS avant de renvoyer un `ApplyPatchAction` (changements projetés +
   diff unifié).
4. **Parsing streaming** (`streaming_parser.rs`) — `StreamingPatchParser` permet
   d'alimenter le texte du patch caractère par caractère (ou par deltas) pendant
   qu'un LLM le génère, et expose les hunks complets au fur et à mesure.

**Ce que la crate ne fait pas** : elle n'exécute pas de code shell, ne gère pas
les permissions de fichiers, et ne fait aucune décision d'autorisation — c'est la
responsabilité des couches appelantes (`coder-core`, `coder-exec`).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) :
  - `coder-exec-server` — abstraction `ExecutorFileSystem` / `FileSystemSandboxContext` / `LOCAL_FS`
  - `coder-utils-absolute-path` — newtype `AbsolutePathBuf` et `resolve_path_against_base`
- **Dépendances externes notables** :
  - `anyhow` — propagation d'erreurs contextualisées dans les chemins d'application
  - `thiserror` — dérivation de `Error` pour `ApplyPatchError`, `IoError`, `ApplyPatchFailure`, `ParseError`
  - `similar` — génération de diffs unifiés (`TextDiff::from_lines`) pour `unified_diff_from_chunks`
  - `tree-sitter` + `tree-sitter-bash` — parsing AST de scripts Bash pour extraire les heredocs
  - `tokio` (features `macros`, `rt`) — runtime async pour les opérations FS
- **Crates dépendantes** (qui l'utilisent) :
  - `coder-arg0`, `coder-core`, `coder-exec`

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade publique : déclare les modules, exporte l'API, implémente `apply_patch`, `apply_hunks`, `apply_hunks_to_files`, `derive_new_contents_from_chunks`, `compute_replacements`, `apply_replacements`, `unified_diff_from_chunks`, `print_summary`. Héberge tous les types d'erreur et de résultat (`ApplyPatchError`, `IoError`, `ApplyPatchArgs`, `ApplyPatchAction`, `AppliedPatchDelta`, `AppliedPatchChange`, `ApplyPatchFailure`, etc.). |
| `parser` | privé (`mod parser`) | Grammaire Lark formalisée en commentaire ; parse un texte de patch en `Vec<Hunk>`. Expose les constantes de marqueurs. |
| `invocation` | privé (`mod invocation`) | Détection d'invocation `apply_patch` dans un `argv`, extraction de heredoc via Tree-sitter, vérification sémantique FS. |
| `seek_sequence` | privé (`mod seek_sequence`) | Algorithme de recherche de séquence de lignes avec 4 niveaux de tolérance (exact → rstrip → trim → normalisation Unicode). |
| `streaming_parser` | privé (`mod streaming_parser`) | Machine à états qui consomme le texte du patch au fil des deltas streaming. |
| `standalone_executable` | privé (`mod standalone_executable`) | Logique du binaire `apply_patch` : lecture depuis `argv[1]` ou stdin, initialisation du runtime Tokio, exit codes. |
| `main.rs` | binaire | Point d'entrée : délègue à `coder_apply_patch::main()`. |
| `tests/` | test (intégration) | Suite de tests avec fixtures de scénarios (23 scénarios), tests CLI et tests de l'outil (`tool.rs`). |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum ApplyPatchError` | **pub** | racine | Erreur principale : `ParseError(ParseError)`, `IoError(IoError)`, `ComputeReplacements(String)`, `ImplicitInvocation`. Implémente `Error + PartialEq`. |
| `struct IoError` | **pub** | racine | Erreur I/O contextualisée (`context: String`, `source: std::io::Error`). `PartialEq` compare les messages textuels. |
| `struct ApplyPatchArgs` | **pub** | racine | Résultat du parsing : `patch: String`, `hunks: Vec<Hunk>`, `workdir: Option<String>`, `environment_id: Option<String>`. |
| `enum ApplyPatchFileChange` | **pub** | racine | Changement projeté (avant application) : `Add { content }`, `Delete { content }`, `Update { unified_diff, move_path, new_content }`. |
| `enum MaybeApplyPatchVerified` | **pub** | racine | Résultat de `maybe_parse_apply_patch_verified` : `Body(ApplyPatchAction)`, `ShellParseError(ExtractHeredocError)`, `CorrectnessError(ApplyPatchError)`, `NotApplyPatch`. |
| `struct ApplyPatchAction` | **pub** | racine | Changements vérifiés prêts à afficher/confirmer : `changes: HashMap<PathBuf, ApplyPatchFileChange>` (privé), `patch: String`, `cwd: AbsolutePathBuf`. |
| `impl ApplyPatchAction` | **pub** | racine | Méthodes : `is_empty`, `changes`, `new_add_for_test`. |
| `struct AppliedPatchDelta` | **pub** | racine | Mutations effectivement commitées : `changes: Vec<AppliedPatchChange>` (privé), `exact: bool`. |
| `impl AppliedPatchDelta` | **pub** | racine | Méthodes : `changes`, `is_empty`, `is_exact`, `append`; constructeurs privés `new`, `empty`. Implémente `Default`. |
| `struct AppliedPatchChange` | **pub** | racine | Un changement commité : `path: PathBuf`, `change: AppliedPatchFileChange`. |
| `enum AppliedPatchFileChange` | **pub** | racine | Changement effectif : `Add { content, overwritten_content }`, `Delete { content }`, `Update { move_path, old_content, overwritten_move_content, new_content }`. |
| `struct ApplyPatchFailure` | **pub** | racine | Échec d'application avec delta partiel : `error: ApplyPatchError`, `delta: AppliedPatchDelta`. Implémente `Error`. |
| `impl ApplyPatchFailure` | **pub** | racine | Méthodes : `delta`, `into_parts`; constructeurs privés `new`, `without_delta`. |
| `struct AffectedPaths` | **pub** | racine | Chemins affectés regroupés : `added: Vec<PathBuf>`, `modified: Vec<PathBuf>`, `deleted: Vec<PathBuf>`. |
| `struct ApplyPatchFileUpdate` | **pub** | racine | Résultat intermédiaire pour `unified_diff_from_chunks` : `unified_diff: String`, `original_content: String`, `content: String`. Implémente `Debug + Eq + PartialEq`. |
| `struct AppliedPatch` | privé | racine | Contenus avant/après : `original_contents: String`, `new_contents: String`. |
| `enum ParseError` | **pub** | `parser` | Erreur de parsing : `InvalidPatchError(String)`, `InvalidHunkError { message, line_number }`. Implémente `Error + PartialEq + Clone`. |
| `enum Hunk` | **pub** | `parser` | Un hunk parsé : `AddFile { path, contents }`, `DeleteFile { path }`, `UpdateFile { path, move_path, chunks }`. Implémente `PartialEq + Clone`. |
| `impl Hunk` | **pub** | `parser` | Méthodes : `resolve_path(&AbsolutePathBuf) -> AbsolutePathBuf`, `path() -> &Path`. |
| `struct UpdateFileChunk` | **pub** | `parser` | Un chunk d'un hunk Update : `change_context: Option<String>`, `old_lines: Vec<String>`, `new_lines: Vec<String>`, `is_end_of_file: bool`. Implémente `PartialEq + Clone`. |
| `enum ParseMode` | privé | `parser` | `Strict` / `Lenient` (heredoc GPT-4.1). |
| `enum ApplyPatchShell` | privé | `invocation` | Shell détecté : `Unix`, `PowerShell`, `Cmd`. |
| `enum MaybeApplyPatch` | **pub** | `invocation` | Résultat intermédiaire (avant vérification FS) : `Body(ApplyPatchArgs)`, `ShellParseError(ExtractHeredocError)`, `PatchParseError(ParseError)`, `NotApplyPatch`. |
| `enum ExtractHeredocError` | **pub** | `invocation` | Erreur d'extraction heredoc : `CommandDidNotStartWithApplyPatch`, `FailedToLoadBashGrammar(LanguageError)`, `HeredocNotUtf8(Utf8Error)`, `FailedToParsePatchIntoAst`, `FailedToFindHeredocBody`. |
| `struct StreamingPatchParser` | **pub** | `streaming_parser` | Parseur incrémental : `line_buffer: String`, `state: StreamingParserState`, `line_number: usize`. Implémente `Default + Clone`. |
| `struct StreamingParserState` | privé | `streaming_parser` | État interne : `mode: StreamingParserMode`, `hunks: Vec<Hunk>`. Implémente `Default + Clone`. |
| `enum StreamingParserMode` | privé | `streaming_parser` | Machine à états : `NotStarted`, `StartedPatch`, `AddFile`, `DeleteFile`, `UpdateFile { hunk_line_number }`, `EndedPatch`. Implémente `Default + Copy + Clone`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `async fn apply_patch(patch, cwd, stdout, stderr, fs, sandbox) -> Result<AppliedPatchDelta, ApplyPatchFailure>` | **pub** | racine | Parse le patch texte puis délègue à `apply_hunks`. Formate les erreurs de parsing sur stderr. |
| `async fn apply_hunks(hunks, cwd, stdout, stderr, fs, sandbox) -> Result<AppliedPatchDelta, ApplyPatchFailure>` | **pub** | racine | Applique une tranche de hunks déjà parsés, affiche le résumé sur stdout ou l'erreur sur stderr. |
| `async fn apply_hunks_to_files(hunks, cwd, fs, sandbox, delta) -> anyhow::Result<AffectedPaths>` | privé | racine | Itère sur les hunks, dispatche Add/Delete/Update, accumule le delta. Macro interne `try_write!` marque `delta.exact = false` si une écriture échoue. |
| `async fn ensure_not_directory(path, fs, sandbox) -> io::Result<()>` | privé | racine | Vérifie que le chemin n'est pas un répertoire avant suppression/déplacement. |
| `async fn remove_failure_was_side_effect_free(path, expected_content, fs, sandbox) -> bool` | privé | racine | Vérifie qu'un `remove` raté n'a pas altéré le fichier (contenu identique à l'attendu). |
| `async fn read_optional_file_text_for_delta(path, fs, sandbox, exact) -> Option<String>` | privé | racine | Lit le contenu d'un fichier optionnel (pour capturer `overwritten_content`), met `exact = false` si erreur inattendue. |
| `async fn note_existing_path_delta_support(path, fs, sandbox, exact)` | privé | racine | Marque `exact = false` si le chemin existe mais n'est pas un fichier régulier (symlink, répertoire, etc.). |
| `async fn write_file_with_missing_parent_retry(fs, path_abs, contents, sandbox) -> anyhow::Result<()>` | privé | racine | Écrit un fichier ; si `NotFound`, crée les répertoires parents récursivement et réessaie. |
| `async fn derive_new_contents_from_chunks(path_abs, chunks, fs, sandbox) -> Result<AppliedPatch, ApplyPatchError>` | privé | racine | Lit le fichier original, appelle `compute_replacements` puis `apply_replacements`, assure une newline finale. |
| `fn compute_replacements(original_lines, path, chunks) -> Result<Vec<(usize, usize, Vec<String>)>, ApplyPatchError>` | privé | racine | Localise chaque chunk dans le fichier via `seek_sequence`, gère le cas EOF, retourne les triplets `(start, old_len, new_lines)` triés. |
| `fn apply_replacements(lines, replacements) -> Vec<String>` | privé | racine | Applique les remplacements en ordre décroissant d'index pour préserver la cohérence des positions. |
| `pub async fn unified_diff_from_chunks(path_abs, chunks, fs, sandbox) -> Result<ApplyPatchFileUpdate, ApplyPatchError>` | **pub** | racine | Wrapper de `unified_diff_from_chunks_with_context` avec `context = 1`. |
| `pub async fn unified_diff_from_chunks_with_context(path_abs, chunks, context, fs, sandbox) -> Result<ApplyPatchFileUpdate, ApplyPatchError>` | **pub** | racine | Calcule le contenu résultant puis génère un diff unifié via `similar::TextDiff`. |
| `pub fn print_summary(affected, out) -> io::Result<()>` | **pub** | racine | Écrit `"Success. Updated the following files:"` suivi des lignes `A/M/D <path>`. |
| `pub fn parse_patch(patch) -> Result<ApplyPatchArgs, ParseError>` | **pub** | `parser` | Entrée publique du parser ; sélectionne le mode (`PARSE_IN_STRICT_MODE = false` → Lenient). |
| `fn parse_patch_text(patch, mode) -> Result<ApplyPatchArgs, ParseError>` | privé | `parser` | Découpe le texte, délègue à `check_patch_boundaries_*`, parse l'`environment_id`, puis itère sur `parse_one_hunk`. |
| `fn parse_environment_id_preamble<'a>(hunk_lines) -> Result<(Option<String>, &[&str], usize), ParseError>` | privé | `parser` | Extrait la ligne optionnelle `*** Environment ID: <id>`. |
| `fn check_patch_boundaries_strict<'a>(lines) -> Result<(&[&str], &[&str]), ParseError>` | privé | `parser` | Vérifie que le premier/dernier trimmed est `BEGIN_PATCH_MARKER` / `END_PATCH_MARKER`. |
| `fn check_patch_boundaries_lenient<'a>(lines) -> Result<(&[&str], &[&str]), ParseError>` | privé | `parser` | Essaie strict d'abord, puis détecte un heredoc `<<EOF` / `<<'EOF'` / `<<"EOF"` wrapper. |
| `fn check_start_and_end_lines_strict(first, last) -> Result<(), ParseError>` | privé | `parser` | Validation des bornes après trim. |
| `fn parse_one_hunk(lines, line_number) -> Result<(Hunk, usize), ParseError>` | privé | `parser` | Identifie le type de hunk via préfixe de la première ligne, délègue à `parse_update_file_chunk` pour les UpdateFile. |
| `fn parse_update_file_chunk(lines, line_number, allow_missing_context) -> Result<(UpdateFileChunk, usize), ParseError>` | privé | `parser` | Parse le header `@@`, puis les lignes ` ` / `+` / `-` / `*** End of File`. |
| `fn classify_shell_name(shell) -> Option<String>` | privé | `invocation` | Extrait le `file_stem` du chemin shell en minuscules. |
| `fn classify_shell(shell, flag) -> Option<ApplyPatchShell>` | privé | `invocation` | Mappe `(nom_shell, flag)` à `ApplyPatchShell` (bash/zsh/sh + `-lc`/`-c`, pwsh/powershell + `-Command`, cmd + `/c`). |
| `fn can_skip_flag(shell, flag) -> bool` | privé | `invocation` | Vrai si le flag est `-NoProfile` sur PowerShell/pwsh (ignorable). |
| `fn parse_shell_script(argv) -> Option<(ApplyPatchShell, &str)>` | privé | `invocation` | Reconnaît `[shell, flag, script]` ou `[shell, skip_flag, flag, script]`. |
| `fn extract_apply_patch_from_shell(shell, script) -> Result<(String, Option<String>), ExtractHeredocError>` | privé | `invocation` | Délègue toujours à `extract_apply_patch_from_bash`. |
| `pub fn maybe_parse_apply_patch(argv) -> MaybeApplyPatch` | **pub** | `invocation` | Détecte appel direct `apply_patch <body>` ou appel shell, renvoie `Body/PatchParseError/ShellParseError/NotApplyPatch`. |
| `pub async fn maybe_parse_apply_patch_verified(argv, cwd, fs, sandbox) -> MaybeApplyPatchVerified` | **pub** | `invocation` | Détecte les cas d'invocation implicite (patch brut passé directement), puis délègue à `maybe_parse_apply_patch` + `verify_apply_patch_args`. |
| `pub async fn verify_apply_patch_args(args, cwd, fs, sandbox) -> MaybeApplyPatchVerified` | **pub** | `invocation` | Pour chaque hunk, lit le contenu actuel du FS et calcule le diff projeté ; renvoie un `ApplyPatchAction`. |
| `fn extract_apply_patch_from_bash(src) -> Result<(String, Option<String>), ExtractHeredocError>` | privé | `invocation` | Compile la query Tree-sitter Bash (via `LazyLock`), parse le script, extrait le corps heredoc et le chemin `cd`. |
| `pub(crate) fn seek_sequence(lines, pattern, start, eof) -> Option<usize>` | **pub(crate)** | `seek_sequence` | Recherche de séquence avec 4 niveaux : exact, rstrip, trim bilatéral, normalisation Unicode. EOF-aware. |
| `fn normalise(s: &str) -> String` | privé (inline fn) | `seek_sequence` | Normalise les tirets, guillemets typographiques et espaces insécables vers leurs équivalents ASCII. |
| `pub fn push_delta(&mut self, delta: &str) -> Result<Vec<Hunk>, ParseError>` | **pub** | `streaming_parser` | Intègre un delta textuel, traite chaque ligne complète (délimitée par `\n`), retourne l'état courant des hunks. Gère `\r\n`. |
| `pub fn finish(&mut self) -> Result<Vec<Hunk>, ParseError>` | **pub** | `streaming_parser` | Traite l'éventuelle ligne finale sans `\n`, vérifie que l'état terminal est `EndedPatch`. |
| `fn process_line(&mut self, line: &str) -> Result<(), ParseError>` | privé | `streaming_parser` | Machine à états : dispatche selon `StreamingParserMode`. |
| `fn is_environment_id_preamble_line(&self, line: &str) -> bool` | privé | `streaming_parser` | Vérifie si la ligne est un `*** Environment ID: ...`. |
| `fn ensure_update_hunk_is_not_empty(&self, line: &str) -> Result<(), ParseError>` | privé | `streaming_parser` | Vérifie qu'un hunk UpdateFile n'est pas vide avant transition vers un nouveau hunk ou `*** End Patch`. |
| `fn handle_hunk_headers_and_end_patch(&mut self, trimmed: &str) -> Result<bool, ParseError>` | privé | `streaming_parser` | Traite les marqueurs `*** End Patch`, `*** Add File`, `*** Delete File`, `*** Update File` ; retourne `true` si consommé. |
| `pub fn main() -> !` | **pub** | `standalone_executable` | Point d'entrée du binaire ; appelle `run_main()` et `process::exit`. |
| `pub fn run_main() -> i32` | **pub** | `standalone_executable` | Lit le patch depuis `argv[1]` ou stdin, construit un runtime Tokio `current_thread`, appelle `apply_patch`. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `AILIANCE_CODER_CORE_APPLY_PATCH_ARG1` | **pub** `const &str` | racine | `"--coder-run-as-apply-patch"` — flag spécial `argv[1]` pour auto-invocation du binaire Coder. |
| `BEGIN_PATCH_MARKER` | **pub(crate)** `const &str` | `parser` | `"*** Begin Patch"` |
| `ENVIRONMENT_ID_MARKER` | **pub(crate)** `const &str` | `parser` | `"*** Environment ID: "` |
| `END_PATCH_MARKER` | **pub(crate)** `const &str` | `parser` | `"*** End Patch"` |
| `ADD_FILE_MARKER` | **pub(crate)** `const &str` | `parser` | `"*** Add File: "` |
| `DELETE_FILE_MARKER` | **pub(crate)** `const &str` | `parser` | `"*** Delete File: "` |
| `UPDATE_FILE_MARKER` | **pub(crate)** `const &str` | `parser` | `"*** Update File: "` |
| `MOVE_TO_MARKER` | **pub(crate)** `const &str` | `parser` | `"*** Move to: "` |
| `EOF_MARKER` | **pub(crate)** `const &str` | `parser` | `"*** End of File"` |
| `CHANGE_CONTEXT_MARKER` | **pub(crate)** `const &str` | `parser` | `"@@ "` |
| `EMPTY_CHANGE_CONTEXT_MARKER` | **pub(crate)** `const &str` | `parser` | `"@@"` |
| `PARSE_IN_STRICT_MODE` | privé `const bool` | `parser` | `false` — le mode lenient est activé universellement (voir commentaire GPT-4.1). |
| `APPLY_PATCH_COMMANDS` | privé `const [&str; 2]` | `invocation` | `["apply_patch", "applypatch"]` — noms de commandes reconnus. |
| `APPLY_PATCH_QUERY` | privé `static LazyLock<Query>` | `invocation` | Query Tree-sitter Bash compilée une fois pour reconnaître les formes `apply_patch <<'EOF'` et `cd <path> && apply_patch <<'EOF'`. |
| `ENVIRONMENT_ID_MARKER` | privé `const &str` | `streaming_parser` | `"*** Environment ID: "` (copie locale). |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `Hunk` | `parser::Hunk` |
| `ParseError` | `parser::ParseError` |
| `UpdateFileChunk` | `parser::UpdateFileChunk` |
| `parse_patch` | `parser::parse_patch` |
| `StreamingPatchParser` | `streaming_parser::StreamingPatchParser` |
| `maybe_parse_apply_patch_verified` | `invocation::maybe_parse_apply_patch_verified` |
| `verify_apply_patch_args` | `invocation::verify_apply_patch_args` |
| `main` | `standalone_executable::main` |

> `maybe_parse_apply_patch` est **pub** dans `invocation.rs` (marqué `// TODO: make private once we remove tests in lib.rs`) mais non réexporté depuis la racine.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_apply_patch (lib.rs)"]
        ROOT["Façade publique\napply_patch / apply_hunks\nunified_diff_from_chunks\nprint_summary\nTypes: ApplyPatchError, ApplyPatchArgs\nApplyPatchAction, AppliedPatchDelta\nApplyPatchFailure, AffectedPaths"]
        REEXPORT["pub use"]
    end

    subgraph modparser["mod parser (privé)"]
        PARSE["parse_patch\nparse_patch_text\nparse_one_hunk\nparse_update_file_chunk"]
        TYPES_P["Hunk, UpdateFileChunk\nParseError\nMarqueurs (const)"]
        PARSE --> TYPES_P
    end

    subgraph modinv["mod invocation (privé)"]
        MPA["maybe_parse_apply_patch\nmaybe_parse_apply_patch_verified\nverify_apply_patch_args"]
        BASH["extract_apply_patch_from_bash\ntree-sitter query (LazyLock)"]
        SHELL["classify_shell\nparse_shell_script"]
        MPA --> SHELL
        MPA --> BASH
        MPA --> PARSE
    end

    subgraph modseek["mod seek_sequence (privé)"]
        SEEK["seek_sequence\nnormalise"]
    end

    subgraph modstream["mod streaming_parser (privé)"]
        STREAM["StreamingPatchParser\npush_delta / finish\nprocess_line"]
        STMODE["StreamingParserMode\nStreamingParserState"]
        STREAM --> STMODE
    end

    subgraph modsa["mod standalone_executable (privé)"]
        SA["main / run_main"]
    end

    ROOT --> PARSE
    ROOT --> SEEK
    REEXPORT --> TYPES_P
    REEXPORT --> STREAM
    REEXPORT --> MPA
    REEXPORT --> SA

    ROOT -.->|dépend de| EFS["coder-exec-server\nExecutorFileSystem / LOCAL_FS"]
    ROOT -.->|dépend de| ABS["coder-utils-absolute-path\nAbsolutePathBuf"]
    ROOT -.->|dépend de| SIM["similar\nTextDiff"]
    BASH -.->|dépend de| TS["tree-sitter + tree-sitter-bash"]
```

## 6. Diagramme de flux (application d'un patch texte)

```mermaid
flowchart TD
    A["apply_patch(patch, cwd, stdout, stderr, fs, sandbox)"]
    A --> B["parse_patch(patch)"]
    B --> C{"Erreur ?"}
    C -->|oui| D["writeln!(stderr, ...) puis retourne Err(ApplyPatchFailure)"]
    C -->|non| E["apply_hunks(hunks, ...)"]
    E --> F["apply_hunks_to_files(hunks, ..., delta)"]
    F --> G{"Pour chaque Hunk"}
    G --> H{"Type de hunk"}
    H -->|"AddFile"| I["write_file_with_missing_parent_retry"]
    H -->|"DeleteFile"| J["ensure_not_directory\nfs.remove(...)"]
    H -->|"UpdateFile"| K["derive_new_contents_from_chunks\n→ compute_replacements (seek_sequence)\n→ apply_replacements"]
    K --> L{"move_path ?"}
    L -->|oui| M["write_file dest\nfs.remove source"]
    L -->|non| N["fs.write_file(path, new_contents)"]
    I --> O["delta.changes.push(Add {...})"]
    J --> P["delta.changes.push(Delete {...})"]
    M --> Q["delta.changes[i] = Update { move_path, ... }"]
    N --> Q
    O & P & Q --> G
    G -->|"fin des hunks"| R{"Succès ?"}
    R -->|oui| S["print_summary → stdout\nretourne Ok(delta)"]
    R -->|non| T["writeln!(stderr, erreur)\nretourne Err(ApplyPatchFailure { error, delta })"]
```

## 7. Diagramme de séquence (détection et vérification d'invocation)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (coder-core)"
    participant API as "maybe_parse_apply_patch_verified"
    participant MPA as "maybe_parse_apply_patch"
    participant TS as "extract_apply_patch_from_bash (Tree-sitter)"
    participant Parser as "parse_patch"
    participant FS as "ExecutorFileSystem"
    participant VFY as "verify_apply_patch_args"

    Caller->>API: argv, cwd, fs, sandbox
    API->>API: détecte patch implicite (argv.len==1 et parse_patch OK)
    alt patch implicite détecté
        API-->>Caller: CorrectnessError(ImplicitInvocation)
    end
    API->>MPA: maybe_parse_apply_patch(argv)
    alt argv = ["apply_patch", body]
        MPA->>Parser: parse_patch(body)
        Parser-->>MPA: Ok(ApplyPatchArgs)
        MPA-->>API: Body(args)
    else argv = ["bash", "-lc", script]
        MPA->>TS: extract_apply_patch_from_bash(script)
        TS-->>MPA: Ok(heredoc_body, cd_path)
        MPA->>Parser: parse_patch(heredoc_body)
        Parser-->>MPA: Ok(ApplyPatchArgs)
        MPA-->>API: Body(args)
    else non reconnu
        MPA-->>API: NotApplyPatch
    end
    API->>VFY: verify_apply_patch_args(args, cwd, fs, sandbox)
    loop pour chaque hunk
        VFY->>FS: read_file_text / unified_diff_from_chunks
        FS-->>VFY: contenu / diff
    end
    VFY-->>API: MaybeApplyPatchVerified::Body(ApplyPatchAction)
    API-->>Caller: Body(ApplyPatchAction)
```

## 8. Points d'attention

### Mode Lenient toujours activé

`PARSE_IN_STRICT_MODE = false` est une constante **globale** : tout appel à
`parse_patch` utilise le mode lenient. Le commentaire explique que GPT-4.1 génère
des heredocs littéraux (`<<'EOF'...`) dans le `command` array du `local_shell`
tool call, ce qui force l'interprétation côté client. Il est impossible de
restreindre ce mode par modèle sans changer l'API de `parse_patch`.

### Sémantique de `AppliedPatchDelta.exact`

Le flag `exact` passe à `false` dans plusieurs cas non-fatals :
- Symlinks ou répertoires à la place d'un fichier régulier.
- Fichiers dont le contenu n'est pas lisible en UTF-8 (binaires).
- Échec partiel d'une écriture (macro `try_write!` : on présuppose que l'écriture
  a pu tronquer avant l'erreur).

Les consommateurs (`coder-core`, `coder-exec`) doivent vérifier `is_exact()` pour
décider s'ils peuvent utiliser le delta pour un rollback fiable.

### Pas d'atomicité

L'application est **non-atomique** : les hunks sont appliqués un par un. Un échec
à mi-chemin laisse le filesystem dans un état partiellement modifié. Le scénario
`015_failure_after_partial_success_leaves_changes` documente et teste ce
comportement explicitement. Les appelants qui veulent de l'atomicité doivent
opérer dans un dossier temporaire ou implémenter eux-mêmes un rollback.

### Query Tree-sitter et `#[expect(clippy::expect_used)]`

La `LazyLock<Query>` dans `extract_apply_patch_from_bash` appelle `.expect()` sur
la compilation de la query. C'est un `expect` sur une **constante de build** :
si la query est invalide, c'est un bug de développement (le compilateur Tree-sitter
échouerait à la première exécution des tests). L'usage de `#[expect(clippy::expect_used)]`
est donc justifié ici.

### `#[expect(clippy::expect_used)]` dans `new_add_for_test`

La méthode `ApplyPatchAction::new_add_for_test` est documentée comme réservée aux
tests. Elle utilise `.expect()` sur `path.file_name()` et `path.parent()`. Ces
panics seraient des erreurs de test, jamais du code de production.

### Trailing newline normalisée

`derive_new_contents_from_chunks` ajoute toujours une ligne vide en fin de
`new_lines` si absente, puis rejoint avec `"\n"`. Cela garantit un `\n` final
systématique — même si le fichier source n'en avait pas (scénario 014). Ce
comportement est intentionnel et testé.

### `compute_replacements` : retry sans la ligne vide terminale

Lorsque `old_lines` se termine par une chaîne vide (représentant la newline
finale du fichier), un premier `seek_sequence` peut échouer car
`original_lines` est produit en strippant le dernier élément vide du `split('\n')`.
Un second essai retire le dernier élément vide du pattern *et* de `new_slice`
avant de réessayer. Ce deux-essais est un choix de robustesse non documenté en
dehors du commentaire inline.

### apply_replacements en ordre décroissant

Les remplacements sont triés croissant par `(start_index)` dans
`compute_replacements`, puis appliqués en **décroissant** dans
`apply_replacements` pour éviter le décalage d'index. C'est une invariante
implicite entre les deux fonctions — briser l'ordre d'appel reviendrait à
corrompre silencieusement le contenu.

### Tolérance Unicode dans `seek_sequence`

Le quatrième niveau de recherche normalise un jeu large de caractères
typographiques (tirets, guillemets, espaces insécables) vers ASCII. Ce
comportement miroir celui de `git apply` et est déclenché automatiquement sans
paramètre. Le test `test_update_line_with_unicode_dash` (EN DASH + NON-BREAKING
HYPHEN) documente le cas d'usage principal : diffs générés avec ASCII
appliqués à du code source contenant de la ponctuation typographique.

### Marqueurs exposés `pub(crate)` depuis `parser`

Les constantes de marqueurs (`BEGIN_PATCH_MARKER`, etc.) sont `pub(crate)` pour
être accessibles depuis `streaming_parser` et `invocation`. Cela crée un
couplage structurel entre ces modules — toute renommage d'un marqueur impacte
tous les modules de la crate.
