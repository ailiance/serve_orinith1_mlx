# Guide de style Gherkin

Référence détaillée pour la PHASE 1. Lis ce fichier quand tu hésites sur la
formulation d'un scénario.

## Les mots-clés

| Mot-clé | Rôle |
|---|---|
| `Feature` | Décrit la fonctionnalité et sa valeur métier. Une feature par fichier. |
| `Rule` | (optionnel, Gherkin 6+) Regroupe les scénarios illustrant une même règle métier. |
| `Background` | Étapes `Given` communes, jouées avant chaque scénario de la feature. |
| `Scenario` | Un exemple concret d'un comportement unique. |
| `Scenario Outline` | Scénario paramétré, exécuté pour chaque ligne de `Examples`. |
| `Examples` | Table de données alimentant un `Scenario Outline`. |
| `Given` | Le contexte / l'état initial (le passé). |
| `When` | L'action ou l'événement déclencheur (le présent). **Un seul par scénario.** |
| `Then` | Le résultat attendu, observable et mesurable (le futur). |
| `And` / `But` | Enchaînent des étapes du même type sans répéter le mot-clé. |

## Anatomie

```gherkin
Feature: Retrait d'argent au distributeur
  Pour disposer de liquide
  En tant que titulaire d'un compte
  Je veux retirer de l'argent à un distributeur

  Background:
    Given un compte approvisionné de 100 €
    And une carte valide associée à ce compte

  Scenario: Retrait inférieur au solde
    When je retire 30 €
    Then le distributeur me délivre 30 €
    And le nouveau solde du compte est 70 €

  Scenario: Retrait supérieur au solde
    When je retire 150 €
    Then le distributeur refuse l'opération
    And le solde du compte reste 100 €

  Scenario Outline: Plafonds de retrait
    When je retire <montant> €
    Then l'opération est <résultat>

    Examples:
      | montant | résultat  |
      | 20      | acceptée  |
      | 100     | acceptée  |
      | 101     | refusée   |
```

## Règles d'or

1. **Un scénario = un comportement.** S'il y a plusieurs `When`, ou un « et
   ensuite », scinde en plusieurs scénarios.
2. **Déclaratif, pas impératif.** Décris l'intention métier, pas les gestes d'UI
   ni la mécanique technique.
3. **Indépendant et déterministe.** Un scénario ne dépend pas de l'ordre
   d'exécution ni de l'état laissé par un autre. Pas de date « aujourd'hui »
   implicite, pas de données partagées mutables.
4. **Résultats mesurables.** Un `Then` vague (« ça marche ») n'est pas
   automatisable. Donne une valeur, un état, un message précis.
5. **Limite la taille.** Quelques étapes par scénario, quelques scénarios par
   feature. Au-delà, la story est trop grosse.
6. **Du point de vue de l'utilisateur/appelant**, pas du système interne.

## Déclaratif vs impératif

❌ **Impératif** (couplé à l'UI, fragile, illisible) :
```gherkin
Scenario: Connexion
  Given je suis sur "/login"
  When je saisis "alice" dans le champ #username
  And je saisis "secret" dans le champ #password
  And je clique sur le bouton #submit
  Then l'URL est "/dashboard"
```

✅ **Déclaratif** (centré comportement, stable) :
```gherkin
Scenario: Connexion avec des identifiants valides
  Given un utilisateur enregistré "alice"
  When elle se connecte avec ses identifiants valides
  Then elle accède à son tableau de bord
```

## Pièges fréquents

- **Étapes conjonctives** : « When je me connecte et je crée un projet » → deux
  actions, deux scénarios (ou un `Given` pour la précondition).
- **Surcharge de `Scenario Outline`** : ne paramètre que ce qui varie vraiment ;
  garde une ligne `Examples` lisible.
- **Détails d'implémentation dans `Then`** : « Then la ligne est insérée dans la
  table users » → préfère « Then le compte apparaît dans la liste des membres ».
- **Scénarios écrits en isolation** : valide-les avec la personne qui connaît le
  besoin avant de coder.

## Gherkin-comme-spec (ce projet n'exécute pas de runner BDD)

Ici Gherkin n'est jamais exécuté : le scénario sert de plan du test. Le mapping
est direct vers un test Rust :

```
Given  →  Arrange  (insérer en base, monter le Router axum)
When   →  Act      (oneshot d'une requête, ou appel d'une fonction de domaine)
Then   →  Assert   (fragment HTML, statut, en-tête HX-*, ou état du domaine)
```

Recopie le scénario en commentaire au-dessus du test (`// Scenario: …`) pour
garder la traçabilité comportement ↔ test. Squelettes complets axum/HTMX/sqlx
dans `rust-testing.md`.
