// codechi:test rit
//! `install` refuses a `db.key` it cannot use beside a stale plaintext declaration,
//! and does not replace it from its backup record.

use super::install_refusal_setup::{
    install_to_exit_or_stale_line, stale_declaration_beside_a_differing_key,
};
use super::scratch::{backup_folder, set_mode, snapshot, Scratch};

/// An unreadable `db.key` (mode 0000) beside a stale plaintext declaration is
/// refused by `install`, not replaced from its backup record. The run exits 1 at
/// the refusal, before the stale-replaced line, and names `db.key` on stderr. The
/// key file keeps its bytes and the backup record is unchanged. Root reads a mode-0000 file, so the test is skipped under root.
#[test]
fn install_refuses_an_unreadable_key_beside_a_stale_declaration() {
    // SAFETY: geteuid has no preconditions; root reads a mode-0000 file regardless.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped: root reads a mode-0000 db.key, so the unreadable case cannot be set up");
        return;
    }
    let s = Scratch::new();
    let (saved, differing, records) = stale_declaration_beside_a_differing_key(&s);
    set_mode(&s.default_key_path(), 0o000);

    let run = install_to_exit_or_stale_line(&s);
    // The owner's read access comes back before any assertion.
    set_mode(&s.default_key_path(), 0o600);

    assert_eq!(
        run.status.code(),
        Some(1),
        "install refuses an unreadable db.key with exit 1\nstdout:\n{:#?}\nstderr:\n{}",
        run.stdout,
        run.stderr
    );
    assert!(
        !run.stopped_at_stale_line,
        "install does not reach the stale-replaced line:\n{:#?}",
        run.stdout
    );
    assert!(run.stderr.contains("db.key"), "stderr names db.key:\n{}", run.stderr);
    assert!(
        run.stderr.contains("the key file cannot be read"),
        "stderr reports EstateEncryption's refusal:\n{}",
        run.stderr
    );
    assert!(
        !run.stderr.contains("db.key was unusable. It was replaced"),
        "the refusal must not print the unusable-key notice:\n{}",
        run.stderr
    );
    for key in [&saved, &differing] {
        let hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
        for representation in [
            hex.clone(),
            hex.to_uppercase(),
            format!("{key:?}"),
            format!("{key:x?}"),
            String::from_utf8_lossy(key).into_owned(),
        ] {
            assert!(!run.stderr.contains(&representation), "stderr must not expose key bytes:\n{}", run.stderr);
        }
    }
    assert_eq!(
        std::fs::read(s.default_key_path()).expect("db.key is still beside the estate"),
        differing,
        "db.key keeps the bytes it held"
    );
    assert_eq!(snapshot(&backup_folder(&s)), records, "the backup record is unchanged");
    assert!(!s.default_estate_dir().join("estate.json").exists(), "the stale declaration is gone and no encrypted one was written");
}

/// Negative control: a readable `db.key` whose bytes differ from its backup record
/// is refused by `install` with exit 1, and the refusal names `db.key` on stderr.
/// Load already refuses a mismatch, so this is green today and must stay green
/// when the unreadable case is fixed.
#[test]
fn install_refuses_a_readable_differing_key_beside_a_stale_declaration() {
    let s = Scratch::new();
    let (_saved, differing, records) = stale_declaration_beside_a_differing_key(&s);

    let run = install_to_exit_or_stale_line(&s);

    assert_eq!(
        run.status.code(),
        Some(1),
        "install refuses a differing db.key with exit 1\nstdout:\n{:#?}\nstderr:\n{}",
        run.stdout,
        run.stderr
    );
    assert!(
        !run.stopped_at_stale_line,
        "install does not reach the stale-replaced line:\n{:#?}",
        run.stdout
    );
    assert!(run.stderr.contains("db.key"), "stderr names db.key:\n{}", run.stderr);
    assert_eq!(
        std::fs::read(s.default_key_path()).expect("db.key is still beside the estate"),
        differing,
        "db.key keeps the bytes it held"
    );
    assert_eq!(snapshot(&backup_folder(&s)), records, "the backup record is unchanged");
    assert!(!s.default_estate_dir().join("estate.json").exists(), "the stale declaration is gone and no encrypted one was written");
}
