# coder-utils-stream-parser

> Parseurs incrémentaux pour texte streamé : extraction de tags inline cachés
> (citations, blocs de plan), décodage UTF-8 par morceaux, et trait générique
> `StreamTextParser` permettant de composer ces parseurs en pipeline.

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-stream-parser` fournit des blocs de construction pour analyser
incrémentalement du texte produit par un modèle de langage qui arrive en flux
de petits morceaux (`&str` ou `&[u8]`). Les problèmes résolus :

- **Tags HTML-like fragmentés** : un tag `<oai-mem-citation>` peut être coupé en
  deux par la frontière de chunk (`"<oai-mem-"` + `"citation>"`). Les parseurs
  maintiennent un état interne et ne livrent le texte visible qu'une fois la
  décision prise.
- **Extraction de payloads cachés** : le texte à l'intérieur des tags est renvoyé
  séparément (`extracted`) tandis que les tags et leur contenu sont retirés du
  texte visible.
- **Tags de bloc sur ligne entière** (`<proposed_plan>`) : le parseur tamponn
  chaque ligne jusqu'à décider si elle est un tag ou du texte ordinaire.
- **Code points UTF-8 fractionnés** : `Utf8StreamParser<P>` enveloppe n'importe
  quel `StreamTextParser` et accepte des `&[u8]` bruts, tamponnant les octets
  d'un code point incomplet jusqu'au prochain chunk.
- **Pipeline combiné** : `AssistantTextStreamParser` chaîne la dépilation des
  citations et le parsing des blocs de plan en un seul passage.

**Frontières** : aucune I/O (ni fichier ni réseau) ; aucune dépendance sur
d'autres crates du workspace ; pas de `unsafe`.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - aucune dépendance de production (`[dependencies]` vide).
  - `pretty_assertions` (dev) — assertions de test lisibles.
- **Crates dépendantes** (qui l'utilisent) : `coder-core`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade : déclare les modules privés et réexporte l'API publique à plat. |
| `stream_text` | privé | Définit le trait `StreamTextParser` et le type générique `StreamTextChunk<T>`. |
| `inline_hidden_tag` | privé | Moteur générique de parsing de tags inline : `InlineHiddenTagParser<T>`, `InlineTagSpec<T>`, `ExtractedInlineTag<T>`. |
| `citation` | privé | Wrapper spécialisé pour `<oai-mem-citation>` : `CitationStreamParser` et `strip_citations`. |
| `tagged_line_parser` | privé (crate) | Moteur de parsing de tags de bloc sur ligne entière : `TaggedLineParser<T>`, `TagSpec<T>`, `TaggedLineSegment<T>`. |
| `proposed_plan` | privé | Wrapper sur `TaggedLineParser` pour `<proposed_plan>` : `ProposedPlanParser`, `ProposedPlanSegment`, helpers. |
| `assistant_text` | privé | Pipeline combiné citations + plan : `AssistantTextStreamParser`, `AssistantTextChunk`. |
| `utf8_stream` | privé | Adaptateur `&[u8]` → `&str` avec gestion des code points fractionnés : `Utf8StreamParser<P>`, `Utf8StreamParserError`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `trait StreamTextParser` | **pub** | `stream_text` | Interface des parseurs incrémentaux : `push_str` + `finish`, type associé `Extracted`. |
| `struct StreamTextChunk<T>` | **pub** | `stream_text` | Résultat d'un appel `push_str` ou `finish` : `visible_text: String` + `extracted: Vec<T>`. |
| `impl<T> Default for StreamTextChunk<T>` | **pub** | `stream_text` | Crée un chunk vide. |
| `impl<T> StreamTextChunk<T>` | **pub** | `stream_text` | Méthode `is_empty`. |
| `struct InlineHiddenTagParser<T>` | **pub** | `inline_hidden_tag` | Parseur générique de tags inline cachés pour un jeu de specs fourni à la construction. |
| `struct InlineTagSpec<T>` | **pub** | `inline_hidden_tag` | Spécification d'un tag : `tag: T`, `open: &'static str`, `close: &'static str`. |
| `struct ExtractedInlineTag<T>` | **pub** | `inline_hidden_tag` | Tag extrait : `tag: T`, `content: String`. |
| `struct ActiveTag<T>` | privé | `inline_hidden_tag` | État interne d'un tag ouvert en cours : fermeture attendue et contenu accumulé. |
| `struct CitationStreamParser` | **pub** | `citation` | Wrapper autour de `InlineHiddenTagParser<CitationTag>` pour `<oai-mem-citation>`. |
| `enum CitationTag` | privé | `citation` | Variante unique `Citation` utilisée comme discriminant de tag. |
| `struct ProposedPlanParser` | **pub** | `proposed_plan` | Wrapper autour de `TaggedLineParser<PlanTag>` pour `<proposed_plan>`. |
| `enum ProposedPlanSegment` | **pub** | `proposed_plan` | `Normal(String)`, `ProposedPlanStart`, `ProposedPlanDelta(String)`, `ProposedPlanEnd`. |
| `enum PlanTag` | privé | `proposed_plan` | Variante unique `ProposedPlan` utilisée comme discriminant. |
| `struct TaggedLineParser<T>` | privé (crate) | `tagged_line_parser` | Parseur ligne par ligne : tampon de ligne, tag actif, mode de détection. |
| `struct TagSpec<T>` | privé (crate) | `tagged_line_parser` | Spécification d'un tag de bloc : `open`, `close`, `tag: T`. |
| `enum TaggedLineSegment<T>` | privé (crate) | `tagged_line_parser` | `Normal(String)`, `TagStart(T)`, `TagDelta(T, String)`, `TagEnd(T)`. |
| `struct AssistantTextStreamParser` | **pub** | `assistant_text` | Pipeline combiné : chain `CitationStreamParser` → `ProposedPlanParser` (mode plan). |
| `struct AssistantTextChunk` | **pub** | `assistant_text` | Résultat combiné : `visible_text`, `citations: Vec<String>`, `plan_segments: Vec<ProposedPlanSegment>`. |
| `struct Utf8StreamParser<P>` | **pub** | `utf8_stream` | Adaptateur `&[u8]` → `StreamTextParser` avec tampon de code point UTF-8 partiel. |
| `enum Utf8StreamParserError` | **pub** | `utf8_stream` | `InvalidUtf8 { valid_up_to, error_len }` ou `IncompleteUtf8AtEof`. |
| `impl fmt::Display for Utf8StreamParserError` | **pub** | `utf8_stream` | Messages d'erreur lisibles. |
| `impl Error for Utf8StreamParserError` | **pub** | `utf8_stream` | Intégration avec `std::error::Error`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `StreamTextChunk::is_empty(&self) -> bool` | **pub** | `stream_text` | `visible_text.is_empty() && extracted.is_empty()`. |
| `InlineHiddenTagParser::new(specs: Vec<InlineTagSpec<T>>) -> Self` | **pub** | `inline_hidden_tag` | Construit le parseur ; panique si `specs` est vide ou si un délimiteur est vide. |
| `InlineHiddenTagParser::find_next_open(&self) -> Option<(usize, usize)>` | privé | `inline_hidden_tag` | Cherche la prochaine balise ouvrante dans `pending` ; préfère le tag le plus long à même position. |
| `InlineHiddenTagParser::max_open_prefix_suffix_len(&self) -> usize` | privé | `inline_hidden_tag` | Longueur maximale du suffixe de `pending` qui est préfixe d'un tag ouvrant (à conserver en tampon). |
| `InlineHiddenTagParser::push_visible_prefix(out, pending)` | privé (assoc.) | `inline_hidden_tag` | Ajoute `pending` à `out.visible_text` s'il est non vide. |
| `InlineHiddenTagParser::drain_visible_to_suffix_match(&mut self, out, keep)` | privé | `inline_hidden_tag` | Vide le début de `pending` dans `visible_text` en conservant `keep` octets de suffixe. |
| `impl StreamTextParser for InlineHiddenTagParser<T>` — `push_str` | **pub** (impl) | `inline_hidden_tag` | Boucle principale : accumule dans `pending`, détecte ouverture/fermeture, émet visible et extracted. |
| `impl StreamTextParser for InlineHiddenTagParser<T>` — `finish` | **pub** (impl) | `inline_hidden_tag` | Auto-clôt un tag ouvert ; vide `pending` en visible. |
| `longest_suffix_prefix_len(s: &str, needle: &str) -> usize` | privé (fn libre) | `inline_hidden_tag` | Retourne la longueur du plus long suffixe de `s` qui est préfixe de `needle` (frontière de char). |
| `CitationStreamParser::new() -> Self` | **pub** | `citation` | Construit avec les constantes `CITATION_OPEN` / `CITATION_CLOSE`. |
| `impl StreamTextParser for CitationStreamParser` — `push_str` / `finish` | **pub** (impl) | `citation` | Délègue à `InlineHiddenTagParser`, mappe `ExtractedInlineTag` → `String` (champ `content`). |
| `strip_citations(text: &str) -> (String, Vec<String>)` | **pub** | `citation` | Helper one-shot : parse complète d'une chaîne, retourne `(visible, citations)`. |
| `ProposedPlanParser::new() -> Self` | **pub** | `proposed_plan` | Construit avec `OPEN_TAG="<proposed_plan>"` et `CLOSE_TAG="</proposed_plan>"`. |
| `impl StreamTextParser for ProposedPlanParser` — `push_str` / `finish` | **pub** (impl) | `proposed_plan` | Délègue à `TaggedLineParser`, convertit `TaggedLineSegment` → `ProposedPlanSegment` via `map_segments`. |
| `map_segments(segments: Vec<TaggedLineSegment<PlanTag>>) -> StreamTextChunk<ProposedPlanSegment>` | privé | `proposed_plan` | Convertit les segments internes en segments publics, alimente `visible_text` pour `Normal`. |
| `strip_proposed_plan_blocks(text: &str) -> String` | **pub** | `proposed_plan` | Retire les blocs `<proposed_plan>` d'une chaîne complète. |
| `extract_proposed_plan_text(text: &str) -> Option<String>` | **pub** | `proposed_plan` | Retourne le texte du dernier bloc `<proposed_plan>` trouvé ; `None` si absent. |
| `TaggedLineParser::new(specs: Vec<TagSpec<T>>) -> Self` | privé (crate) | `tagged_line_parser` | Construit le parseur de blocs. |
| `TaggedLineParser::parse(&mut self, delta: &str) -> Vec<TaggedLineSegment<T>>` | privé (crate) | `tagged_line_parser` | Boucle caractère par caractère ; en mode détection, tampon par ligne ; hors mode, accumule librement. |
| `TaggedLineParser::finish(&mut self) -> Vec<TaggedLineSegment<T>>` | privé (crate) | `tagged_line_parser` | Vide le tampon de ligne, auto-clôt un tag actif ouvert. |
| `TaggedLineParser::finish_line(&mut self, segments)` | privé | `tagged_line_parser` | Décide si la ligne tamponnée est un tag ouvrant/fermant ou du texte normal. |
| `TaggedLineParser::push_text(&self, text, segments)` | privé | `tagged_line_parser` | Émet `TagDelta` si tag actif, sinon `Normal`. |
| `TaggedLineParser::is_tag_prefix(&self, slug: &str) -> bool` | privé | `tagged_line_parser` | Vérifie si `slug` est un préfixe valide d'un tag ouvrant ou fermant. |
| `TaggedLineParser::match_open(&self, slug: &str) -> Option<T>` | privé | `tagged_line_parser` | Correspondance exacte avec `spec.open`. |
| `TaggedLineParser::match_close(&self, slug: &str) -> Option<T>` | privé | `tagged_line_parser` | Correspondance exacte avec `spec.close`. |
| `push_segment<T>(segments, segment)` | privé (fn libre) | `tagged_line_parser` | Émet un segment en fusionnant les `Normal` et `TagDelta` consécutifs de même tag. |
| `AssistantTextStreamParser::new(plan_mode: bool) -> Self` | **pub** | `assistant_text` | Construit le pipeline ; si `plan_mode = false`, le `ProposedPlanParser` est inerte. |
| `AssistantTextStreamParser::push_str(&mut self, chunk: &str) -> AssistantTextChunk` | **pub** | `assistant_text` | Phase 1 : citations → `parse_visible_text`. |
| `AssistantTextStreamParser::finish(&mut self) -> AssistantTextChunk` | **pub** | `assistant_text` | Vide citations puis plan (si `plan_mode`). |
| `AssistantTextStreamParser::parse_visible_text(&mut self, visible_text: String) -> AssistantTextChunk` | privé | `assistant_text` | En mode plan, passe le texte visible au `ProposedPlanParser`. |
| `AssistantTextChunk::is_empty(&self) -> bool` | **pub** | `assistant_text` | `visible_text.is_empty() && citations.is_empty() && plan_segments.is_empty()`. |
| `Utf8StreamParser::new(inner: P) -> Self` | **pub** | `utf8_stream` | Enveloppe un `StreamTextParser` dans le tampon UTF-8. |
| `Utf8StreamParser::push_bytes(&mut self, chunk: &[u8]) -> Result<StreamTextChunk<P::Extracted>, Utf8StreamParserError>` | **pub** | `utf8_stream` | Étend `pending_utf8`, tente `from_utf8`, délègue à `inner.push_str`. En cas d'erreur, rollback du chunk entier. |
| `Utf8StreamParser::finish(&mut self) -> Result<StreamTextChunk<P::Extracted>, Utf8StreamParserError>` | **pub** | `utf8_stream` | Valide les octets résiduels, délègue à `inner.finish`. |
| `Utf8StreamParser::into_inner(self) -> Result<P, Utf8StreamParserError>` | **pub** | `utf8_stream` | Retourne le parseur interne si le tampon est vide ou valide. |
| `Utf8StreamParser::into_inner_lossy(self) -> P` | **pub** | `utf8_stream` | Retourne le parseur interne en abandonnant silencieusement les octets tamponnés. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `CITATION_OPEN` | privé `const &str` | `citation` | `"<oai-mem-citation>"` — balise ouvrante de citation. |
| `CITATION_CLOSE` | privé `const &str` | `citation` | `"</oai-mem-citation>"` — balise fermante de citation. |
| `OPEN_TAG` | privé `const &str` | `proposed_plan` | `"<proposed_plan>"` — balise ouvrante de bloc plan. |
| `CLOSE_TAG` | privé `const &str` | `proposed_plan` | `"</proposed_plan>"` — balise fermante de bloc plan. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `AssistantTextChunk` | `assistant_text::AssistantTextChunk` |
| `AssistantTextStreamParser` | `assistant_text::AssistantTextStreamParser` |
| `CitationStreamParser` | `citation::CitationStreamParser` |
| `strip_citations` | `citation::strip_citations` |
| `ExtractedInlineTag` | `inline_hidden_tag::ExtractedInlineTag` |
| `InlineHiddenTagParser` | `inline_hidden_tag::InlineHiddenTagParser` |
| `InlineTagSpec` | `inline_hidden_tag::InlineTagSpec` |
| `ProposedPlanParser` | `proposed_plan::ProposedPlanParser` |
| `ProposedPlanSegment` | `proposed_plan::ProposedPlanSegment` |
| `extract_proposed_plan_text` | `proposed_plan::extract_proposed_plan_text` |
| `strip_proposed_plan_blocks` | `proposed_plan::strip_proposed_plan_blocks` |
| `StreamTextChunk` | `stream_text::StreamTextChunk` |
| `StreamTextParser` | `stream_text::StreamTextParser` |
| `Utf8StreamParser` | `utf8_stream::Utf8StreamParser` |
| `Utf8StreamParserError` | `utf8_stream::Utf8StreamParserError` |

> `TaggedLineParser`, `TagSpec` et `TaggedLineSegment` sont `pub(crate)` :
> visibles au sein de la crate mais non exposés dans l'API publique.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["coder_utils_stream_parser"]
        LIB["lib.rs (façade pub use)"]

        subgraph core["Noyau"]
            ST["stream_text<br/>StreamTextParser (trait)<br/>StreamTextChunk (T)"]
        end

        subgraph inline["Tags inline"]
            IHT["inline_hidden_tag<br/>InlineHiddenTagParser (T)<br/>InlineTagSpec / ExtractedInlineTag"]
            CIT["citation<br/>CitationStreamParser<br/>strip_citations"]
        end

        subgraph block["Tags de bloc"]
            TLP["tagged_line_parser (crate)<br/>TaggedLineParser (T)<br/>TagSpec / TaggedLineSegment"]
            PP["proposed_plan<br/>ProposedPlanParser<br/>ProposedPlanSegment<br/>strip_proposed_plan_blocks<br/>extract_proposed_plan_text"]
        end

        subgraph pipeline["Pipeline"]
            AT["assistant_text<br/>AssistantTextStreamParser<br/>AssistantTextChunk"]
        end

        subgraph bytes["Bytes"]
            U8["utf8_stream<br/>Utf8StreamParser (P)<br/>Utf8StreamParserError"]
        end
    end

    LIB -->|"pub use"| ST
    LIB -->|"pub use"| IHT
    LIB -->|"pub use"| CIT
    LIB -->|"pub use"| PP
    LIB -->|"pub use"| AT
    LIB -->|"pub use"| U8

    CIT -->|"wraps"| IHT
    PP -->|"wraps"| TLP
    AT -->|"chaîne"| CIT
    AT -->|"chaîne"| PP
    U8 -->|"wraps P: StreamTextParser"| ST

    IHT -.->|"impl"| ST
    CIT -.->|"impl"| ST
    PP -.->|"impl"| ST
```

