# coder-process-hardening

> Durcissement de processus pré-`main` : désactivation des core dumps, blocage
> de l'attachement de débogueur (`ptrace` / `PT_DENY_ATTACH`), et suppression
> des variables d'environnement dangereuses (`LD_*`, `DYLD_*`) sur Linux,
> macOS, FreeBSD, OpenBSD et Windows.

- **Couche** : 0 (feuille) · **Type** : lib
- **Dépend de** (interne) : aucune
- **Utilisée par** : `coder-linux-sandbox`, `coder-responses-api-proxy`

📖 Documentation détaillée : [docs/crates/coder-process-hardening.md](../docs/crates/coder-process-hardening.md)
