# coder-app-server-client

Couche 23 — Façade client unifiée vers le runtime app-server, utilisée par les
surfaces CLI (`coder-exec`, `coder-tui`).

| | |
|---|---|
| **Crate** | `coder-app-server-client` |
| **Couche** | 23 |
| **Type** | lib |

## Rôle

Fournit deux transports interchangeables derrière une API commune :

- **In-process** (`InProcessAppServerClient`) : démarre un runtime
  `coder-app-server` dans le même processus via des canaux `mpsc` bornés.
- **Distant** (`RemoteAppServerClient`) : connexion WebSocket TCP ou socket Unix
  avec handshake initialize/initialized JSON-RPC.

Les deux transports sont unifiés derrière les enums `AppServerClient` et
`AppServerRequestHandle`.

## Modules

| Module | Rôle |
|--------|------|
| `lib.rs` | Types publics, façade in-process, backpressure lossless/best-effort, `legacy_core` |
| `remote` | Transport WebSocket/UDS, routing JSON-RPC |

## Backpressure

Les événements sont classifiés en deux catégories :

- **Lossless** (transcription : `AgentMessageDelta`, `ItemCompleted`,
  `TurnCompleted`, etc.) — envoi bloquant, jamais abandonnés.
- **Best-effort** (progression, état) — `try_send`, abandonnés sous charge avec
  émission d'un marker `Lagged`.

Les `ServerRequest` abandonnées sont automatiquement rejetées (code `-32001`)
pour éviter le blocage des flux d'approbation.

## Sécurité

Le token d'authentification Bearer n'est transmis que sur `wss://` ou
`ws://` loopback. Tout URL `ws://` non-loopback avec token est rejeté avec
`InvalidInput`.

## Shutdown

`shutdown()` attend jusqu'à 5 s la fin de la tâche worker, puis abort.
`event_rx` est droppé avant l'envoi de la commande shutdown pour éviter un
blocage sur les `send().await` lossless.

## Documentation détaillée

Voir [`docs/crates/coder-app-server-client.md`](../docs/crates/coder-app-server-client.md).
