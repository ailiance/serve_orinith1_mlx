# La double boucle TDD (outside-in) — détail

Référence pour les PHASES 2 & 3. Lis-la avant ta première boucle d'implémentation.

## Pourquoi deux boucles

Le BDD ne remplace pas le TDD : ils opèrent à deux niveaux de la pyramide de
tests qui coexistent.

- **Boucle externe** = test d'acceptation / d'intégration, issu d'un scénario
  Gherkin. On code **outside-in** : on part du comportement observable et on
  descend vers les détails au fur et à mesure des besoins.
- **Boucle interne** = tests unitaires. On code **inside-out** : on construit les
  briques internes une par une.

L'externe dit *quoi* livrer (et sert de critère « fini »). L'interne dit *comment*
le construire proprement. L'externe reste rouge tant que toutes les briques
internes ne sont pas là ; elle passe au vert = scénario livré.

## Le cycle détaillé

```
┌─────────────────── BOUCLE EXTERNE (acceptation) ───────────────────┐
│                                                                     │
│  1. ROUGE externe : écrire 1 test d'acceptation pour le scénario    │
│     Gherkin courant. Le lancer. Vérifier qu'il échoue POUR LA       │
│     BONNE RAISON.                                                   │
│                                                                     │
│   ┌──────────── BOUCLE INTERNE (unitaire) — répéter ────────────┐   │
│   │  2. ROUGE unit : plus petit test unitaire pour la prochaine  │   │
│   │     brique manquante.                                        │   │
│   │  3. VERT unit : minimum de code de prod pour le faire passer.│   │
│   │  4. REFACTOR : nettoyer, suite entière au vert.              │   │
│   └──────────────────────────────────────────────────────────────┘ │
│                                                                     │
│  5. VERT externe : relancer le test d'acceptation. Encore rouge ?   │
│     → diagnostiquer la brique manquante, retour boucle interne.     │
│  6. REFACTOR externe : nettoyer au-delà des modules, suite verte.   │
│                                                                     │
└── 7. Scénario suivant ──────────────────────────────────────────────┘
```

## Règles de discipline

1. **Jamais d'étape rouge sautée.** Voir le test échouer prouve qu'il teste
   vraiment quelque chose. Un test qui passe du premier coup est suspect.
2. **L'échec doit correspondre à l'intention.** Lis le message d'erreur : une
   `ImportError` ou une typo n'est pas un « vrai » rouge. Corrige jusqu'à obtenir
   l'échec attendu (assertion qui ne passe pas), *puis* code.
3. **Minimum de code au vert.** Écris juste ce qu'il faut pour passer le test
   courant. Pas de généralisation anticipée, pas de fonctionnalité « au cas où ».
4. **Un seul changement logique par cycle.** Un test, un comportement, un commit
   mental.
5. **Refactor seulement au vert.** On ne refactore jamais avec un test rouge ;
   sinon on ne sait plus si la casse vient du refactor ou d'un test manquant.
6. **Ne touche que du code couvert.** Modifier du code non testé = écrire d'abord
   le test qui le couvre.
7. **Reviens en arrière** si un refactor casse un test au lieu d'empiler des
   correctifs.
8. **Cadence des lancements** : test ciblé après chaque vert ; suite complète
   avant tout point de commit.

## Quand redescendre d'une couche

Pendant la boucle interne, un test peut te pousser vers une couche plus basse
(ex. le test du service révèle qu'il manque une méthode du repository). Tu
démarres alors un nouveau cycle rouge-vert-refactor à cette couche, puis tu
remontes : quand la raison de descendre est traitée, tu reviens à la couche
supérieure et tu relances ses tests.

## Anti-patterns à éviter

- Écrire toute l'implémentation d'un coup parce qu'on « voit » la solution, puis
  ajouter les tests après : ce n'est plus du TDD, et on rate les défauts de
  conception que le test-first révèle.
- Tester l'implémentation (méthodes privées, structure interne) plutôt que le
  comportement : le test devient fragile au moindre refactor.
- Laisser la boucle externe verte « par accident » sans avoir vu son rouge.
- Empiler plusieurs scénarios en parallèle : finis-en un complètement avant le
  suivant.

## Checklist par scénario

- [ ] Test d'acceptation écrit et vu **rouge pour la bonne raison**
- [ ] Briques construites via cycles unitaires rouge → vert → refactor
- [ ] Test d'acceptation **vert**
- [ ] Refactor effectué, **toute** la suite verte
- [ ] Aucun code de production non couvert par un test
