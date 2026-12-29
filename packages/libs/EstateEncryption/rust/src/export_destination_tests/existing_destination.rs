// codechi:test zut
//! V4 to V8 and V10: anything already at the destination or at one of its siblings is
//! the already-exists refusal, and is kept.

use super::support::{
    check_attach_refusal, check_bytes_unchanged, check_entries_unchanged, check_still_plaintext,
    plaintext_source, with_suffix, EXISTS, KEY,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;

/// V4. An existing plaintext SQLite database at the destination is refused. The
/// export must not ATTACH it, checkpoint over it, or remove it. Its bytes stay as
/// they were, and so does the source.
#[test]
fn existing_plaintext_database_destination_is_refused_and_kept() {
    let scratch = Scratch::new("existing-plaintext");
    let source = plaintext_source(scratch.path());
    let dest = scratch.path().join("existing.sqlite");
    let conn = sqlite_open_v2(&dest, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .unwrap();
    conn.execute_batch("CREATE TABLE keep (a TEXT); INSERT INTO keep VALUES ('k');")
        .unwrap();
    drop(conn);
    assert_eq!(
        detect_estate_file_state(&dest),
        EstateFileState::Plaintext,
        "the destination fixture must be a plaintext database"
    );
    let dest_before = std::fs::read(&dest).unwrap();
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, EXISTS, &mut failures);
    check_bytes_unchanged(&dest, &dest_before, &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V5. An existing encrypted database at the destination is refused, and the
/// refusal leaves its ciphertext as it was. The fixture is a copy made by a
/// successful export, so the destination is a real estate, not a stub. A failed
/// attempt here would otherwise run `sqlcipher_export` into a populated copy and
/// then remove it.
#[test]
fn existing_encrypted_database_destination_is_refused_and_kept() {
    let scratch = Scratch::new("existing-ciphertext");
    let source = plaintext_source(scratch.path());
    let dest = scratch.path().join("encrypted.sqlite");
    export_encrypted_copy(&source, &dest, &KEY).expect("the fixture export must succeed");
    assert_eq!(
        detect_estate_file_state(&dest),
        EstateFileState::Ciphertext,
        "the destination fixture must be ciphertext"
    );
    let dest_before = std::fs::read(&dest).unwrap();
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, EXISTS, &mut failures);
    check_bytes_unchanged(&dest, &dest_before, &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V6. A text file at the destination is refused and kept, whatever its content.
/// A file of any content is something the call did not create, so it is never
/// read as a database and never removed.
#[test]
fn existing_text_file_destination_is_refused_and_kept() {
    let scratch = Scratch::new("existing-text");
    let source = plaintext_source(scratch.path());
    let dest = scratch.path().join("export.sqlite");
    let note: &[u8] = b"these are notes, not an estate\n";
    std::fs::write(&dest, note).unwrap();
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, EXISTS, &mut failures);
    check_bytes_unchanged(&dest, note, &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V7. A directory at the destination is refused and kept, with the entries inside
/// it. Removal of a directory is not attempted, so a sentinel file inside it is the
/// check that the directory itself was not emptied or replaced.
#[test]
fn existing_directory_destination_is_refused_and_kept() {
    let scratch = Scratch::new("existing-directory");
    let source = plaintext_source(scratch.path());
    let dest = scratch.path().join("export.sqlite");
    std::fs::create_dir(&dest).unwrap();
    let sentinel = dest.join("keep.txt");
    std::fs::write(&sentinel, b"keep").unwrap();
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, EXISTS, &mut failures);
    if !dest.is_dir() {
        failures.push(format!("{} is no longer a directory", dest.display()));
    }
    check_bytes_unchanged(&sentinel, b"keep", &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V8 (unix). A dangling symbolic link at the destination is refused as an existing
/// entry. Its target must stay absent: SQLite would otherwise open the link, create
/// the target through it, and export there. The link survives, because the refusal
/// removes nothing.
#[cfg(unix)]
#[test]
fn dangling_symlink_destination_is_refused_and_its_target_stays_absent() {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::new("dangling-link");
    let source = plaintext_source(scratch.path());
    let target = scratch.path().join("missing-target.sqlite");
    let link = scratch.path().join("export.sqlite");
    symlink(&target, &link).unwrap();
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &link, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, EXISTS, &mut failures);
    match std::fs::symlink_metadata(&link) {
        Ok(meta) if meta.file_type().is_symlink() => {}
        other => failures.push(format!("the dangling link was not kept: {other:?}")),
    }
    if std::fs::symlink_metadata(&target).is_ok() {
        failures.push(format!(
            "{} was created through the link",
            target.display()
        ));
    }
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A regular file at `<dest>-<suffix>` that was there before the call, with the
/// destination absent. The export refuses with the already-exists refusal before it
/// opens the source or creates anything. The sibling keeps its bytes, the destination
/// is not created, and the directory keeps its entries. A regular-file `-wal` or
/// `-journal` beside a zero-length database is what SQLite deletes during an ATTACH,
/// so this refusal is what keeps the file.
fn refuses_a_stale_sibling_beside_an_absent_destination(tag: &str, suffix: &str) {
    let scratch = Scratch::new(tag);
    let source = plaintext_source(scratch.path());
    let dest = scratch.path().join("export.sqlite");
    let sibling = with_suffix(&dest, suffix);
    let stale: &[u8] = b"stale sibling bytes\n";
    std::fs::write(&sibling, stale).unwrap();
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, EXISTS, &mut failures);
    check_bytes_unchanged(&sibling, stale, &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A stale regular-file `-wal` beside an absent destination is refused (V10).
#[test]
fn stale_wal_file_beside_an_absent_destination_is_refused() {
    refuses_a_stale_sibling_beside_an_absent_destination("stale-wal", "-wal");
}

/// A stale regular-file `-journal` beside an absent destination is refused (V10).
#[test]
fn stale_journal_file_beside_an_absent_destination_is_refused() {
    refuses_a_stale_sibling_beside_an_absent_destination("stale-journal", "-journal");
}

/// A stale regular-file `-shm` beside an absent destination is refused (V10). The
/// shared helper gives the same refusal for `-wal` and `-journal`.
#[test]
fn stale_shm_file_beside_an_absent_destination_is_refused() {
    refuses_a_stale_sibling_beside_an_absent_destination("stale-shm", "-shm");
}
