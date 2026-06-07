# coder-realtime-webrtc

> Abstraction cross-plateforme pour une session WebRTC audio temps réel :
> crée une offre SDP, applique la réponse du serveur, et publie les
> événements de connexion et de niveau audio local — uniquement fonctionnelle
> sur macOS (la crate retourne `UnsupportedPlatform` sur les autres OS).

| | |
|---|---|
| **Couche** | 0 (feuille — aucune dépendance interne) |
| **Type** | lib |
| **Édition / version** | workspace |
| **Doctests** | désactivés (`doctest = false`) |
| **Tests** | désactivés (`test = false` dans `[lib]`) |

---

## 1. Rôle et responsabilité

`coder-realtime-webrtc` encapsule la complexité du protocole WebRTC derrière
une API synchrone/asynchrone minimale :

1. **Démarrage de session** : `RealtimeWebrtcSession::start()` crée un
   `PeerConnection` macOS (via `libwebrtc`), ajoute un transceiver audio
   bidirectionnel, génère une offre SDP et retourne `StartedRealtimeWebrtcSession`
   contenant l'offre, un handle de contrôle et un canal d'événements.
2. **Application de la réponse** : `RealtimeWebrtcSessionHandle::apply_answer_sdp`
   envoie la réponse SDP au worker WebRTC qui l'applique sur la
   `PeerConnection`.
3. **Événements** : le canal `mpsc::Receiver<RealtimeWebrtcEvent>` informe
   l'appelant des transitions (`Connected`, `LocalAudioLevel`, `Closed`,
   `Failed`).
4. **Niveau audio local** : une tâche Tokio scrute les stats WebRTC toutes
   les 200 ms et émet `LocalAudioLevel(u16)` ; l'appelant peut aussi lire
   `local_audio_peak()` via un `Arc<AtomicU16>` partagé.

