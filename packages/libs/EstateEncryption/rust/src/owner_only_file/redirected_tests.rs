// codechi:test zut
use super::redirected::redirected;

fn wide(path: &str) -> Vec<u16> {
    path.encode_utf16().collect()
}

fn paths_redirected(named: &str, final_path: &str) -> bool {
    redirected(0, &wide(named), &wide(final_path))
}

#[test]
fn equal_paths_are_not_redirected() {
    assert!(!paths_redirected(r"\\?\C:\estates\a\db.key", r"\\?\C:\estates\a\db.key"));
}

#[test]
fn reparse_bit_at_the_named_path_is_redirected() {
    // A link opened as itself reports the path named: only the bit shows it.
    let path = wide(r"\\?\C:\estates\db.key");
    assert!(redirected(0x400, &path, &path));
}

#[test]
fn reparse_bit_among_other_bits_is_redirected() {
    let path = wide(r"\\?\C:\estates\db.key");
    assert!(redirected(0x0000_0410, &path, &path));
}

#[test]
fn attributes_without_the_reparse_bit_are_not_redirected() {
    let path = wide(r"\\?\C:\estates\db.key");
    assert!(!redirected(0x0000_0010 | 0x0000_0020, &path, &path));
}

#[test]
fn ascii_case_difference_is_not_redirected() {
    assert!(!paths_redirected(r"\\?\C:\ESTATES\a\DB.KEY", r"\\?\c:\estates\A\db.key"));
}

#[test]
fn non_ascii_case_difference_is_redirected() {
    assert!(paths_redirected(r"\\?\C:\estates\É\db.key", r"\\?\C:\estates\é\db.key"));
}

#[test]
fn one_trailing_backslash_on_either_side_is_not_redirected() {
    assert!(!paths_redirected(r"\\?\C:\estates\a\", r"\\?\C:\estates\a"));
    assert!(!paths_redirected(r"\\?\C:\estates\a", r"\\?\C:\estates\a\"));
}

#[test]
fn two_trailing_backslashes_are_redirected() {
    assert!(paths_redirected(r"\\?\C:\estates\a\\", r"\\?\C:\estates\a"));
}

#[test]
fn identical_drive_roots_are_not_redirected() {
    assert!(!paths_redirected(r"\\?\C:\", r"\\?\C:\"));
}

#[test]
fn drive_root_backslash_is_not_ignored() {
    assert!(paths_redirected(r"\\?\C:\", r"\\?\C:"));
    assert!(paths_redirected(r"\\?\C:", r"\\?\C:\"));
}

#[test]
fn different_middle_component_is_redirected() {
    assert!(paths_redirected(r"\\?\C:\estates\a\db.key", r"\\?\C:\elsewhere\a\db.key"));
}
