//! Assembly test for scripts/release/package.sh.
//!
//! Verifies that the packaging script produces the canonical layout consumed by
//! install.sh and the install-context runtime. Helper binaries (rg, bwrap) are
//! stubbed — the script only assembles inputs, so this stays hermetic. The real
//! cross-compiled binary and per-target rg/bwrap are supplied by release.yml.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use anyhow::Result;
use tempfile::TempDir;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root should be resolvable")
}

fn tool_available(tool: &str) -> bool {
    Command::new(tool)
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn write_stub(path: &std::path::Path, body: &str) -> Result<()> {
    std::fs::write(path, body)?;
    let mut perms = std::fs::metadata(path)?.permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(path, perms)?;
    Ok(())
}

// Feature: Empaquetage des artefacts de release
//
// Scenario: package.sh produit le layout canonique + un checksum cohérent
//   Given un binaire ailiance_coder, un rg et un bwrap
//   When j'empaquette pour x86_64-unknown-linux-musl en version 0.1.0
//   Then la tarball contient bin/ailiance_coder, coder-path/rg,
//        coder-resources/bwrap et coder-package.json (version 0.1.0)
//   And le SHA256SUMS correspond à l'archive
#[test]
fn package_sh_produces_canonical_layout_and_checksum() -> Result<()> {
    if !tool_available("sh") || !tool_available("tar") {
        eprintln!("skipping: sh/tar unavailable");
        return Ok(());
    }
    // package.sh uses sha256sum specifically (not shasum).
    if Command::new("sha256sum").arg("--version").output().is_err() {
        eprintln!("skipping: sha256sum unavailable");
        return Ok(());
    }

    let package_sh = repo_root().join("scripts/release/package.sh");
    let bin = coder_utils_cargo_bin::cargo_bin("ailiance_coder")?;

    let work = TempDir::new()?;
    let rg = work.path().join("rg");
    let bwrap = work.path().join("bwrap");
    write_stub(&rg, "#!/bin/sh\necho rg\n")?;
    write_stub(&bwrap, "#!/bin/sh\necho bwrap\n")?;
    let out = work.path().join("out");
    std::fs::create_dir_all(&out)?;

    let target = "x86_64-unknown-linux-musl";
    let status = Command::new("sh")
        .arg(&package_sh)
        .args(["--target", target])
        .args(["--version", "0.1.0"])
        .arg("--bin")
        .arg(&bin)
        .arg("--rg")
        .arg(&rg)
        .arg("--bwrap")
        .arg(&bwrap)
        .arg("--out")
        .arg(&out)
        .status()?;
    assert!(status.success(), "package.sh should succeed");

    let archive = out.join(format!("ailiance-coder-{target}.tar.gz"));
    assert!(archive.is_file(), "archive {archive:?} should exist");

    let extract = work.path().join("extract");
    std::fs::create_dir_all(&extract)?;
    let untar = Command::new("tar")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(&extract)
        .status()?;
    assert!(untar.success(), "tar extraction should succeed");

    for relative in ["bin/ailiance_coder", "coder-path/rg", "coder-resources/bwrap"] {
        let path = extract.join(relative);
        assert!(path.is_file(), "{relative} should be present");
        let mode = std::fs::metadata(&path)?.permissions().mode();
        assert!(mode & 0o100 != 0, "{relative} should be executable");
    }

    let manifest = std::fs::read_to_string(extract.join("coder-package.json"))?;
    assert!(
        manifest.contains("\"version\": \"0.1.0\"") && manifest.contains(target),
        "manifest should record version and target: {manifest}"
    );

    // sha256sum -c, run from the output directory.
    let verify = Command::new("sha256sum")
        .arg("-c")
        .arg("ailiance-coder_SHA256SUMS")
        .current_dir(&out)
        .status()?;
    assert!(verify.success(), "checksum should verify");

    Ok(())
}
