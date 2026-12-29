// codechi:test zit
use std::path::Path;

use rusqlite::Connection;

use super::*;
use crate::error::VaultKitError;

/// Twin of Swift's `prepareFailureNamesTheStepAndQuery`. An empty database
/// has no chroma tables, so each scan fails at prepare, and its error reads
/// `prepare <query name>: <SQLite diagnostic>`. Only the prefix is pinned:
/// the diagnostic is SQLite's own text.
#[test]
fn prepare_failure_names_the_step_and_query() {
    type Scan = fn(&Connection, &mut MemPalaceImportBudget) -> Result<(), VaultKitError>;
    let cases: [(&str, Scan); 2] = [
        ("prepare segment lookup: ", |db, budget| {
            metadata_segment_id(db, "mempalace_drawers", budget).map(|_| ())
        }),
        ("prepare metadata scan: ", |db, budget| {
            metadata_rows(db, "any-segment", budget).map(|_| ())
        }),
    ];
    for (prefix, scan) in cases {
        let mut budget = MemPalaceImportBudget::default();
        let db = open_read_only(Path::new(":memory:"), &budget)
            .expect("an in-memory database opens read-only");
        match scan(&db, &mut budget) {
            Err(VaultKitError::AdapterError(msg)) => {
                assert!(msg.starts_with(prefix), "expected {prefix:?}…, got {msg:?}");
            }
            other => panic!("expected AdapterError starting {prefix:?}, got {other:?}"),
        }
    }
}
