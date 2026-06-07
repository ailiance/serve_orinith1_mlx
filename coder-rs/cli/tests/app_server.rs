use std::path::Path;

use anyhow::Result;
use predicates::str::contains;
use tempfile::TempDir;

fn coder_command(coder_home: &Path) -> Result<assert_cmd::Command> {
    let mut cmd = assert_cmd::Command::new(coder_utils_cargo_bin::cargo_bin("ailiance_coder")?);
    cmd.env("AILIANCE_CODER_HOME", coder_home);
    Ok(cmd)
}

#[test]
fn strict_config_rejects_unknown_config_fields_for_app_server() -> Result<()> {
    let coder_home = TempDir::new()?;
    std::fs::write(
        coder_home.path().join("config.toml"),
        r#"
foo = "bar"
"#,
    )?;

    let mut cmd = coder_command(coder_home.path())?;
    cmd.args(["app-server", "--strict-config", "--listen", "off"])
        .assert()
        .failure()
        .stderr(contains("unknown configuration field"));

    Ok(())
}
