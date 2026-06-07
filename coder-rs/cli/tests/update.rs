use anyhow::Result;
use predicates::str::contains;
use std::path::Path;
use tempfile::TempDir;

fn coder_command(coder_home: &Path) -> Result<assert_cmd::Command> {
    let mut cmd = assert_cmd::Command::new(coder_utils_cargo_bin::cargo_bin("ailiance_coder")?);
    cmd.env("AILIANCE_CODER_HOME", coder_home);
    Ok(cmd)
}

#[cfg(debug_assertions)]
#[tokio::test]
async fn update_does_not_start_interactive_prompt() -> Result<()> {
    let coder_home = TempDir::new()?;

    coder_command(coder_home.path())?
        .arg("update")
        .assert()
        .failure()
        .stderr(contains(
            "`ailiance_coder update` is not available in debug builds",
        ));

    Ok(())
}
