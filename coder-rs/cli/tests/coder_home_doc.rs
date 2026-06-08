//! Anti-drift guard for docs/reference/coder-home.md (CODER_HOME reference).
//!
//! Every known home entry must be documented, and the SQLite database filenames
//! quoted in the doc must still match the `coder-state` constants — so a schema
//! version bump (e.g. state_5 -> state_6) forces a doc update.

use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root should be resolvable")
}

fn read_repo_file(relative: &str) -> String {
    let path = repo_root().join(relative);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

// Feature: Documentation exhaustive de CODER_HOME
//
// Scenario: Chaque entrée connue du home est documentée
#[test]
fn coder_home_doc_covers_known_entries() {
    let doc = read_repo_file("docs/reference/coder-home.md");
    for entry in [
        "AILIANCE_CODER_HOME",
        "AILIANCE_CODER_SQLITE_HOME",
        "config.toml",
        "auth.json",
        "proxy/ca.key",
        "proxy/ca.pem",
        "sessions/",
        "history.jsonl",
        "installation_id",
        "version.json",
        "skills/",
        "packages/standalone",
    ] {
        assert!(
            doc.contains(entry),
            "coder-home.md doit documenter l'entrée {entry:?}"
        );
    }
}

// Scenario: Les noms de bases documentés correspondent à coder-state
#[test]
fn documented_sqlite_db_filenames_match_coder_state() {
    let state_lib = read_repo_file("coder-rs/state/src/lib.rs");
    let doc = read_repo_file("docs/reference/coder-home.md");

    let mut checked = 0;
    for line in state_lib.lines() {
        if line.contains("_DB_FILENAME") && line.contains(".sqlite") {
            // e.g. pub const STATE_DB_FILENAME: &str = "state_5.sqlite";
            let filename = line
                .split('"')
                .nth(1)
                .expect("DB_FILENAME line should quote a filename");
            assert!(
                doc.contains(filename),
                "coder-home.md doit documenter la base {filename:?} (déclarée dans coder-state)"
            );
            checked += 1;
        }
    }
    assert!(
        checked >= 4,
        "attendu au moins 4 bases SQLite déclarées dans coder-state, trouvé {checked}"
    );
}
