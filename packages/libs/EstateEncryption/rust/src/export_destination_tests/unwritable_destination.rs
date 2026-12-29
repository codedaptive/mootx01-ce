// codechi:test zut
//! Gates 4 and 5: a destination in a read-only directory is not created, and one under a
//! regular file is not checked; both are refused and create nothing.

use super::support::{
    check_attach_refusal, check_bytes_unchanged, check_entries_unchanged, check_still_plaintext,
    plaintext_source, KEY,
};
use crate::test_support::{entry_names, Scratch};
use crate::*;
#[cfg(unix)]
use std::path::PathBuf;

/// Restores a directory to mode `0o755` when dropped, so a test that locks a
/// directory can remove its scratch tree. Declared after the `Scratch` it lives in,
/// so it drops first.
#[cfg(unix)]
struct RestoreMode(PathBuf);

#[cfg(unix)]
impl Drop for RestoreMode {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
    }
}

/// A destination inside a read-only directory is refused with the create refusal,
/// and nothing is created (gate 4). The refusal is `could not be created` and not
/// `could not be checked`: the directory is readable, so the path can be checked
/// and the create is what fails. This runs as an ordinary user. A root process
/// ignores the mode, so the test would not be a refusal there.
#[cfg(unix)]
#[test]
fn a_destination_in_a_read_only_directory_is_refused_as_not_created() {
    use std::os::unix::fs::PermissionsExt;
    if skip_if_root(
        "a_destination_in_a_read_only_directory_is_refused_as_not_created",
        "a 0o555 directory does not stop root from creating in it, so this gate proves nothing as root",
    ) {
        return;
    }
    let scratch = Scratch::new("read-only-directory");
    let source = plaintext_source(scratch.path());
    let locked = scratch.path().join("locked");
    std::fs::create_dir(&locked).unwrap();
    let _restore = RestoreMode(locked.clone());
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    let dest = locked.join("export.sqlite");
    let source_before = std::fs::read(&source).unwrap();
    let locked_before = entry_names(&locked);

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, "the destination could not be created", &mut failures);
    check_entries_unchanged(&locked, &locked_before, &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A destination under a regular file is refused with the could-not-be-checked
/// refusal (gate 5). The path cannot be looked up, since `notes` is not a directory,
/// so the check cannot say whether anything is there. The export refuses and creates
/// nothing, and the file is left as it was.
#[test]
fn a_destination_under_a_regular_file_is_refused_as_not_checked() {
    let scratch = Scratch::new("under-a-file");
    let source = plaintext_source(scratch.path());
    let notes = scratch.path().join("notes");
    let note: &[u8] = b"not a directory\n";
    std::fs::write(&notes, note).unwrap();
    let dest = notes.join("export.sqlite");
    let source_before = std::fs::read(&source).unwrap();
    let entries_before = entry_names(scratch.path());

    let result = export_encrypted_copy(&source, &dest, &KEY);

    let mut failures = Vec::new();
    check_attach_refusal(&result, "the destination could not be checked", &mut failures);
    check_bytes_unchanged(&notes, note, &mut failures);
    check_bytes_unchanged(&source, &source_before, &mut failures);
    check_still_plaintext(&source, &mut failures);
    check_entries_unchanged(scratch.path(), &entries_before, &mut failures);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
