# coder-utils-sandbox-summary

Fonctions de formatage textuel des politiques de sandbox et des profils de
permissions Coder. Produit les chaînes lisibles affichées dans la TUI et les
journaux de démarrage (ex. `"workspace-write [workdir, /tmp, $TMPDIR]"`).

Expose également `create_config_summary_entries` qui agrège modèle,
fournisseur, politique d'approbation, sandbox et paramètres de raisonnement
en une liste de paires clé/valeur prête à l'affichage.

Documentation détaillée : [`docs/crates/coder-utils-sandbox-summary.md`](../../docs/crates/coder-utils-sandbox-summary.md)