## 6. Diagramme de flux (pipeline AssistantTextStreamParser en mode plan)

```mermaid
flowchart TD
    A["push_str(chunk)"] --> B["CitationStreamParser::push_str(chunk)"]
    B --> C["StreamTextChunk visible_text + extracted citations"]
    C --> D{"plan_mode ?"}
    D -->|non| E["AssistantTextChunk visible=visible_text citations=extracted"]
    D -->|oui| F["ProposedPlanParser::push_str(visible_text)"]
    F --> G["map_segments(TaggedLineSegment vec)"]
    G --> H["StreamTextChunk visible_text + plan_segments"]
    H --> I["AssistantTextChunk visible=chunk.visible citations=chunk.extracted plan_segments=chunk.extracted"]

    J["finish()"] --> K["CitationStreamParser::finish()"]
    K --> L["visible_text tail + citations tail"]
    L --> D2{"plan_mode ?"}
    D2 -->|non| M["merge → AssistantTextChunk"]
    D2 -->|oui| N["ProposedPlanParser::finish()"]
    N --> O["merge visible + plan_segments"]
    O --> M
```

## 7. Diagramme de séquence (InlineHiddenTagParser — tag fragmenté)

```mermaid
sequenceDiagram
    participant Caller as "Crate appelante (coder-core)"
    participant Cit as "CitationStreamParser"
    participant IHT as "InlineHiddenTagParser"

    Caller->>Cit: push_str("Hello oai-mem-")
    Cit->>IHT: push_str("Hello oai-mem-")
    Note over IHT: pending = "Hello oai-mem-"<br/>find_next_open → None<br/>max_open_prefix_suffix_len = 14<br/>(suffixe "oai-mem-" est préfixe de CITATION_OPEN)
    IHT-->>Cit: StreamTextChunk { visible_text: "Hello ", extracted: [] }
    Cit-->>Caller: StreamTextChunk { visible_text: "Hello ", extracted: [] }

    Caller->>Cit: push_str("citation>doc A oai-mem-citation> world")
    Cit->>IHT: push_str("citation>doc A oai-mem-citation> world")
    Note over IHT: pending = "oai-mem-citation>doc A oai-mem-citation> world"<br/>find_next_open → pos=0, spec=Citation<br/>drain prefix "" → activate tag<br/>find close "</oai-mem-citation>" → pos=6<br/>extract content="doc A"<br/>drain close → pending=" world"<br/>no next open, no suffix prefix → emit " world"
    IHT-->>Cit: StreamTextChunk { visible_text: " world", extracted: [ExtractedInlineTag{Citation,"doc A"}] }
    Cit-->>Caller: StreamTextChunk { visible_text: " world", extracted: ["doc A"] }

    Caller->>Cit: finish()
    Cit->>IHT: finish()
    IHT-->>Cit: StreamTextChunk { visible_text: "", extracted: [] }
    Cit-->>Caller: StreamTextChunk { visible_text: "", extracted: [] }
```

