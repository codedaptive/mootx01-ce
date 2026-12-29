// codechi:test zit
use crate::resident::manifest_failure::ManifestFailure;
use crate::resident::manifest_failure_line::manifest_failure_line;

#[test]
fn a_pre_clear_read_failure_says_the_text_hashes_are_kept() {
    assert_eq!(
        manifest_failure_line(ManifestFailure::PreClearRead, &"The export manifest is not valid JSON"),
        "[vault-resident] export manifest unreadable; pre-clear keeps the text hashes: The export manifest is not valid JSON"
    );
}

#[test]
fn a_restart_read_failure_says_every_path_is_stampless() {
    assert_eq!(
        manifest_failure_line(ManifestFailure::RestartRead, &"permission denied"),
        "[vault-resident] export manifest unreadable; restart treats every path as stampless: permission denied"
    );
}

#[test]
fn a_pre_clear_merge_failure_names_the_pre_clear() {
    assert_eq!(
        manifest_failure_line(ManifestFailure::PreClearMerge, &"Cannot lock the export manifest"),
        "[vault-resident] export manifest pre-clear failed: Cannot lock the export manifest"
    );
}

#[test]
fn a_stamp_merge_failure_names_the_stamp() {
    assert_eq!(
        manifest_failure_line(ManifestFailure::StampMerge, &"Cannot replace the export manifest"),
        "[vault-resident] export manifest stamp failed: Cannot replace the export manifest"
    );
}
