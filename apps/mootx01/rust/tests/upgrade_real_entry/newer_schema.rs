// codechi:test rit
//! A LocusKit ledger stamped newer than this build is refused at the `schema`
//! step: stdout carries the step's line, stderr the typed step failure, whose
//! text says what clears it and carries no rerun advice (a rerun of this binary
//! cannot clear it), and no later step runs.

use super::support::{create_plaintext_estate, describe, run, Scratch, ESTATE};

/// The typed step failures the run wrote to stderr. A failure's text may span
/// lines; each failure starts a line with `upgrade estate step `.
fn typed_failures(stderr: &str) -> Vec<&str> {
    stderr.lines().filter(|line| line.starts_with("upgrade estate step ")).collect()
}

/// A ledger stamped one version above this build's schema is the newer-estate
/// refusal. The run exits non-zero at the `schema` step; the typed failure keeps
/// the refusal's own advice and carries no rerun advice; no later step runs (no
/// models manifest ships beside the test build's binary, so the model-package
/// step, when it runs, prints `model packages: no models manifest`); and the
/// ledger is unchanged. Real binary subprocesses (create, upgrade).
#[test]
fn upgrade_real_entry_refuses_a_newer_schema_without_rerun_advice() {
    let s = Scratch::new();
    create_plaintext_estate(&s);
    let newer = locus_kit::schema::SCHEMA_VERSION + 1;
    {
        let connection = persistence_kit::sqlite_open_v2(s.database(), rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed")
            .expect("setup: open the plaintext estate");
        let changed = connection.execute(r#"UPDATE "_storagekit_migrations" SET "version" = ?1 WHERE "kit_id" = ?2"#,
            rusqlite::params![newer, locus_kit::schema::KIT_ID]).expect("setup: stamp the ledger");
        assert_eq!(changed, 1, "setup: the estate has a LocusKit ledger row");
    }

    let out = run(&s, &["upgrade", "--backfill-only", "--db", ESTATE]);
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_ne!(out.status.code(), Some(0), "a refused schema fails the upgrade:\n{}", describe(&out));
    let refusal = format!("refused: this estate is at LocusKit schema {newer}.");
    assert!(stdout.contains(&format!("  ✗ schema upgrade {refusal}")), "stdout carries the schema line:\n{}", describe(&out));
    let typed = typed_failures(&stderr);
    assert_eq!(typed, [format!("upgrade estate step schema failed: {refusal}")], "one typed failure, naming the schema step:\n{}", describe(&out));
    assert!(stderr.trim_end().ends_with("a newer estate needs a newer build."),
        "the typed failure ends with the refusal's own advice:\n{}", describe(&out));
    assert!(!stderr.contains("Run `mootx01 upgrade` to retry."), "no rerun advice for a schema a rerun cannot clear:\n{}", describe(&out));
    assert!(!stdout.contains("matrix records prepared") && !stdout.contains("model packages: "),
        "no step after the schema step runs:\n{}", describe(&out));
    let connection = persistence_kit::sqlite_open_v2(s.database(), rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("reopen the estate");
    let stored: i32 = connection.query_row(r#"SELECT "version" FROM "_storagekit_migrations" WHERE "kit_id" = ?1"#,
        [locus_kit::schema::KIT_ID], |row| row.get(0)).expect("read the ledger");
    assert_eq!(stored, newer, "nothing was changed");
}
