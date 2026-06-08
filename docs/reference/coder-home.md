# Référence — `~/.ailiance_coder/` (CODER_HOME)

Référence technique **dev/ops** du répertoire personnel d'`ailiance_coder`. Décrit
le contenu, le rôle, la sensibilité et la gestion (reset, sauvegarde, portabilité)
de chaque élément. Pour le détail d'implémentation, voir les docs de crates
[`coder-utils-home-dir`](../../coder-rs/docs/crates/coder-utils-home-dir.md),
[`coder-config`](../../coder-rs/docs/crates/coder-config.md) et
[`coder-state`](../../coder-rs/docs/crates/coder-state.md).

## Résolution du répertoire

- **Variable** : `AILIANCE_CODER_HOME`. Si définie, le chemin **doit exister** et
  être un répertoire. Sinon, défaut = **`~/.ailiance_coder`**. Résolution :
  `find_coder_home()` ([utils/home-dir/src/lib.rs](../../coder-rs/utils/home-dir/src/lib.rs)).
- **Override des bases SQLite** : `AILIANCE_CODER_SQLITE_HOME` déplace uniquement
  les bases `*.sqlite` hors du home (utile pour un disque rapide ou éphémère)
  ([state/src/lib.rs](../../coder-rs/state/src/lib.rs)).

## Vue d'ensemble

| Élément | Rôle | Sensibilité |
|---|---|---|
| `config.toml` | Configuration principale (provider, modèle, projets, skills…) | moyenne (peut contenir des chemins/réglages) |
| `auth.json` | Identifiants API stockés en clair (mode *file*) | **élevée — secret** |
| `proxy/ca.key`, `proxy/ca.pem` | Autorité de certification du proxy MITM | **critique — clé privée** |
| `state_5.sqlite` | État applicatif (threads, sessions, métadonnées) | moyenne |
| `logs_2.sqlite` | Journaux structurés | faible |
| `goals_1.sqlite` | Suivi d'objectifs | faible |
| `memories_1.sqlite` | Mémoire persistante inter-sessions | moyenne |
| `sessions/AAAA/…` | Rollouts de conversation (JSONL) | moyenne (contenu des échanges) |
| `history.jsonl` | Historique de saisie | faible |
| `skills/` | Catalogue de skills (`.system` + utilisateur) | faible |
| `version.json` | Cache de la dernière version connue (check d'update) | nulle |
| `installation_id` | Identifiant d'installation anonyme | faible |
| `packages/standalone/` | Layout d'installation (releases + lien `current`) | faible |
| `shell_snapshots/`, `tmp/`, caches arg0 | Caches runtime régénérables | nulle |

## Détail par catégorie

### Configuration — `config.toml`

Fichier TOML unique (`CONFIG_TOML_FILE`, [config/src/lib.rs:34](../../coder-rs/config/src/lib.rs#L34))
décrivant : `model`/`model_provider` (racine), `[model_providers.<id>]`, `[projects."<path>"]`
(trust, sandbox, approbations), `[skills]`, `[features]`, etc. Édité **sans écrasement**
(préservation des commentaires) par les helpers `toml_edit` du workspace. Le wizard
de configuration écrit ici (cf. [plan wizard](../plans/wizard-config-ailiance-coder.md)).

> **Rappel d'invariant** : tant que la version compilée vaut le sentinel `0.0.0`
> (build de dev), les identifiants sont stockés en **fichier** (`auth.json`) plutôt
> que dans le keyring système.

### Identifiants — `auth.json`

Stocke les jetons/clés (`OPENAI_API_KEY`, jetons OAuth) quand le mode de stockage
est *file*. **Secret** : permissions restreintes attendues, à exclure de toute
sauvegarde non chiffrée et de tout partage. Géré par `coder-login`.

### Réseau — `proxy/`

Matériel de l'autorité de certification du proxy MITM : `proxy/ca.pem` (certificat)
et `proxy/ca.key` (**clé privée**). **Critique** : la clé permet de forger des
certificats de confiance ; permissions `0o600`, jamais commitée ni copiée en clair.
Régénérable (supprimer `proxy/` recrée une CA au prochain lancement, au prix de la
ré-acceptation du certificat).

### Bases de données SQLite

Quatre bases (mode WAL → fichiers compagnons `-wal` et `-shm` transitoires) :

- `state_5.sqlite` — état applicatif (threads, sessions, métadonnées).
- `logs_2.sqlite` — journaux structurés.
- `goals_1.sqlite` — suivi d'objectifs.
- `memories_1.sqlite` — mémoire persistante inter-sessions.

Le suffixe numérique est une **version de schéma** (migrations) — ne pas le modifier
à la main. Déplaçables via `AILIANCE_CODER_SQLITE_HOME`. Détail :
[`coder-state`](../../coder-rs/docs/crates/coder-state.md).

### Sessions — `sessions/AAAA/…`

Rollouts de conversation au format **JSONL**, rangés par année (`sessions/<AAAA>/…`).
Contiennent le déroulé des échanges ; sensibilité = celle des conversations.

### Skills — `skills/`

Catalogue de skills : `skills/.system` (skills système bundlés) + skills utilisateur.
Le catalogue ailiance versionné et les racines configurables (`skills.catalog_roots`)
sont décrits dans le [plan wizard](../plans/wizard-config-ailiance-coder.md) et le
volet catalogue de la [distribution](../plans/distribution-mise-en-oeuvre-ailiance.md).

### Métadonnées & caches

- `history.jsonl` — historique de saisie (faible sensibilité).
- `installation_id` — identifiant d'installation anonyme.
- `version.json` — cache de la dernière version publiée (check d'update au
  démarrage) ; régénéré automatiquement.
- `packages/standalone/` — layout d'installation standalone : `releases/<ver>-<target>/`
  + lien symbolique `current` (cf. [`install.sh`](../../scripts/install/install.sh)).
- `shell_snapshots/`, `tmp/`, caches arg0 — **régénérables**, supprimables sans perte.

## Sécurité

- **Secrets** : `auth.json` (clés API) et `proxy/ca.key` (clé privée CA) sont les
  éléments critiques. Permissions restrictives, jamais en clair dans une sauvegarde
  partagée ni dans un dépôt.
- **Données personnelles** : `sessions/`, `memories_1.sqlite` contiennent du contenu
  conversationnel.

## Reset, sauvegarde, portabilité

- **Reset complet** : supprimer `~/.ailiance_coder/` réinitialise tout (config,
  bases, sessions, CA, identifiants). Re-configuration nécessaire au prochain lancement.
- **Reset ciblé** : supprimer une base `*.sqlite` (+ `-wal`/`-shm`) la recrée vide ;
  supprimer `proxy/` régénère la CA ; supprimer les caches (`shell_snapshots/`, `tmp/`)
  est sans conséquence.
- **Sauvegarde** : sauvegarder `config.toml`, `skills/`, et les bases `*.sqlite` suffit
  à préserver réglages + mémoire. **Exclure** `auth.json` et `proxy/ca.key` des
  sauvegardes non chiffrées.
- **Portabilité multi-machine** : `config.toml` et `skills/` sont portables ;
  `auth.json`, `proxy/`, `installation_id` et les bases sont **propres à la machine**
  (à ne pas copier tels quels).
