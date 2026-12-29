// codechi:test zit
//! C1: `db mount`.

use std::path::Path;

use super::assertions::{assert_exit, assert_usage_error};
use super::commands::run;
use super::fixtures::{catalog_bytes, create_plaintext, default_location, mounted_in_file, remove_manifest, set_mounted};
use super::messages::refuse_unregistered_mount_for_db;
use super::scratch_tree::Scratch;

/// C1 row 2: a path given where a registered name belongs.
fn mount_selector_refusal(value: &str) -> String {
    format!("`db mount` takes a registered name; register '{value}' first with `mootx01 db register`.\n")
}

/// C1 row 5: the same text `db register` prints for a missing manifest.
fn no_manifest_message(directory: &Path) -> String {
    format!("no estate at {}: its estate.json is missing\n", directory.display())
}

// MARK: - C1: db mount

/// C1 row 1: a missing name is a usage error.
#[test]
fn c1_mount_without_a_name_is_a_usage_error() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let out = run(&s, &["db", "mount"]);
    assert_usage_error(&out, &["requires a value", "db mount"]);
}

/// C1 row 2: a path selector is refused before the registration check, and the
/// catalog is untouched.
#[test]
fn c1_mount_refuses_a_path_selector() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let value = s.databases().join("lab").display().to_string();
    let out = run(&s, &["db", "mount", &value]);
    assert_exit(&out, 1, "", &mount_selector_refusal(&value));
    assert_eq!(catalog_bytes(&s), before, "a refused db mount leaves the catalog unchanged");
}

/// C1 row 3: an unregistered name is refused and the catalog is untouched.
#[test]
fn c1_mount_refuses_an_unregistered_name() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let out = run(&s, &["db", "mount", "ghost"]);
    assert_exit(&out, 1, "", &refuse_unregistered_mount_for_db("ghost"));
    assert_eq!(catalog_bytes(&s), before, "a refused db mount leaves the catalog unchanged");
}

/// C1 row 4: the active estate is already mounted. Exit 0, the catalog is not
/// changed, and the message is the same one an already-mounted estate gets.
#[test]
fn c1_mount_of_the_active_estate_is_a_no_op() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let out = run(&s, &["db", "mount", "default"]);
    assert_exit(&out, 0, "Estate 'default' is already mounted.\n", "");
    assert_eq!(catalog_bytes(&s), before, "an already-mounted estate changes nothing in the catalog");
}

/// C1 row 4 before row 5: an estate already mounted is reported as such even when
/// its manifest is missing. The manifest check is not reached.
#[test]
fn c1_mount_of_an_already_mounted_estate_changes_nothing() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    set_mounted(&s, &["lab"]);
    remove_manifest(&s, "lab");
    let before = catalog_bytes(&s);
    let out = run(&s, &["db", "mount", "lab"]);
    assert_exit(&out, 0, "Estate 'lab' is already mounted.\n", "");
    assert_eq!(catalog_bytes(&s), before, "an already-mounted estate changes nothing in the catalog");
}

/// C1 row 5: a registered estate whose estate.json is missing is refused with the
/// `db register` text, and the catalog is untouched.
#[test]
fn c1_mount_refuses_an_estate_whose_manifest_is_missing() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    remove_manifest(&s, "work");
    let before = catalog_bytes(&s);
    let out = run(&s, &["db", "mount", "work"]);
    assert_exit(&out, 1, "", &no_manifest_message(&s.estate_dir("work")));
    assert_eq!(catalog_bytes(&s), before, "a refused db mount leaves the catalog unchanged");
}

/// C1 row 6 and C3: the mount succeeds, the catalog lists the estate as mounted,
/// and `db list` shows the `(mounted)` marker on its row.
#[test]
fn c1_mount_records_the_estate_and_db_list_marks_it() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let out = run(&s, &["db", "mount", "work"]);
    assert_exit(
        &out,
        0,
        "Mounted estate 'work'. A running resident serves it from its next start.\n",
        "",
    );
    assert_eq!(mounted_in_file(&s), ["work"], "the catalog now lists work as mounted");
    let list = run(&s, &["db", "list"]);
    let loc = default_location(&s);
    assert_exit(
        &list,
        0,
        &format!(
            "Estates (default location {loc}):\n  default (active)  {loc}/default\n  work (mounted)  {loc}/work\n"
        ),
        "",
    );
}
