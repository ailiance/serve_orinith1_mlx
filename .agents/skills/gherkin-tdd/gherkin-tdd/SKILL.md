---
name: gherkin-tdd
description: >-
  Produit des plans BDD-ready et pilote l'implémentation Rust en TDD. Procède en
  deux temps : (1A) formaliser le plan en prose et le découper en tranches, puis
  (1B) formuler chaque tranche en scénarios Gherkin (Given/When/Then) servant de
  spec ; ensuite TDD double-boucle outside-in (handler axum/HTMX en boucle
  externe, domaine en boucle interne, PostgreSQL via sqlx). Utilise cette skill
  DÈS QUE l'utilisateur veut créer, écrire ou améliorer un plan ou une spec
  (surtout dans docs/plans), rédiger des critères d'acceptation ou des scénarios
  Gherkin/BDD, OU dès qu'il demande de coder/implémenter une fonctionnalité "en
  TDD", "test first", "outside-in", "red-green-refactor". Déclenche aussi pour
  toute demande de plan d'implémentation, de clarification d'un comportement avant
  de coder, ou de découpage en tranches. Ne pas attendre le mot "Gherkin"
  explicite : générer un plan destiné à être codé proprement passe par ici.
  Cible : projets Rust + PostgreSQL (sqlx) + HTMX.
---

# Gherkin + TDD double-boucle (outside-in) — Rust / PostgreSQL / HTMX

Cette skill encode un workflow unique : **partir d'un plan flou, en sortir des
scénarios Gherkin nets, et les utiliser comme spec pour piloter le code Rust en
TDD**. Gherkin n'est PAS exécuté par un runner BDD ici : c'est un format de
spécification qui rend l'exigence testable et qui structure ensuite le corps des
tests (`Given/When/Then` → `Arrange/Act/Assert`).

Le principe directeur : **on ne code jamais sans un test rouge qui le réclame, et
le test rouge ne sort jamais de nulle part — il découle d'un comportement décrit
en Gherkin.** Si tu ne sais pas formuler le comportement, tu ne comprends pas
encore l'exigence : reste en phase 1.

## Convention projet

- Les plans vivent dans **`docs/plans/`**. Si on te demande un plan, écris-le là
  (`docs/plans/<feature>.md`) au format décrit en PHASE 1.
- Stack de test : `cargo test`, tests unitaires en `#[cfg(test)] mod tests` à
  côté du code, tests d'acceptation dans `tests/` (intégration) ; `#[tokio::test]`
  pour l'async, `#[sqlx::test]` quand une vraie base PostgreSQL isolée est
  nécessaire ; handlers HTMX testés via `tower::ServiceExt::oneshot`.
- Détails et squelettes prêts à l'emploi : `references/rust-testing.md`.

## Vue d'ensemble du workflow

```
docs/plans/<feature>.md  (ou demande de plan, ou story orale)
      │
  PHASE 1A ─▶ Découverte & formalisation du plan en prose + découpage en tranches
      │        → validation de la direction (langage clair, peu coûteux à corriger)
      │
  PHASE 1B ─▶ Formulation Gherkin d'UNE tranche formalisée (juste-à-temps)
      │        → validation des scénarios = contrat. Plan « BDD-ready ».
      │
  PHASE 2 ──▶ Boucle EXTERNE : un scénario → un test d'acceptation ROUGE
      │        (handler axum/HTMX via oneshot, base via #[sqlx::test])
      │
  PHASE 3 ──▶ Boucle INTERNE : tests unitaires du domaine rouge-vert-refactor
      │        jusqu'à ce que le test d'acceptation passe au VERT
      │
      └──▶ Refactor, scénario suivant ; tranche finie → 1B sur la tranche suivante
```

Ne saute jamais la phase 1. Un plan transformé directement en code, sans passer
par des scénarios validés, est exactement ce que cette skill existe pour éviter.

---

