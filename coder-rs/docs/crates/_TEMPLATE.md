<!--
Gabarit de documentation détaillée d'une crate coder-rs.
Copier ce fichier en `docs/crates/<nom-crate>.md` puis remplir chaque section.
Règles :
- Inventaire COMPLET : items publics ET privés (visibilité indiquée).
- Symboles extraits du code réel (LSP/tree-sitter), jamais devinés.
- 3 diagrammes Mermaid obligatoires (architecture, flux, séquence), valides.
- Rédaction en français ; identifiants Rust et extraits de code conservés.
-->

# <nom-crate>

> <Rôle de la crate en 1-2 phrases.>

| | |
|---|---|
| **Couche** | <n> |
| **Type** | lib \| bin \| proc-macro |
| **Édition / version** | workspace |
| **Doctests** | activés \| désactivés |

---

## 1. Rôle et responsabilité

<Ce que fait la crate, pourquoi elle existe, ses frontières (ce qu'elle ne fait PAS).>

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : <liste ou « aucune »>
- **Dépendances externes notables** : <liste>
- **Crates dépendantes** (qui l'utilisent) : <liste>

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | … |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|

### 4.3 Constantes / statiques

| Symbole | Visibilité | Module | Valeur / Rôle |
|---------|-----------|--------|---------------|

### 4.4 API publique exportée (`pub use`)

| Réexport | Source |
|----------|--------|

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
```

## 6. Diagramme de flux (flux de données / contrôle principal)

```mermaid
flowchart LR
```

## 7. Diagramme de séquence (interaction clé)

```mermaid
sequenceDiagram
```

## 8. Points d'attention

<Invariants, pièges, dette, choix non évidents, TODO observés.>
