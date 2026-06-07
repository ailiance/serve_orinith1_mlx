# coder-arg0

Multiplexeur argv[0] (style busybox) pour le binaire Coder. Détecte le nom
sous lequel le binaire est invoqué (`argv[0]` ou `argv[1]`) et dispatche vers
le sous-programme approprié : `coder-linux-sandbox`, `apply_patch`,
`coder-fs-helper` ou `coder-execve-wrapper`. Si aucun alias n'est reconnu,
charge `~/.ailiance_coder/.env`, installe des symlinks (Unix) ou scripts batch
(Windows) dans un répertoire temporaire de session, et démarre le runtime
Tokio multi-thread avec une stack de 16 Mio.

Point d'entrée pour les binaires du workspace : `arg0_dispatch_or_else(main_fn)`.

Documentation détaillée : [`docs/crates/coder-arg0.md`](../docs/crates/coder-arg0.md)