## PHASE 1 — Du plan aux scénarios Gherkin (en deux temps)

La PHASE 1 suit la séquence BDD **découverte → formulation**. On ne formule
jamais de Gherkin avant que l'étape qu'il décrit soit formalisée dans le plan.
L'objectif final est un plan **BDD-ready** : des étapes/tranches claires, chacune
adossée à ses critères d'acceptation en Gherkin.

### PHASE 1A — Découverte & formalisation du plan

D'abord on cadre le plan en langage clair, sans la contrainte du Given/When/Then.

1. **Récupère ou crée le plan.** Cherche d'abord dans `docs/plans/`. Trois cas :
   - *Plan existant* → lis-le, complète/affine ses étapes.
   - *Demande de plan* → produis `docs/plans/<feature>.md` (gabarit ci-dessous).
   - *Story orale* → écris d'abord le plan, fais-le valider, puis code.
2. **Explore librement** : contexte, valeur, inconnues, arbitrages, exemples
   informels. C'est la phase de découverte — pas encore de Gherkin.
3. **Découpe en tranches** livrables de bout en bout (chacune = 1-2 comportements
   implémentables d'une traite). Si une tranche porte plus de ~4-5 comportements,
   elle est trop grosse : redécoupe.
4. **Sépare les notes techniques** (schéma sqlx, routes HTMX, dépendances) des
   comportements : le plan décrit le QUOI, les notes éclairent le COMMENT.
5. **Fais valider la direction du plan** en langage clair avant d'écrire le
   moindre scénario. C'est peu coûteux à corriger à ce stade.

### PHASE 1B — Formulation Gherkin (par tranche, juste-à-temps)

Une fois une tranche du plan formalisée et validée, et **seulement là**, on la
formule en scénarios Gherkin. On formule **tranche par tranche, au plus tard** :
on ne sur-spécifie pas les tranches lointaines qui peuvent encore bouger ; on les
laisse marquées « à formuler » dans le plan.

6. **Repère les comportements observables** de la tranche, pas les détails
   techniques (un fragment HTML rendu, un statut, une redirection HTMX…).
7. **Écris les scénarios** selon `references/gherkin-style.md` (lis-le au moindre
   doute). Règles non négociables :
   - **Un scénario = un seul comportement** indépendant et déterministe.
   - **Déclaratif, pas impératif** : décris l'intention (« Étant donné un panier
     de 3 articles »), pas la mécanique d'UI (« je clique sur #btn-add »).
   - `Given` = contexte (passé), `When` = l'action *unique* déclencheuse
     (présent), `Then` = le résultat attendu et mesurable (futur).
   - Un seul `When` par scénario ; `And`/`But` plutôt que de répéter le mot-clé ;
     `Background` pour le contexte commun ; `Scenario Outline` + `Examples` pour
     les variations de données.
8. **Couvre les cas limites** de la tranche : chemin nominal, erreurs, bornes,
   cas vides.
9. **Fais valider les scénarios** : « Ces scénarios décrivent-ils le bon
   comportement ? On code à partir de ça ? » Les scénarios sont un contrat — on ne
   le change pas en cours d'implémentation sans le re-valider. La tranche
   formulée et validée passe alors en PHASE 2 (double boucle).

La conversion prose → Gherkin est elle-même un **filtre qualité** : c'est là que
les ambiguïtés du plan ressortent (« et si le panier est vide ? »). Si une
ambiguïté apparaît, remonte en 1A pour la lever dans le plan avant de figer le
scénario.

### Gabarit `docs/plans/<feature>.md` (BDD-ready)

Chaque tranche porte son propre bloc Gherkin, rempli au fur et à mesure.

