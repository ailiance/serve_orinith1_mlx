//! Contract tests for the distribution channel.
//!
//! `scripts/release/targets.txt` is the single source of truth for release
//! targets, shared by `scripts/install/install.sh` and (later)
//! `.github/workflows/release.yml`. These tests lock that the installer stays in
//! sync with the manifest and free of legacy Codex/OpenAI tokens.

use std::collections::BTreeSet;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    // CARGO_MANIFEST_DIR = <repo>/coder-rs/cli
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root should be resolvable")
}

fn read_repo_file(relative: &str) -> String {
    let path = repo_root().join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// Targets declared in the single source of truth (comments/blanks ignored).
fn declared_targets() -> BTreeSet<String> {
    read_repo_file("scripts/release/targets.txt")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// `vendor_target="<triple>"` assignments found in install.sh.
fn install_sh_targets(install_sh: &str) -> BTreeSet<String> {
    install_sh
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("vendor_target=\"")
                .and_then(|rest| rest.strip_suffix('"'))
                .map(str::to_owned)
        })
        .collect()
}

/// `- target: <triple>` entries from the release.yml build matrix.
fn release_yml_targets(release_yml: &str) -> BTreeSet<String> {
    release_yml
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("- target:")
                .map(|rest| rest.trim().to_owned())
        })
        .collect()
}

// Feature: Cohérence des cibles de distribution
//
// Scenario: install.sh couvre exactement les cibles Unix de targets.txt
//   Given la liste des cibles de release (source unique)
//   When on compare aux vendor_target d'install.sh
//   Then les deux ensembles (hors Windows) sont identiques
#[test]
fn install_sh_targets_match_release_manifest() {
    let declared = declared_targets();
    assert!(
        !declared.is_empty(),
        "targets.txt ne doit pas être vide"
    );

    let unix_expected: BTreeSet<String> = declared
        .iter()
        .filter(|target| !target.contains("windows"))
        .cloned()
        .collect();

    let install_sh = read_repo_file("scripts/install/install.sh");
    assert_eq!(
        install_sh_targets(&install_sh),
        unix_expected,
        "install.sh doit gérer exactement les cibles Unix de targets.txt"
    );
}

// Scenario: aucune référence héritée openai/codex ne subsiste dans install.sh
#[test]
fn install_sh_has_no_legacy_tokens() {
    let install_sh = read_repo_file("scripts/install/install.sh");
    for token in [
        "openai/codex",
        "openai/coder",
        "CODEX_",
        "codex-package",
        "codex-path",
        "codex-resources",
        "chatgpt.com",
        "/.codex",
    ] {
        assert!(
            !install_sh.contains(token),
            "install.sh contient encore le token hérité {token:?}"
        );
    }
}

// Scenario: install.sh référence les noms d'asset du contrat
#[test]
fn install_sh_uses_contract_asset_names() {
    let install_sh = read_repo_file("scripts/install/install.sh");
    assert!(
        install_sh.contains("ailiance-coder-$vendor_target.tar.gz"),
        "install.sh doit télécharger ailiance-coder-<target>.tar.gz"
    );
    assert!(
        install_sh.contains("ailiance-coder_SHA256SUMS"),
        "install.sh doit lire ailiance-coder_SHA256SUMS"
    );
}

// Scenario: la matrice de release.yml couvre exactement les cibles de targets.txt
//   Given la liste des cibles de release (source unique)
//   When on compare à la matrice du workflow release.yml
//   Then les deux ensembles (toutes plateformes) sont identiques
#[test]
fn release_workflow_matrix_matches_release_manifest() {
    let declared = declared_targets();
    let release_yml = read_repo_file(".github/workflows/release.yml");
    assert_eq!(
        release_yml_targets(&release_yml),
        declared,
        "la matrice de release.yml doit couvrir exactement targets.txt"
    );
}
