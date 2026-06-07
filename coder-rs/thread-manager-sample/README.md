# coder-thread-manager-sample

Binaire d'exemple autonome qui instancie un `ThreadManager` Coder via
`coder-core-api`, soumet un tour utilisateur et imprime les notifications
mappées en JSON délimité par des sauts de ligne (newline-delimited JSON).

Ce programme illustre l'utilisation minimale de la façade `coder-core-api` :
il constitue à la fois un exemple d'intégration et un test de non-régression
de la surface publique.

## Utilisation

```sh
# Prompt en argument
cargo run -p coder-thread-manager-sample -- "Say hello"

# Choisir un modèle spécifique
cargo run -p coder-thread-manager-sample -- --model gpt-4.1 "Say hello"

# Prompt via stdin
printf 'Say hello\n' | cargo run -p coder-thread-manager-sample
```

## Comportement

- Démarre un thread Coder éphémère (analytics désactivé, profil read-only,
  `agent_max_depth = 1`).
- Soumet le prompt comme `Op::UserInput`.
- Lit la boucle d'événements et imprime sur stdout les `ServerNotification`
  correspondant aux événements de contenu (items, commandes, patches, etc.) en
  JSON, un objet par ligne.
- Toute demande d'approbation (exec, patch, permissions, dynamic tool call)
  provoque une erreur immédiate — ce binaire n'est pas interactif.
- Arrête proprement le thread après `TurnComplete`.

## Contrainte de dépendance

Ce binaire n'a qu'**une seule dépendance Coder** : `coder-core-api`. Toute
nouvelle surface doit être ajoutée à la façade, pas en dépendance directe ici.

## Documentation détaillée

Voir [`docs/crates/coder-thread-manager-sample.md`](../docs/crates/coder-thread-manager-sample.md).