```markdown
# <Feature>

## Contexte & valeur
<pourquoi cette feature, pour qui — phase de découverte>

## Notes techniques (hors comportement)
- Schéma / migration sqlx concernés
- Endpoints HTMX (route, fragment rendu, en-têtes HX-* éventuels)

## Tranches

### Tranche 1 — <titre> · statut : formulée
\`\`\`gherkin
Feature: <nom>

  Background:
    Given <contexte commun>

  Scenario: <chemin nominal>
    When <action>
    Then <résultat observable>

  Scenario: <cas d'erreur>
    ...
\`\`\`

### Tranche 2 — <titre> · statut : à formuler
<comportements pressentis en prose ; Gherkin écrit juste avant de l'implémenter>
```

Une tranche n'est « BDD-ready » que lorsque son bloc Gherkin est écrit et validé.

---

## PHASE 2 & 3 — La double boucle TDD (outside-in)

Une fois les scénarios validés, implémente **un scénario à la fois**. Détail et
règles de discipline dans `references/dual-loop-workflow.md` (lis-le avant ta
première boucle). Squelettes Rust concrets dans `references/rust-testing.md`.

### Boucle EXTERNE (acceptation HTTP/HTMX), outside-in

1. **Rouge (externe)** — Écris *un* test d'acceptation pour le scénario Gherkin
   courant : monte le `Router` axum, envoie une requête via `oneshot`, et asserte
   sur le fragment HTML / le statut / les en-têtes `HX-*`. Si le scénario touche
   la base, annote `#[sqlx::test]` pour obtenir un `PgPool` isolé. Lance-le.
   Confirme qu'il échoue **pour la bonne raison** (assertion qui ne passe pas, pas
   une erreur de compilation triviale).

### Boucle INTERNE (unitaire, domaine), inside-out — répète jusqu'au vert externe

2. **Rouge (unitaire)** — Plus petit `#[test]` (ou `#[tokio::test]`) sur la
   prochaine brique de domaine manquante (logique métier pure, sans I/O quand
   possible).
3. **Vert (unitaire)** — Minimum de code de production pour le faire passer. Pas
   de code spéculatif.
4. **Refactor** — Nettoie, toute la suite reste verte.

### Retour boucle EXTERNE

5. **Vert (externe)** — Relance le test d'acceptation. Encore rouge ? Diagnostique
   la brique manquante et redescends dans la boucle interne (souvent : domaine →
   repository sqlx → handler).
6. **Refactor (externe)** — Test d'acceptation vert : refactore au-delà des
   modules si utile, suite entière verte.
7. **Scénario suivant.**

### Couches typiques d'un projet Rust/HTMX (de l'extérieur vers l'intérieur)

```
handler axum (rend un fragment HTMX)   ← boucle externe attaque ici
   └─ service / logique de domaine      ← boucle interne, tests unitaires purs
        └─ repository (sqlx, PgPool)    ← tests #[sqlx::test] quand la DB compte
```

### Règles de discipline (à ne jamais enfreindre)

- **Jamais de code sans un test rouge qui le pilote.**
- **L'échec doit correspondre à l'intention** (lis le message ; une erreur de
  compilation n'est pas un « vrai » rouge).
- **Minimum de code au vert**, un seul changement logique par cycle.
- **Refactor seulement au vert** ; ne touche que du code couvert.
- Lance le test ciblé (`cargo test <nom>`) après chaque vert, puis `cargo test`
  complet avant tout point de commit.
- Si un refactor casse un test, **reviens en arrière** plutôt que d'empiler des
  rustines.

---

## Rappel final

L'amélioration des plans vient de la séquence **découverte → formulation** : on
formalise d'abord le plan et son découpage en tranches (1A), puis on formule
chaque tranche en Gherkin juste avant de l'implémenter (1B). Un plan vague de
`docs/plans/` devient ainsi une suite de tranches BDD-ready, chacune adossée à
des comportements vérifiables. Le TDD double-boucle garantit ensuite que chaque
comportement est réellement implémenté, du handler HTMX jusqu'au domaine et à la
couche sqlx, sans code mort ni régression. Plan formalisé d'abord, Gherkin
ensuite, code en dernier — jamais l'inverse.
