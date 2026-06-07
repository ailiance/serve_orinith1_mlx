# coder-utils-string

> Bibliothèque utilitaire de manipulation de chaînes : troncature de texte
> respectant les frontières UTF-8 et un budget de tokens approximatif,
> sérialisation JSON ASCII-safe, et helpers divers (UUID, tags de métriques,
> normalisation de suffixes de localisation Markdown).

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |

---

## 1. Rôle et responsabilité

`coder-utils-string` regroupe des fonctions pures de traitement de chaînes,
sans état partagé ni I/O (hormis la sérialisation en mémoire). Elle sert de
**brique de bas niveau** réutilisée par les crates de plus haut niveau pour :

- **Tronquer** de grands volumes de sortie tout en préservant un préfixe et un
  suffixe sur des frontières de caractères UTF-8 valides, avec deux modes de
  budget : par **nombre de caractères** ou par **budget de tokens approximatif**
  (heuristique « 4 octets ≈ 1 token »).
- **Sérialiser en JSON ASCII-safe** : produire un JSON dont tout caractère
  non-ASCII est échappé en `\uXXXX`, pour transit via des canaux ASCII-only
  (en-têtes HTTP, etc.) tout en restant parseable.
- Fournir des **helpers de chaîne** ponctuels : découpe à une frontière de
  caractère sous budget d'octets, recherche d'UUID, assainissement de valeurs
  de tags de métriques, conversion de suffixes de localisation Markdown
  (`#L74C3`) en suffixes terminal (`:74:3`).