## 8. Points d'attention

- **Disclaimer existant** : le README en place avertit que ce code est complexe et
  que Coder lui-même n'a pas réussi à l'écrire correctement du premier coup.
  Toute modification doit s'accompagner d'une compréhension approfondie de
  l'algorithme `longest_suffix_prefix_len` et du comportement de rollback de
  `Utf8StreamParser`.
- **`longest_suffix_prefix_len` — invariant de frontière de char** : la fonction
  cherche la plus longue longueur `k` telle que `needle.is_char_boundary(k)` ET
  `s.ends_with(&needle[..k])`. Sans la vérification `is_char_boundary`, un slice
  Rust sur un index non-frontière paniquerait. C'est la seule protection contre les
  délimiteurs multi-octets (testé avec `"<é>"` dans les tests).
- **Rollback atomique dans `Utf8StreamParser::push_bytes`** : en cas d'erreur UTF-8
  *avec* `error_len` (séquence invalide, non juste incomplète), le parseur restaure
  `pending_utf8` à sa longueur avant le chunk (`old_len`), garantissant que le
  parseur interne ne voit jamais de préfixe partiel d'un chunk invalide.
- **`assert!` à la construction de `InlineHiddenTagParser`** : les deux assertions
  (specs non vide, délimiteurs non vides) sont des paniques de programmeur, pas des
  erreurs récupérables. Elles sont couvertes par des tests `#[should_panic]`.
