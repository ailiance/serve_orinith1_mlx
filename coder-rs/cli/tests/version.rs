use anyhow::Result;
use predicates::str::contains;
use std::path::Path;
use tempfile::TempDir;

fn coder_command(coder_home: &Path) -> Result<assert_cmd::Command> {
    let mut cmd = assert_cmd::Command::new(coder_utils_cargo_bin::cargo_bin("ailiance_coder")?);
    cmd.env("AILIANCE_CODER_HOME", coder_home);
    Ok(cmd)
}

// Feature: Versioning de release
//
// `version = "0.0.0"` dans le workspace est le **sentinel de build de dev**
// (`LOCAL_DEV_BUILD_VERSION`, core/src/config/mod.rs). Tant qu'il vaut 0.0.0, les
// identifiants sont stockés en *fichier* plutôt que dans le keyring système
// (confort de dev). La vraie version (0.1.0, …) est **injectée au build de
// release** (recette de packaging / release.yml depuis le tag `rust-v<ver>`),
// jamais figée dans Cargo.toml. Ce test verrouille l'invariant côté dev :
//
// Scenario: Un build de dev conserve le sentinel de version
//   Given le binaire ailiance_coder compilé sans injection de version (dev)
//   When j'exécute "ailiance_coder --version"
//   Then la sortie contient "0.0.0"
#[test]
fn dev_build_reports_source_sentinel_version() -> Result<()> {
    let coder_home = TempDir::new()?;

    coder_command(coder_home.path())?
        .arg("--version")
        .assert()
        .success()
        .stdout(contains("0.0.0"));

    Ok(())
}
