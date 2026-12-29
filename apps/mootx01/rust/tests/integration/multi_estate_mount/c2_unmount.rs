// codechi:test zit
//! C2: `db unmount`.

use super::assertions::{assert_exit, assert_usage_error};
use super::commands::run;
use super::fixtures::{catalog_bytes, create_plaintext, default_location, mounted_in_file, set_mounted};
use super::messages::refuse_unregistered_mount_for_db;
use super::scratch_tree::Scratch;

/// C2 row 2: a path given where a registered name belongs.
fn unmount_selector_refusal(value: &str) -> String {
    format!("`db unmount` takes a registered name: '{value}'.\n")
}

/// C2 row 4: the active estate is always mounted.
const UNMOUNT_ACTIVE_REFUSAL: &str = "'default' is the active estate and is always mounted; make another estate active with `mootx01 db open` first.\n";

// MARK: - C2: db unmount

/// C2 row 1: a missing name is a usage error.
#[test]
fn c2_unmount_without_a_name_is_a_usage_error() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let out = run(&s, &["db", "unmount"]);
    assert_usage_error(&out, &["requires a value", "db unmount"]);
}

/// C2 row 2: a path selector is refused before the registration check.
#[test]
fn c2_unmount_refuses_a_path_selector() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let value = s.databases().join("lab").display().to_string();
    let out = run(&s, &["db", "unmount", &value]);
    assert_exit(&out, 1, "", &unmount_selector_refusal(&value));
    assert_eq!(catalog_bytes(&s), before, "a refused db unmount leaves the catalog unchanged");
}

/// C2 row 3: an unregistered name is refused and the catalog is untouched.
#[test]
fn c2_unmount_refuses_an_unregistered_name() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let out = run(&s, &["db", "unmount", "ghost"]);
    assert_exit(&out, 1, "", &refuse_unregistered_mount_for_db("ghost"));
    assert_eq!(catalog_bytes(&s), before, "a refused db unmount leaves the catalog unchanged");
}

/// C2 row 4: the active estate is always mounted and cannot be unmounted. The
/// catalog is untouched.
#[test]
fn c2_unmount_refuses_the_active_estate() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let out = run(&s, &["db", "unmount", "default"]);
    assert_exit(&out, 1, "", UNMOUNT_ACTIVE_REFUSAL);
    assert_eq!(catalog_bytes(&s), before, "a refused db unmount leaves the catalog unchanged");
}

/// C2 row 5: an estate that is registered but not mounted changes nothing.
#[test]
fn c2_unmount_of_an_unmounted_estate_is_a_no_op() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    let before = catalog_bytes(&s);
    let out = run(&s, &["db", "unmount", "work"]);
    assert_exit(&out, 0, "Estate 'work' is not mounted.\n", "");
    assert_eq!(catalog_bytes(&s), before, "an unmounted estate changes nothing in the catalog");
}

/// C2 row 6: unmounting a mounted estate removes it from the catalog's list and
/// from the `(mounted)` marker in `db list`.
#[test]
fn c2_unmount_removes_the_estate_from_the_mounted_list() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    set_mounted(&s, &["lab"]);
    let out = run(&s, &["db", "unmount", "lab"]);
    assert_exit(
        &out,
        0,
        "Unmounted estate 'lab'. A running resident stops serving it at its next start.\n",
        "",
    );
    assert!(mounted_in_file(&s).is_empty(), "the catalog no longer lists lab as mounted");
    let list = run(&s, &["db", "list"]);
    let loc = default_location(&s);
    assert_exit(
        &list,
        0,
        &format!(
            "Estates (default location {loc}):\n  default (active)  {loc}/default\n  lab  {loc}/lab\n"
        ),
        "",
    );
}
