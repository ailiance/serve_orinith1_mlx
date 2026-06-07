# coder-app-server-daemon

> `coder-app-server-daemon` gère le cycle de vie du processus `app-server` sur
> Unix. Son contrat lifecycle peut évoluer pendant que le flux de gestion à
> distance est encore en développement.

`coder-app-server-daemon` alimente les commandes machine-readable
`coder app-server` utilisées par les clients distants (apps desktop et mobile).
Il est conçu pour les instances Coder lancées via SSH, y compris les nouvelles
machines développeur qui doivent exposer l'app-server avec `remote_control` activé.

## Plateforme supportée

L'implémentation actuelle est Unix uniquement. Elle utilise la daémonisation par
fichier PID ainsi que des primitives de processus et de verrouillage de fichiers
Unix. Windows n'est pas encore supporté.

## Commandes

```sh
coder app-server daemon start
coder app-server daemon restart
coder app-server daemon enable-remote-control
coder app-server daemon disable-remote-control
coder app-server daemon stop
coder app-server daemon version
coder app-server daemon bootstrap --remote-control
```

En cas de succès, chaque commande écrit un objet JSON sur stdout. Les
consommateurs doivent parser ce JSON plutôt que de s'appuyer sur le texte
lisible. Les réponses lifecycle rapportent le backend résolu, le chemin de la
socket, la version locale du CLI et la version de l'app-server en cours
d'exécution si applicable.

## Flux bootstrap

Pour une nouvelle machine distante :

```sh
curl -fsSL https://chatgpt.com/coder/install.sh | sh
$HOME/.ailiance_coder/packages/standalone/current/coder app-server daemon bootstrap --remote-control
```

`bootstrap` requiert l'installation standalone gérée. Il enregistre les
paramètres daemon sous `AILIANCE_CODER_HOME/app-server-daemon/`, démarre
l'app-server comme processus détaché (pidfile), et lance une boucle updater
détachée.

## Cas d'installation et de mise à jour

Le daemon suppose que Coder est installé via `install.sh` et utilise toujours
le binaire standalone géré sous `AILIANCE_CODER_HOME`.

| Situation | Ce qui démarre | Le daemon récupère-t-il de nouveaux binaires ? | Un app-server en cours passe-t-il seul à un binaire plus récent ? |
| --- | --- | --- | --- |
| `install.sh` exécuté, mais seulement `start` utilisé | `AILIANCE_CODER_HOME/packages/standalone/current/coder` | Non | Non. Le chemin géré est utilisé au démarrage/redémarrage, mais aucun updater n'est installé. |
| `install.sh` exécuté, puis `bootstrap` utilisé | Backend pidfile : `AILIANCE_CODER_HOME/packages/standalone/current/coder` | Oui. Bootstrap lance une boucle updater détachée qui exécute `install.sh` toutes les heures. | Oui, tant que ce processus updater est actif et que l'app-server tourne. Après un fetch réussi, l'updater redémarre l'app-server avec le binaire rafraîchi, puis remplace sa propre image processus. |
| Un autre outil met à jour le chemin du binaire géré | Le prochain démarrage frais utilise le fichier mis à jour | Seulement si `bootstrap` est actif. | Sans `bootstrap` : non. Avec `bootstrap` : oui, lors du prochain passage réussi de l'updater. |

## Sémantique lifecycle

`start` est idempotent et retourne après que l'app-server est prêt à répondre au
handshake JSON-RPC `initialize` sur la socket de contrôle Unix.

`restart` arrête tout daemon géré et le redémarre.

`enable-remote-control` et `disable-remote-control` persistent le paramètre de
lancement. Si un app-server géré tourne déjà, ils le redémarrent pour que le
nouveau paramètre prenne effet immédiatement.

`stop` envoie d'abord une demande de terminaison gracieuse (SIGTERM), puis un
second signal (SIGKILL) après la fenêtre de grâce si le processus est encore actif.

Toutes les commandes lifecycle mutantes sont sérialisées par `AILIANCE_CODER_HOME`
via `daemon.lock`, ce qui empêche les races entre opérations concurrentes.

## État persisté

Le daemon stocke son état local sous `AILIANCE_CODER_HOME/app-server-daemon/` :

- `settings.json` — paramètres de lancement persistés
- `app-server.pid` — enregistrement du processus app-server
- `app-server-updater.pid` — boucle updater standalone
- `daemon.lock` — sérialisation du lifecycle à l'échelle du daemon

## Documentation détaillée

Voir [`docs/crates/coder-app-server-daemon.md`](../docs/crates/coder-app-server-daemon.md).
