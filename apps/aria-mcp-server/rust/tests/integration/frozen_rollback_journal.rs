// codechi:test zit
//! ARIA_MCP_SERVER_SPEC S-11: a frozen rollback-journal estate stays unchanged.

use std::path::Path;

use crate::support::{run_aria_mcp, snapshot, Mootx01Env, Scratch, FROZEN, LIVE};

#[test]
fn frozen_rollback_journal_estate_keeps_its_main_file() {
    let scratch = Scratch::new();
    let estate = scratch.0.join("est").join("x");
    let estate_argument = estate.to_str().expect("UTF-8 scratch path");
    let live = run_aria_mcp(&scratch, &["--db", estate_argument], Mootx01Env::Inherited, LIVE);
    assert_eq!(live.status.code(), Some(0), "premise: live provisioning: {}", String::from_utf8_lossy(&live.stderr));

    let database = genius_locus_kit::EstateRecord::new("x", &estate).database_path();
    let connection = persistence_kit::sqlite_open_v2(&database, Default::default())
        .expect("premise: initialize SQLite")
        .expect("premise: open database");
    connection.execute_batch("PRAGMA journal_mode=DELETE;").expect("premise: switch to rollback journal");
    connection.close().expect("premise: close database");
    let header = std::fs::read(&database).expect("premise: read database");
    assert_eq!(header.get(18..20), Some(&[1, 1][..]), "premise: rollback-journal header");
    for suffix in ["-wal", "-journal"] {
        let mut sidecar = database.as_os_str().to_os_string();
        sidecar.push(suffix);
        assert!(!Path::new(&sidecar).exists(), "premise: sidecar {sidecar:?} is absent");
    }

    let before = snapshot(&scratch.0);
    let output = run_aria_mcp(&scratch, &["--db", estate_argument], Mootx01Env::Inherited, FROZEN);
    let after = snapshot(&scratch.0);
    let added: Vec<_> = after.keys().filter(|path| !before.contains_key(*path)).collect();
    let removed: Vec<_> = before.keys().filter(|path| !after.contains_key(*path)).collect();
    let changed: Vec<_> = before.keys().filter(|path| after.contains_key(*path) && before.get(*path) != after.get(*path)).collect();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(added.is_empty() && removed.is_empty() && changed.is_empty(),
        "frozen run changed scratch: added {added:?}, removed {removed:?}, changed {changed:?}; stderr: {stderr}");
    let after_header = std::fs::read(&database).expect("read database after frozen run");
    assert_eq!(after_header.get(18..20), Some(&[1, 1][..]), "stderr: {stderr}");
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(stderr.contains("aria-mcp: estate 'x' [Transient]"), "stderr: {stderr}");
}
