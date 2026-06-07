# coder-app-server-test-client

Outil de test en ligne de commande pour exercer le protocole JSON-RPC de
l'app-server (stdio ou WebSocket TCP).

## Démarrage rapide

Depuis la racine du dépôt `coder-rs` :

```bash
# 1) Compiler le binaire coder
cargo build -p coder-cli --bin coder

# 2) Démarrer l'app-server en arrière-plan (WebSocket)
cargo run -p coder-app-server-test-client -- \
  --coder-bin ./target/debug/coder \
  serve --listen ws://127.0.0.1:4222 --kill

# 3) Appeler l'app-server (par défaut ws://127.0.0.1:4222)
cargo run -p coder-app-server-test-client -- model-list
```

## Observer le trafic entrant brut

Initialiser une connexion puis afficher chaque message JSON-RPC entrant jusqu'à
`Ctrl+C` :

```bash
cargo run -p coder-app-server-test-client -- watch
```

## Tester le comportement de rejointe de thread

Construire et démarrer un app-server avec les commandes ci-dessus. Le log est
écrit dans `/tmp/coder-app-server-test-client/app-server.log`.

### 1) Obtenir un identifiant de thread

Créer au moins un thread, puis lister :

```bash
cargo run -p coder-app-server-test-client -- send-message-v2 "seed thread"
cargo run -p coder-app-server-test-client -- thread-list --limit 5
```

### 2) Rejoindre pendant un tour en cours (deux terminaux)

Terminal A :
```bash
cargo run --bin coder-app-server-test-client -- \
  resume-message-v2 <THREAD_ID> "répondre avec une documentation complète sur Rust core"
```

Terminal B (pendant que A streame encore) :
```bash
cargo run --bin coder-app-server-test-client -- thread-resume <THREAD_ID>
```

## Tester les approbations de commandes

```bash
# Déclencher une demande d'approbation de commande
cargo run -p coder-app-server-test-client -- \
  --coder-bin ./target/debug/coder trigger-cmd-approval

# Tester les approbations multiples (fork zsh)
cargo run -p coder-app-server-test-client -- \
  --coder-bin ./target/debug/coder \
  trigger-zsh-fork-multi-cmd-approval --min-approvals 2
```

## Documentation détaillée

Voir [`docs/crates/coder-app-server-test-client.md`](../docs/crates/coder-app-server-test-client.md).
