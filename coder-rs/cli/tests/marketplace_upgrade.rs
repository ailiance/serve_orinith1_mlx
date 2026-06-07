use anyhow::Result;
use predicates::str::contains;
use std::path::Path;
use tempfile::TempDir;

fn coder_command(coder_home: &Path) -> Result<assert_cmd::Command> {
    let mut cmd = assert_cmd::Command::new(coder_utils_cargo_bin::cargo_bin("ailiance_coder")?);
    cmd.env("AILIANCE_CODER_HOME", coder_home);
    Ok(cmd)
}

#[tokio::test]
async fn marketplace_upgrade_runs_under_plugin() -> Result<()> {
    let coder_home = TempDir::new()?;

    coder_command(coder_home.path())?
        .args(["plugin", "marketplace", "upgrade"])
        .assert()
        .success()
        .stdout(contains("No configured Git marketplaces to upgrade."));

    Ok(())
}

#[tokio::test]
async fn marketplace_upgrade_no_longer_runs_at_top_level() -> Result<()> {
    let coder_home = TempDir::new()?;

    coder_command(coder_home.path())?
        .args(["marketplace", "upgrade"])
        .assert()
        .failure()
        .stderr(contains("unrecognized subcommand 'upgrade'"));

    Ok(())
}
