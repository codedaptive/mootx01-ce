// codechi:test zut
use super::*;
use std::path::Path;

/// No `destination-forbidden` row: on Unix every name that passes the
/// component checks joins to a direct child of `dir`, so no input reaches the
/// parent check on this platform (Swift's twin says the same of its branch).
#[test]
fn hostile_names_return_input_malformed() {
    for name in ["", ".", "..", "../escape", "a/b", "a\\b", "/absolute"] {
        assert_eq!(validate_file_name(name, Path::new("/granted")), Some("input-malformed".into()), "{name:?}");
    }
}
#[test]
fn direct_child_names_are_accepted() {
    for name in ["export.json", ".hidden", "a..b"] {
        assert_eq!(validate_file_name(name, Path::new("/granted")), None);
    }
}
