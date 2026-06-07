# coder-external-agent-sessions

Import de sessions d'agents externes (Claude.ai, Codex CLI, etc.) au format
JSONL dans l'environnement coder : détection, conversion en `RolloutItem` du
protocole, et suivi des imports par registre SHA-256.

Documentation détaillée : [`../docs/crates/coder-external-agent-sessions.md`](../docs/crates/coder-external-agent-sessions.md)

## Responsabilités

- **Détection** : parcours de `<external_agent_home>/projects/` — fichiers
  `.jsonl` récents (< 30 jours), non encore importés à leur version courante.
- **Lecture / résumé** : analyse streaming pour extraire `cwd`, titre et
  `latest_timestamp` sans charger tout le fichier en mémoire.
- **Export** : conversion complète des messages en séquence de `RolloutItem`
  (turns, messages, marqueur `<EXTERNAL SESSION IMPORTED>`, estimation de
  tokens).
- **Ledger** : registre JSON persisté dans
  `<coder_home>/external_agent_session_imports.json`, indexé par chemin
  canonique + SHA-256 du contenu (re-détection automatique après modification).

## API publique

| Symbole | Rôle |
|---------|------|
| `detect_recent_sessions` | Découverte des sessions éligibles (max 50, triées par timestamp) |
| `summarize_session` | Résumé streaming d'un fichier `.jsonl` |
| `load_session_for_import` | Chargement complet et conversion en `RolloutItem` |
| `prepare_pending_session_imports` | Orchestration avec validation de détection |
| `prepare_validated_session_imports` | Orchestration sans validation (confiance implicite) |
| `has_current_session_been_imported` | Test d'idempotence via le ledger |
| `record_imported_session` | Enregistrement d'un import dans le ledger |
| `SessionSummary` | Résultat de `summarize_session` |
| `ExternalAgentSessionMigration` | Session candidate (path, cwd, title) |
| `PendingSessionImport` | Session prête à l'import |

## Dépendances internes

- `coder-protocol` — types de rollout (`RolloutItem`, `EventMsg`, `ThreadId`)
- `coder-utils-output-truncation` — estimation de tokens

## Crates dépendantes

- `coder-app-server`