**Frontières** : la crate ne fait **aucune** I/O fichier/réseau, ne dépend
d'aucune autre crate du workspace, et n'expose aucun état mutable global
(le seul `static` est un cache de `Regex` initialisé une fois).

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `regex-lite` — moteur de regex léger (recherche d'UUID).
  - `serde` + `serde_json` — sérialisation JSON et `Formatter` personnalisé.
  - `pretty_assertions` (dev) — assertions de test lisibles.
- **Crates dépendantes** (qui l'utilisent) :
  `coder-context-fragments`, `coder-core`, `coder-otel`, `coder-protocol`,
  `coder-tools`, `coder-tui`, `coder-utils-output-truncation`,
  et `windows-sandbox-rs`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | crate | Façade publique : déclare les modules privés, réexporte l'API, et héberge les helpers ponctuels (`take_bytes_at_char_boundary`, `sanitize_metric_tag_value`, `find_uuids`, `normalize_markdown_hash_location_suffix`). |
| `json` | privé (`mod json`) | Sérialisation JSON ASCII-safe via un `Formatter` serde personnalisé. Seule `to_ascii_json_string` est réexportée. |
| `truncate` | privé (`mod truncate`) | Algorithmes de troncature (caractères / tokens) et estimation de tokens. API réexportée à la racine. |
| `truncate::tests` | privé (`cfg(test)`) | Tests unitaires de la troncature (`src/truncate/tests.rs`). |

> Les modules `json` et `truncate` sont **privés** ; leur API publique est
> exposée à plat à la racine de la crate via `pub use` (voir §4.4).

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `struct AsciiJsonFormatter` | privé | `json` | Type sans champ implémentant `serde_json::ser::Formatter` pour échapper les fragments non-ASCII. |
| `impl serde_json::ser::Formatter for AsciiJsonFormatter` | privé | `json` | Surcharge `write_string_fragment` : recopie les segments ASCII tels quels et émet `\uXXXX` (code units UTF-16) pour chaque caractère non-ASCII. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `take_bytes_at_char_boundary(s: &str, maxb: usize) -> &str` | **pub** (`#[inline]`) | racine | Tronque `s` à au plus `maxb` octets, sans couper un caractère UTF-8 (préfixe). |
| `sanitize_metric_tag_value(value: &str) -> String` | **pub** | racine | Assainit une valeur de tag de métrique : ne garde que `[A-Za-z0-9._/-]`, remplace le reste par `_`, trim les `_`, plafonne à 256 octets, renvoie `"unspecified"` si vide/sans alphanumérique. |
| `find_uuids(s: &str) -> Vec<String>` | **pub** | racine | Extrait tous les UUID (motif `8-4-4-4-12` hex) via une `Regex` mise en cache (`OnceLock`). |
| `normalize_markdown_hash_location_suffix(suffix: &str) -> Option<String>` | **pub** | racine | Convertit un suffixe Markdown `#L<ligne>[C<col>][-L<ligne>[C<col>]]` en suffixe terminal `:ligne[:col][-ligne[:col]]`. `None` si format invalide. |
| `parse_markdown_hash_location_point(point: &str) -> Option<(&str, Option<&str>)>` | privé | racine | Découpe un point `L<ligne>[C<col>]` en `(ligne, Option<col>)`. |
| `to_ascii_json_string<T>(value: &T) -> serde_json::Result<String>` où `T: Serialize + ?Sized` | **pub** | `json` | Sérialise `value` en JSON dont les caractères non-ASCII sont échappés `\uXXXX`. |
| `AsciiJsonFormatter::write_string_fragment<W>(&mut self, writer: &mut W, fragment: &str) -> io::Result<()>` où `W: ?Sized + io::Write` | privé (trait impl) | `json` | Écrit un fragment de chaîne en échappant le non-ASCII. |
| `truncate_middle_chars(s: &str, max_bytes: usize) -> String` | **pub** | `truncate` | Tronque le milieu de `s` à `max_bytes`, marqueur en nombre de **caractères** supprimés. |
| `truncate_middle_with_token_budget(s: &str, max_tokens: usize) -> (String, Option<u64>)` | **pub** | `truncate` | Tronque le milieu sous budget de **tokens** approximatif ; renvoie la chaîne et `Some(total_tokens)` si troncature, sinon `None`. |
| `truncate_with_byte_estimate(s: &str, max_bytes: usize, use_tokens: bool) -> String` | privé | `truncate` | Cœur de la troncature : calcule budgets gauche/droite, découpe, assemble avec marqueur (tokens ou chars selon `use_tokens`). |
| `approx_token_count(text: &str) -> usize` | **pub** | `truncate` | Estime le nombre de tokens : `⌈len / 4⌉` (arrondi haut, saturant). |
| `approx_bytes_for_tokens(tokens: usize) -> usize` | **pub** | `truncate` | Convertit un budget de tokens en octets : `tokens * 4` (saturant). |
| `approx_tokens_from_byte_count(bytes: usize) -> u64` | **pub** | `truncate` | Estime les tokens à partir d'un nombre d'octets : `⌈bytes / 4⌉` (u64, saturant). |
| `split_string(s: &str, beginning_bytes: usize, end_bytes: usize) -> (usize, &str, &str)` | privé | `truncate` | Découpe `s` en préfixe/suffixe sur frontières de caractères selon budgets d'octets ; renvoie `(chars_supprimés, préfixe, suffixe)`. |
| `split_budget(budget: usize) -> (usize, usize)` | privé | `truncate` | Répartit un budget en deux moitiés `(budget/2, budget - budget/2)`. |
| `format_truncation_marker(use_tokens: bool, removed_count: u64) -> String` | privé | `truncate` | Formate `…N tokens truncated…` ou `…N chars truncated…`. |
| `removed_units(use_tokens: bool, removed_bytes: usize, removed_chars: usize) -> u64` | privé | `truncate` | Choisit l'unité de comptage du marqueur (tokens via `approx_tokens_from_byte_count`, sinon chars). |
| `assemble_truncated_output(prefix: &str, suffix: &str, marker: &str) -> String` | privé | `truncate` | Concatène `prefix + marker + suffix` avec capacité pré-allouée. |

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|
| `APPROX_BYTES_PER_TOKEN` | privé `const usize` | `truncate` | `4` — heuristique octets/token de toutes les estimations. |
| `MAX_LEN` | privé `const usize` (local à la fn) | racine | `256` — longueur max d'une valeur de tag de métrique. |
| `RE` | privé `static OnceLock<Regex>` (local à la fn) | racine | Cache de la regex UUID dans `find_uuids`. |

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|
| `to_ascii_json_string` | `json::to_ascii_json_string` |
| `approx_bytes_for_tokens` | `truncate::approx_bytes_for_tokens` |
| `approx_token_count` | `truncate::approx_token_count` |
| `approx_tokens_from_byte_count` | `truncate::approx_tokens_from_byte_count` |
| `truncate_middle_chars` | `truncate::truncate_middle_chars` |
| `truncate_middle_with_token_budget` | `truncate::truncate_middle_with_token_budget` |

> Les fonctions définies directement dans `lib.rs`
> (`take_bytes_at_char_boundary`, `sanitize_metric_tag_value`, `find_uuids`,
> `normalize_markdown_hash_location_suffix`) sont publiques sans `pub use`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_utils_string (lib.rs)"]
        ROOT["Helpers racine<br/>take_bytes_at_char_boundary<br/>sanitize_metric_tag_value<br/>find_uuids<br/>normalize_markdown_hash_location_suffix"]
        REEXPORT["pub use (façade plate)"]
    end

    subgraph modjson["mod json (privé)"]
        TOASCII["to_ascii_json_string"]
        FMT["AsciiJsonFormatter<br/>impl serde_json Formatter"]
        TOASCII --> FMT
    end

    subgraph modtrunc["mod truncate (privé)"]
        TMC["truncate_middle_chars"]
        TMT["truncate_middle_with_token_budget"]
        TWBE["truncate_with_byte_estimate"]
        EST["approx_token_count / approx_bytes_for_tokens<br/>approx_tokens_from_byte_count"]
        SPLIT["split_string / split_budget"]
        ASM["format_truncation_marker / removed_units<br/>assemble_truncated_output"]
        TMC --> TWBE
        TMT --> TWBE
        TMT --> EST
        TWBE --> SPLIT
        TWBE --> ASM
        TWBE --> EST
    end

    REEXPORT --> TOASCII
    REEXPORT --> TMC
    REEXPORT --> TMT
    REEXPORT --> EST

    FMT -.->|dépend de| SERDE["serde / serde_json"]
    ROOT -.->|dépend de| REGEX["regex-lite"]
```

## 6. Diagramme de flux (troncature sous budget de tokens)

```mermaid
flowchart TD
    A["truncate_middle_with_token_budget(s, max_tokens)"] --> B{"s vide ?"}
    B -->|oui| Z1["retourne ("", None)"]
    B -->|non| C{"max_tokens > 0<br/>et len(s) ≤ max_tokens*4 ?"}
    C -->|oui| Z2["retourne (s, None)<br/>(pas de troncature)"]
    C -->|non| D["truncate_with_byte_estimate(s, max_tokens*4, use_tokens=true)"]
    D --> E["split_budget(max_bytes)<br/>→ (gauche, droite)"]
    E --> F["split_string(s, gauche, droite)<br/>→ (chars_supprimés, préfixe, suffixe)"]
    F --> G["removed_units → approx_tokens_from_byte_count(octets supprimés)"]
    G --> H["format_truncation_marker(true, N)<br/>'…N tokens truncated…'"]
    H --> I["assemble_truncated_output(préfixe, suffixe, marqueur)"]
    I --> J{"résultat == s ?"}
    J -->|oui| Z3["retourne (résultat, None)"]
    J -->|non| K["total = approx_token_count(s)"]
    K --> Z4["retourne (résultat, Some(total))"]
```

## 7. Diagramme de séquence (sérialisation JSON ASCII-safe)

```mermaid
sequenceDiagram
    participant Caller as Crate appelante (ex. coder-core)
    participant API as to_ascii_json_string
    participant Ser as serde_json::Serializer
    participant Fmt as AsciiJsonFormatter
    participant Buf as Tampon (Vec u8)

    Caller->>API: to_ascii_json_string(&value)
    API->>Ser: Serializer::with_formatter(&mut buf, AsciiJsonFormatter)
    API->>Ser: value.serialize(&mut serializer)
    loop pour chaque fragment de chaîne
        Ser->>Fmt: write_string_fragment(writer, fragment)
        alt fragment ASCII
            Fmt->>Buf: write_all(octets bruts)
        else caractère non-ASCII
            Fmt->>Buf: write "\uXXXX" (code units UTF-16)
        end
    end
    Ser-->>API: Ok(())
    API->>API: String::from_utf8(buf)
    API-->>Caller: Ok(String) ASCII-safe / Err(serde_json::Error)
```

## 8. Points d'attention

- **Heuristique de tokens grossière** : tout repose sur `APPROX_BYTES_PER_TOKEN = 4`.
  Ce n'est **pas** un vrai tokenizer — c'est une approximation volontaire (rapide,
  sans dépendance lourde). Les budgets de tokens en aval doivent intégrer cette marge.
- **`find_uuids` ne valide pas la version/variante** des UUID : c'est une simple
  correspondance de motif hexadécimal `8-4-4-4-12`. Le `unwrap()` sur la regex est
  marqué sûr par construction (commentaire + tests couvrent le motif) — d'où le
  `#[allow(clippy::unwrap_used)]` ciblé, malgré l'interdiction projet de `unwrap`.
- **`AsciiJsonFormatter`** contourne l'absence de drapeau `ensure_ascii` dans
  `serde_json` : il ne surcharge **que** `write_string_fragment`, laissant le
  serializer standard gérer la structure JSON. Les caractères hors BMP sont émis
  en **paires de substitution UTF-16** (ex. `🚀` → `🚀`).
- **`split_string` opère sur des budgets d'octets** mais découpe sur des frontières
  de **caractères** : le résultat peut donc être légèrement plus court que le budget
  demandé (jamais plus long), garantissant un UTF-8 valide.
- **Pas de doctests** (`doctest = false`) : les exemples de cette doc ne sont pas
  compilés par `cargo test`. La couverture vient des `mod tests` (lib.rs, json.rs,
  truncate/tests.rs).