- **Fusion de segments consécutifs** : `push_segment` fusionne les `Normal` et
  `TagDelta` adjacents de même tag, réduisant l'allocation de vecteurs dans les
  cas courants (longues séquences de texte ou de delta plan sans coupure).
- **Cas du tag en fin de stream sans fermeture** : les deux parseurs (`InlineHiddenTagParser`
  et `TaggedLineParser`) auto-clôturent sur `finish()`. Ce comportement est
  intentionnel (modèles qui tronquent) mais produit une extraction partielle — à
  anticiper en aval.
- **Tags de bloc : exigence de ligne exclusive** : `TaggedLineParser` ne reconnaît
  `<proposed_plan>` que si la ligne ne contient *rien d'autre* (après trim). Une
  ligne `<proposed_plan> extra` est émise comme `Normal`. Ce test est explicite.
- **`InlineHiddenTagParser` non ré-entrant** : si `finish()` est appelé puis
  `push_str` de nouveau, le parser fonctionne mais avec l'état réinitialisé
  (`active = None`, `pending` vide après `finish`). L'usage nominal est
  push_str* → finish.
- **Pas de doctests** (`doctest = false`) : la couverture provient des `mod tests`
  intégrés dans chaque module (citation, inline_hidden_tag, proposed_plan,
  tagged_line_parser, assistant_text, utf8_stream).
