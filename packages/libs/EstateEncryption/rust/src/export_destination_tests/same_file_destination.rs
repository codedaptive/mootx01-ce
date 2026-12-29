// codechi:test zut
//! V1 to V3 and gates 2 and 3: a destination that names the source, by its own path, a
//! link, one of its siblings or a dot-segment spelling, is the same-file refusal.

use super::support::{
    check_attach_refusal, check_bytes_unchanged, check_entries_unchanged, check_still_plaintext,
    plaintext_source, wal_source_without_siblings, with_suffix, EXISTS, KEY, SAME_FILE,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;

/// V1. A destination spelled exactly as the source is refused before anything is
/// opened or created. Left alone, the export would ATTACH the source file as the
/// destination and could write over it. The source stays byte-identical and
/// plaintext, and the directory gains no `-wal` or `-shm`.
#[test]
fn destination_equal_to_source_is_refused_and_source_is_untouched() {
    let scratch = Scratch::new("same-path");
    let source = plaintext_source(scratch.path());
    let before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &source, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, SAME_FILE, &mut failures);
    check_bytes_unchanged(&source, &before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V2 (unix). A destination that is a symbolic link to the source is refused as the
/// source itself. The check follows the link and compares the file's device and
/// inode with the source's. The refusal removes nothing, so the link survives.
#[cfg(unix)]
#[test]
fn symlink_to_source_is_refused_and_the_link_and_source_survive() {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::new("symlink-to-source");
    let source = plaintext_source(scratch.path());
    let link = scratch.path().join("link.sqlite");
    symlink(&source, &link).unwrap();
    let before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &link, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, SAME_FILE, &mut failures);
    check_bytes_unchanged(&source, &before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    match std::fs::symlink_metadata(&link) {
        Ok(meta) if meta.file_type().is_symlink() => {}
        other => failures.push(format!("the symbolic link was not kept: {other:?}")),
    }
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// V3. A destination that is a hard link to the source has the source's bytes under
/// another name. On unix the device and inode match the source, so the link is
/// refused as the source itself. Elsewhere the same-file check compares paths
/// only, and the link's path is not the source's path. The link then fails the
/// existence check, so the expected text differs by platform. The source and the
/// link keep their bytes either way.
#[test]
fn hard_link_to_source_is_refused_and_source_is_untouched() {
    let scratch = Scratch::new("hard-link");
    let source = plaintext_source(scratch.path());
    let link = scratch.path().join("hard.sqlite");
    std::fs::hard_link(&source, &link).unwrap();
    let before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());
    let expected = if cfg!(unix) { SAME_FILE } else { EXISTS };

    let result = export_encrypted_copy(&source, &link, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, expected, &mut failures);
    check_bytes_unchanged(&source, &before, &mut failures);
    check_bytes_unchanged(&link, &before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Export a WAL source to its own sibling `<source><suffix>`, which is absent. The
/// source is named by a sibling path that does not exist, so the same-file check
/// must compare paths, not files. The export refuses with the same-file refusal, the
/// source keeps its bytes, and no sibling is created beside it.
fn refuses_a_destination_that_names_a_sibling_of_the_source(tag: &str, suffix: &str) {
    let scratch = Scratch::new(tag);
    let source = wal_source_without_siblings(scratch.path());
    let dest = with_suffix(&source, suffix);
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, SAME_FILE, &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The source's own `-wal` named as the destination is refused before the source is
/// opened, so no sibling of the source is created by the call.
#[test]
fn a_destination_naming_the_sources_wal_is_refused_and_no_sibling_is_created() {
    refuses_a_destination_that_names_a_sibling_of_the_source("source-wal", "-wal");
}

/// The source's own `-shm` named as the destination is refused (gate 2).
#[test]
fn a_destination_naming_the_sources_shm_is_refused_and_no_sibling_is_created() {
    refuses_a_destination_that_names_a_sibling_of_the_source("source-shm", "-shm");
}

/// The source's own `-journal` named as the destination is refused (gate 2).
#[test]
fn a_destination_naming_the_sources_journal_is_refused_and_no_sibling_is_created() {
    refuses_a_destination_that_names_a_sibling_of_the_source("source-journal", "-journal");
}

/// Dot-segment spellings of the source are refused. The spellings are built from the
/// absolute scratch path, so `./` and `sub/../` name the source without changing
/// where it is. The process working directory is shared by all tests, so a
/// working-directory-relative spelling is exercised by the CLI test instead.
#[test]
fn a_dot_segment_spelling_of_the_source_is_refused() {
    let scratch = Scratch::new("dot-segment-source");
    let source = plaintext_source(scratch.path());
    std::fs::create_dir(scratch.path().join("sub")).unwrap();
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());
    let spellings = [
        scratch.path().join(".").join("estate.sqlite"),
        scratch.path().join("sub").join("..").join("estate.sqlite"),
    ];

    let mut failures = Vec::new();
    for spelled in &spellings {
        let result = export_encrypted_copy(&source, spelled, &KEY);
        let mut step_failures = Vec::new();
        check_attach_refusal(&result, SAME_FILE, &mut step_failures);
        failures.extend(
            step_failures
                .into_iter()
                .map(|f| format!("{}: {f}", spelled.display())),
        );
    }
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A dot-segment spelling of the source's sibling is refused (gate 3). The sibling is
/// absent, so the spelling does not canonicalize, and the check resolves the parent
/// and compares the resulting path.
#[test]
fn a_dot_segment_spelling_of_a_sibling_of_the_source_is_refused() {
    let scratch = Scratch::new("dot-segment-sibling");
    let source = plaintext_source(scratch.path());
    std::fs::create_dir(scratch.path().join("sub")).unwrap();
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());
    let dest = scratch
        .path()
        .join("sub")
        .join("..")
        .join("estate.sqlite-wal");

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, SAME_FILE, &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
