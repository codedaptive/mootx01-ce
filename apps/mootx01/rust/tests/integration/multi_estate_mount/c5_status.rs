// codechi:test zit
//! C5: the `Recorded mounts:` section of `status`.

use super::commands::{run, stderr_of, stdout_of};
use super::fixtures::{create_plaintext, set_mounted};
use super::scratch_tree::Scratch;

// MARK: - C5: status

/// C5: after the active-estate block, `Recorded mounts:` lists the active estate
/// first with `(active)`, then each other mounted estate in catalog order.
#[test]
fn c5_status_lists_recorded_mounts_after_the_active_estate() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    create_plaintext(&s, "lab");
    set_mounted(&s, &["lab"]);
    let out = run(&s, &["status"]);
    assert_eq!(out.status.code(), Some(0), "status must succeed:\n{}", stderr_of(&out));
    let stdout = stdout_of(&out);
    let active_at = stdout.find("Active estate: default").expect("status names the active estate");
    let block_at = stdout
        .find("Recorded mounts:\n  default (active)\n  lab\n")
        .unwrap_or_else(|| panic!("status lists the recorded mounts with the active one first:\n{stdout}"));
    assert!(block_at > active_at, "the Recorded mounts section follows the active-estate block:\n{stdout}");
}

/// C5: after `db open lab`, the first mounted name is the new active estate and
/// carries `(active)`.
#[test]
fn c5_status_marks_the_newly_active_estate_first_after_db_open() {
    let s = Scratch::new();
    create_plaintext(&s, "work");
    create_plaintext(&s, "lab");
    set_mounted(&s, &["lab"]);
    let opened = run(&s, &["db", "open", "lab"]);
    assert_eq!(opened.status.code(), Some(0), "db open lab must succeed:\n{}", stderr_of(&opened));
    let out = run(&s, &["status"]);
    assert_eq!(out.status.code(), Some(0), "status must succeed:\n{}", stderr_of(&out));
    let stdout = stdout_of(&out);
    assert!(
        stdout.contains("Recorded mounts:\n  lab (active)\n"),
        "status marks the newly active estate first:\n{stdout}"
    );
}
