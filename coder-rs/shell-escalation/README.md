# coder-shell-escalation

> Protocole Unix de *shell-escalation* : un shell patché intercepte chaque
> `execve(2)` et délègue la décision (exécuter, escalader ou refuser) à un
> serveur via un descripteur de fichier partagé (`AILIANCE_CODER_ESCALATE_SOCKET`).
> Fournit la bibliothèque du protocole et le binaire `coder-execve-wrapper`.

- **Couche** : 4 · **Type** : lib + bin (codex-execve-wrapper)
- **Dépend de** (interne) : coder-protocol, coder-utils-absolute-path
- **Utilisée par** : coder-core, coder-arg0

📖 Documentation détaillée : [docs/crates/coder-shell-escalation.md](../docs/crates/coder-shell-escalation.md)
