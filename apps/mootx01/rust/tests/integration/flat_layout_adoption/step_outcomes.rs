// codechi:test zit
use mootx01_cli::test_support::commands::FlatLayoutStepOutcome::{self, Done, KeyConflict, LayoutConflict};
use mootx01_cli::test_support::{ScratchDir, CONFIGURATION_TEST_LOCK};

use super::support::{assert_files, expected_line, step_in, Files, FLAT_KEY, OTHER_KEY};

#[test]
fn flat_layout_step_moves_reclaims_or_refuses() {
    let _lock = CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let rows: [(&str, Files, Files, &str, FlatLayoutStepOutcome); 4] = [
        (
            "lone flat estate moves",
            &[("estate.sqlite", Some(b"flat"))],
            &[("estate.sqlite", None), ("databases/default/estate.sqlite", Some(b"flat"))],
            "  ✓ estate layout: flat estate moved from <root> into the default estate's directory",
            Done,
        ),
        (
            "both present and the catalog estate cannot be proved reclaimable",
            &[
                ("estate.sqlite", Some(b"flat")),
                ("databases/default/estate.sqlite", Some(b"catalog")),
                ("databases/default/estate.sqlite-journal", Some(b"journal")),
            ],
            &[
                ("estate.sqlite", Some(b"flat")),
                ("databases/default/estate.sqlite", Some(b"catalog")),
                ("databases/default/estate.sqlite-journal", Some(b"journal")),
            ],
            "  ✗ estate layout: two default estates found and nothing was changed.\n    flat:    <flat>\n    catalog: <catalog>\n    the catalog estate could not be read: a rollback journal sits beside the catalog estate at <catalog>.\n    Move or remove one of them, then run the command again.",
            LayoutConflict,
        ),
        (
            "another estate's key is held for the destination",
            &[
                ("estate.sqlite", Some(b"flat")),
                ("db.key", Some(FLAT_KEY)),
                ("databases/default/db.key", Some(OTHER_KEY)),
            ],
            &[
                ("estate.sqlite", Some(b"flat")),
                ("db.key", Some(FLAT_KEY)),
                ("databases/default/db.key", Some(OTHER_KEY)),
                ("databases/default/estate.sqlite", None),
            ],
            "  ✗ estate layout: the key held for <catalog> cannot be shown to be this estate's; the flat estate was not moved.",
            KeyConflict,
        ),
        (
            "the key held for the destination cannot be read as a key",
            &[
                ("estate.sqlite", Some(b"flat")),
                ("db.key", Some(FLAT_KEY)),
                ("databases/default/db.key", Some(b"bad")),
            ],
            &[
                ("estate.sqlite", Some(b"flat")),
                ("db.key", Some(FLAT_KEY)),
                ("databases/default/db.key", Some(b"bad")),
                ("databases/default/estate.sqlite", None),
            ],
            "  ✗ estate layout: the key held for <catalog> cannot be shown to be this estate's; the flat estate was not moved.",
            KeyConflict,
        ),
    ];
    for (row, before, after, line, outcome) in rows {
        let root = ScratchDir::new("flat-layout-step");
        let (printed, result) = step_in(&root, before);
        assert_eq!(printed, expected_line(&root, line), "{row}");
        assert_eq!(result, outcome, "{row}");
        assert_files(&root, after, row);
    }
}
