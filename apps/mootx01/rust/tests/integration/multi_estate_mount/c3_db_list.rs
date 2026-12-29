// codechi:test zit
//! C3: the `(active)` and `(mounted)` markers `db list` prints.

use super::assertions::assert_exit;
use super::commands::run;
use super::fixtures::{create_plaintext, default_location, set_mounted};
use super::scratch_tree::Scratch;

// MARK: - C3: db list markers

/// C3: index zero is `(active)` even when it is also mounted; another mounted
/// estate is `(mounted)`; every other registered estate has no marker. The
/// `(mounted)` row is the one that fails before the marker exists.
#[test]
fn c3_db_list_marks_active_and_mounted_estates() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    create_plaintext(&s, "lab");
    create_plaintext(&s, "research");
    set_mounted(&s, &["lab", "work"]);
    let opened = run(&s, &["db", "open", "lab"]);
    assert_exit(&opened, 0, "Active estate set to 'lab'.\n", "");
    let out = run(&s, &["db", "list"]);
    let loc = default_location(&s);
    assert_exit(
        &out,
        0,
        &format!(
            "Estates (default location {loc}):\n  lab (active)  {loc}/lab\n  default  {loc}/default\n  work (mounted)  {loc}/work\n  research  {loc}/research\n"
        ),
        "",
    );
}