**Frontières** : la crate ne gère pas la signalisation réseau (envoi de
l'offre au serveur, réception de la réponse) — c'est à la charge de
`coder-tui`. Elle est **macOS uniquement** ; sur toute autre plateforme,
`start()` et `apply_answer_sdp()` retournent immédiatement
`Err(UnsupportedPlatform)`.

## 2. Position architecturale

- **Dépendances internes** (crates du workspace) : **aucune** (crate feuille).
- **Dépendances externes notables** :
  - `thiserror` — dérivation de `Error` sur `RealtimeWebrtcError`.
  - `tokio` (feature `rt-multi-thread`) — runtime Tokio dédié dans le
    worker thread, tâche de polling audio.
  - `libwebrtc` version `0.3.26` (dépendance conditionnelle
    `target_os = "macos"`, source git `juberti-oai/rust-sdks`) —
    `PeerConnectionFactory`, `PeerConnection`, `SessionDescription`,
    `RtpTransceiver`, `RtcStats`, etc.
- **Crates dépendantes** (qui l'utilisent) : `coder-tui`.

## 3. Structure interne (modules)

| Module | Visibilité | Responsabilité |
|--------|-----------|----------------|
| `lib.rs` (racine) | — | Types publics (`RealtimeWebrtcError`, `RealtimeWebrtcEvent`, `StartedRealtimeWebrtcSession`, `RealtimeWebrtcSessionHandle`, `RealtimeWebrtcSession`), implémentations cross-plateforme avec branches `#[cfg]`. |
| `native` | `pub(crate)` (`#[cfg(target_os = "macos")]`) | Toute la logique macOS : thread worker, runtime Tokio dédié, création de `PeerConnection`, gestion de commandes via `mpsc`, polling audio. Expose `StartedSession` et `SessionHandle` au `lib.rs`. |

## 4. Inventaire complet (pub + privé)

### 4.1 Types (structs / enums / traits / impls)

| Symbole | Visibilité | Module | Rôle |
|---------|-----------|--------|------|
| `enum RealtimeWebrtcError` | **pub** | racine | `Message(String)` (erreur générique avec description), `UnsupportedPlatform` (OS non macOS). Dérive `Debug, thiserror::Error`. |
| `enum RealtimeWebrtcEvent` | **pub** | racine | Événements émis sur le canal : `Connected`, `LocalAudioLevel(u16)`, `Closed`, `Failed(String)`. Dérive `Debug, Clone, PartialEq, Eq`. |
| `type Result<T>` | **pub** | racine | Alias de `std::result::Result<T, RealtimeWebrtcError>`. |
| `struct StartedRealtimeWebrtcSession` | **pub** | racine | Résultat de `start()` : `offer_sdp: String`, `handle: RealtimeWebrtcSessionHandle`, `events: mpsc::Receiver<RealtimeWebrtcEvent>`. |
| `struct RealtimeWebrtcSessionHandle` | **pub** | racine | Handle de contrôle : champ `inner: native::SessionHandle` (`#[cfg(macos)]`) + `local_audio_peak: Arc<AtomicU16>`. |
| `impl fmt::Debug for RealtimeWebrtcSessionHandle` | **pub** | racine | Implémentation manuelle (opaque — `finish_non_exhaustive`). |
| `impl RealtimeWebrtcSessionHandle` | **pub** | racine | `apply_answer_sdp`, `close`, `local_audio_peak`. |
| `struct RealtimeWebrtcSession` | **pub** | racine | Type sans champ servant de namespace pour `start()`. |
| `impl RealtimeWebrtcSession` | **pub** | racine | Méthode `start()`. |
| `enum Command` | privé | `native` | `ApplyAnswer { answer_sdp: String, reply: mpsc::Sender<Result<()>> }`, `Close`. Commandes envoyées depuis `SessionHandle` vers le worker. |
| `struct StartedSession` | `pub(crate)` | `native` | Résultat interne de `native::start()` : `offer_sdp: String`, `handle: SessionHandle`, `events: mpsc::Receiver<RealtimeWebrtcEvent>`. |
| `struct SessionHandle` | `pub(crate)` | `native` | Handle interne : `command_tx: mpsc::Sender<Command>`. |
| `impl SessionHandle` | `pub(crate)` | `native` | `apply_answer_sdp`, `close`. |

### 4.2 Fonctions et méthodes

| Signature | Visibilité | Module | Rôle |
|-----------|-----------|--------|------|
| `RealtimeWebrtcSession::start() -> Result<StartedRealtimeWebrtcSession>` | **pub** | racine | Sur macOS : appelle `native::start()` et enveloppe le résultat. Sur les autres OS : `Err(UnsupportedPlatform)`. |
| `RealtimeWebrtcSessionHandle::apply_answer_sdp(&self, answer_sdp: String) -> Result<()>` | **pub** | racine | Sur macOS : délègue à `inner.apply_answer_sdp`. Sur les autres OS : `Err(UnsupportedPlatform)`. |
| `RealtimeWebrtcSessionHandle::close(&self)` | **pub** | racine | Sur macOS : délègue à `inner.close()`. No-op sur les autres OS. |
| `RealtimeWebrtcSessionHandle::local_audio_peak(&self) -> Arc<AtomicU16>` | **pub** | racine | Clone et retourne le `Arc<AtomicU16>` partagé du niveau audio local. |
| `SessionHandle::apply_answer_sdp(&self, answer_sdp: String) -> Result<()>` | `pub(crate)` | `native` | Envoie `Command::ApplyAnswer` sur le canal et attend la réponse synchrone via `reply_rx.recv()`. |
| `SessionHandle::close(&self)` | `pub(crate)` | `native` | Envoie `Command::Close` sur le canal (best-effort, ignore l'erreur). |
| `native::start() -> Result<StartedSession>` | `pub(crate)` | `native` | Crée les canaux `mpsc`, spawne le thread worker, attend l'offre SDP via `offer_rx.recv()`. |
| `worker_main(command_rx, events_tx, offer_tx)` | privé | `native` | Corps du thread worker : crée un runtime Tokio multi-thread, appelle `create_peer_connection_and_offer`, boucle sur les commandes. |
| `create_peer_connection_and_offer() -> Result<(PeerConnection, String)>` | privé `async` | `native` | Crée la `PeerConnection` via `PeerConnectionFactory::with_platform_adm`, ajoute le transceiver audio `SendRecv`, crée et retourne l'offre SDP locale. |
| `apply_answer(peer_connection: &PeerConnection, answer_sdp: String) -> Result<()>` | privé `async` | `native` | Parse la réponse SDP et appelle `set_remote_description`. |
| `message_error(prefix: &str, err: impl Display) -> RealtimeWebrtcError` | privé | `native` | Formate `"{prefix}: {err}"` en `RealtimeWebrtcError::Message`. |
| `start_local_audio_level_task(runtime: &Runtime, peer_connection: PeerConnection, events_tx: mpsc::Sender<RealtimeWebrtcEvent>)` | privé | `native` | Lance une tâche Tokio qui poll `local_audio_level` toutes les 200 ms jusqu'à déconnexion ou échec. |
| `local_audio_level(peer_connection: &PeerConnection) -> Option<u16>` | privé `async` | `native` | Lit les `RtcStats`, cherche une `MediaSource` audio et retourne le niveau via `audio_level_to_peak`. |
| `audio_level_to_peak(audio_level: f64) -> u16` | privé | `native` | Convertit un niveau audio `[0.0, 1.0]` en `u16` : `clamp * i16::MAX`, arrondi au plus proche. |

### 4.3 Constantes / statiques

Aucune constante ou variable statique définie dans cette crate.

### 4.4 API publique exportée (`pub use`)

Aucun `pub use` — tous les types publics sont définis directement dans
`lib.rs`.

## 5. Diagramme d'architecture (modules & relations)

```mermaid
graph TD
    subgraph crate["crate coder_realtime_webrtc (lib.rs)"]
        TYPES["RealtimeWebrtcError\nRealtimeWebrtcEvent\nResult-T\nStartedRealtimeWebrtcSession"]
        SESSION["RealtimeWebrtcSession\n::start()"]
        HANDLE["RealtimeWebrtcSessionHandle\napply_answer_sdp / close\nlocal_audio_peak"]
    end

    subgraph modnative["mod native (cfg macos, pub crate)"]
        NSTART["start() → StartedSession"]
        WORKER["worker_main\n(thread dédié)"]
        PCOFFER["create_peer_connection_and_offer\n(async)"]
        ANSWER["apply_answer (async)"]
        AUDIO["start_local_audio_level_task\nlocal_audio_level\naudio_level_to_peak"]
        SHANDLE["SessionHandle\napply_answer_sdp / close"]
        CMD["enum Command\nApplyAnswer / Close"]

        NSTART --> WORKER
        WORKER --> PCOFFER
        WORKER --> ANSWER
        WORKER --> SHANDLE
        SHANDLE --> CMD
        WORKER --> AUDIO
    end

    SESSION -->|"cfg(macos)"| NSTART
    HANDLE -->|"cfg(macos) inner"| SHANDLE

    NSTART -.->|"libwebrtc"| LWR["libwebrtc (macos only)"]
    WORKER -.->|"tokio Runtime"| TOKIO["tokio rt-multi-thread"]
```

## 6. Diagramme de flux (démarrage de session et cycle de vie)

```mermaid
flowchart TD
    A["RealtimeWebrtcSession::start()"] --> B{"cfg(macos) ?"}
    B -->|"non"| Z0["Err UnsupportedPlatform"]
    B -->|"oui"| C["native::start()"]
    C --> D["Créer canaux mpsc\ncommand / events / offer"]
    D --> E["thread::spawn — worker_main"]
    E --> F["tokio Runtime::build()"]
    F -->|"Err"| Z1["offer_tx.send(Err)\nevents_tx.send(Failed)"]
    F -->|"Ok(runtime)"| G["runtime.block_on(create_peer_connection_and_offer)"]
    G -->|"Err"| Z2["offer_tx.send(Err)\nevents_tx.send(Failed)"]
    G -->|"Ok(pc, sdp)"| H["offer_tx.send(Ok(sdp))"]
    H --> I["boucle sur command_rx"]
    I --> J{"Command ?"}
    J -->|"ApplyAnswer"| K["runtime.block_on(apply_answer)"]
    K -->|"Ok"| L["events_tx.send(Connected)\nstart_local_audio_level_task"]
    K --> M["reply.send(result)"]
    J -->|"Close"| N["peer_connection.close()\nevents_tx.send(Closed)\nreturn"]
    I -->|"canal fermé"| N

    C --> O["offer_rx.recv() → Ok(offer_sdp)"]
    O --> P["StartedRealtimeWebrtcSession { offer_sdp, handle, events }"]
```

## 7. Diagramme de séquence (négociation SDP complète)

```mermaid
sequenceDiagram
    participant TUI as "coder-tui"
    participant Session as "RealtimeWebrtcSession"
    participant Native as "mod native (worker thread)"
    participant WebRTC as "libwebrtc PeerConnection"
    participant Events as "mpsc events channel"

    TUI->>Session: start()
    Session->>Native: native::start()
    Native->>Native: thread::spawn(worker_main)
    Native->>WebRTC: PeerConnectionFactory::with_platform_adm()
    Native->>WebRTC: create_peer_connection()
    Native->>WebRTC: add_transceiver_for_media(Audio, SendRecv)
    Native->>WebRTC: create_offer(...)
    Native->>WebRTC: set_local_description(offer)
    WebRTC-->>Native: Ok(offer_sdp)
    Native-->>Session: offer_sdp via offer_rx
    Session-->>TUI: Ok(StartedRealtimeWebrtcSession)

    TUI->>TUI: envoie offer_sdp au serveur de signalisation
    TUI->>Session: handle.apply_answer_sdp(answer_sdp)
    Session->>Native: Command::ApplyAnswer
    Native->>WebRTC: SessionDescription::parse(answer_sdp)
    Native->>WebRTC: set_remote_description(answer)
    WebRTC-->>Native: Ok(())
    Native->>Events: RealtimeWebrtcEvent::Connected
    Native->>Native: start_local_audio_level_task (200ms poll)
    Events-->>TUI: Connected

    loop "toutes les 200ms"
        Native->>WebRTC: get_stats()
        WebRTC-->>Native: RtcStats::MediaSource audio_level
        Native->>Events: LocalAudioLevel(u16)
        Events-->>TUI: LocalAudioLevel(peak)
    end

    TUI->>Session: handle.close()
    Session->>Native: Command::Close
    Native->>WebRTC: peer_connection.close()
    Native->>Events: RealtimeWebrtcEvent::Closed
```

## 8. Points d'attention

- **macOS uniquement** : la dépendance `libwebrtc` est conditionnelle à
  `target_os = "macos"`. Sur Linux, Windows et les autres plateformes,
  toutes les méthodes actives retournent `Err(UnsupportedPlatform)` ou
  sont des no-ops. Le champ `inner` de `RealtimeWebrtcSessionHandle`
  n'existe pas en dehors de macOS (`#[cfg(target_os = "macos")]`).
- **Source git non publiée** : `libwebrtc` est tiré depuis
  `github.com/juberti-oai/rust-sdks` à un commit précis (`e2d1d1d…`).
  Ce n'est pas une crate crates.io ; les mises à jour nécessitent un
  changement de `rev` dans `Cargo.toml`.
- **Thread worker dédié + runtime Tokio propre** : `worker_main` crée
  son propre `tokio::runtime::Builder::new_multi_thread()`. Ce runtime est
  distinct de celui de l'appelant, ce qui isole les tâches WebRTC mais
  consomme un pool de threads supplémentaire.
- **Tests désactivés** (`test = false` dans `[lib]`) : impossible d'écrire
  des tests unitaires dans cette crate tels quels — `libwebrtc` nécessite
  un vrai matériel audio macOS. Toute vérification passe nécessairement
  par des tests d'intégration manuels.
- **`local_audio_peak: Arc<AtomicU16>`** : mis à zéro à la construction,
  jamais mis à jour dans le code actuel de `lib.rs` (la mise à jour se fait
  via le canal d'événements `LocalAudioLevel`, pas via l'atomique). L'atomique
  est exposé pour permettre un accès lock-free au dernier pic connu, mais
  la synchronisation entre le canal et l'atomique est à la charge de
  l'appelant (`coder-tui`).
- **`audio_level_to_peak`** : le cast `as u16` après arrondi est sûr car
  la valeur est clampée à `[0.0, i16::MAX as f64]` avant le cast — pas de
  risque de dépassement.
- **Aucun `unsafe`** dans le code propre à cette crate. `libwebrtc` peut
  en contenir en interne (FFI vers la bibliothèque WebRTC C++), mais cela
  reste dans la dépendance externe.
