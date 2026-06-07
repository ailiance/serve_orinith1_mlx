# coder-test-binary-support

Infrastructure de test pour les binaires de test du workspace. Fournit
`configure_test_binary_dispatch` — à appeler depuis un constructeur statique
(`ctor`) — qui configure le dispatch argv[0] dans un répertoire
`AILIANCE_CODER_HOME` temporaire isolé et retourne un `TestBinaryDispatchGuard`
qui maintient les alias en vie pour toute la durée des tests.

Cette crate est compilée uniquement pour les binaires de test (`test = false`
dans `Cargo.toml`) et ne contient aucun test propre.

Documentation détaillée : [`docs/crates/coder-test-binary-support.md`](../docs/crates/coder-test-binary-support.md)
