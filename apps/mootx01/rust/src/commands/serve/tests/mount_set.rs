// codechi:test zut
//! commands/serve/tests/mount_set.rs — the mount-set contract vectors and the recorded-mounts notice.

use super::support::{due, mount_set};

/// The seventeen mount-set vectors of § 5.17, byte for byte. Each row is the
/// vector number, the catalog's mounted list (active first), the served estate,
/// whether `--db` leaves the serve on the active estate, HTTP, frozen, in-memory,
/// the `--mount` argv, and the ordered set the serve must open.
#[test]
fn mount_set_matches_the_contract_vectors() {
    type Row<'a> = (u32, &'a [&'a str], &'a str, bool, bool, bool, bool, &'a [&'a str], &'a [&'a str]);
    let vectors: &[Row<'_>] = &[
        (1, &["default"], "default", true, true, false, false, &[], &[]),
        (2, &["work", "lab"], "work", true, true, false, false, &[], &["lab"]),
        (3, &["work", "lab"], "work", true, true, false, false, &["lab", "research"], &["lab", "research"]),
        (4, &["work", "lab", "research"], "work", true, true, false, false, &["research", "lab"], &["lab", "research"]),
        (5, &["work", "lab"], "work", true, true, false, false, &["work", "lab"], &["lab"]),
        (6, &["work", "lab"], "work", true, true, false, false, &["default"], &["lab", "default"]),
        (7, &["work", "default"], "work", true, true, false, false, &[], &["default"]),
        (8, &["default", "lab"], "default", true, true, false, false, &[], &["lab"]),
        (9, &["work", "lab"], "lab", false, true, false, false, &[], &[]),
        (10, &["work", "lab"], "work", false, true, false, false, &[], &[]),
        (11, &["default", "lab"], "default", true, false, false, false, &["lab"], &[]),
        (12, &["default"], "default", true, true, true, false, &[], &[]),
        (13, &["default"], "default", true, true, true, false, &["research"], &[]),
        (14, &["work", "lab"], "work", true, true, false, true, &["research"], &["research"]),
        (15, &["work", "lab"], "work", true, true, false, true, &[], &[]),
        (16, &["work"], "work", true, true, false, false, &[], &[]),
        (17, &["default"], "default", true, true, false, false, &["default"], &[]),
    ];
    for (vector, mounted, served, serve_is_active, http, frozen, in_memory, argv, expected) in vectors {
        let got = mount_set(mounted, served, *serve_is_active, *http, *frozen, *in_memory, argv);
        let want: Vec<String> = expected.iter().map(|name| name.to_string()).collect();
        assert_eq!(got, want, "mount-set vector {vector}");
    }
}

/// The notice names recorded mounts that an HTTP serve would have mounted but
/// does not: `--db` selects another estate or a transient path, or `--in-memory` is set. It
/// is silent for a stdio or frozen serve, and for a recorded mount that is the
/// served estate itself.
#[test]
fn recorded_mounts_not_applied_names_only_the_cases_that_leave_them_out() {
    assert!(due(&["default", "work"], "lab", false, true, false, false), "--db names another estate");
    assert!(due(&["default", "work"], "default", true, true, false, true), "--in-memory");
    assert!(!due(&["default", "work"], "default", true, true, false, false), "applied, so none is left out");
    assert!(!due(&["default", "work"], "lab", false, false, false, false), "stdio mounts nothing");
    assert!(!due(&["default", "work"], "lab", false, true, true, false), "frozen mounts nothing");
    assert!(!due(&["default", "lab"], "lab", false, true, false, false), "the served estate is not left out");
}
