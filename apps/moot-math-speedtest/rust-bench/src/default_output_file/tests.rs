// codechi:test zit
use super::*;

/// The single-file benches (ml, catalog, fdc) default to a named file in
/// the same dated folder.
#[test]
fn places_single_file_benches_in_the_dated_folder() {
    let p = default_output_file("2026-10-15", "test-hw", "fdc-rust.json");
    assert_eq!(p.file_name().unwrap(), "fdc-rust.json");
    assert_eq!(p.parent().unwrap(), default_output_dir("2026-10-15", "test-hw"));
}
