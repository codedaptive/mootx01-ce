//! The four gated row counts of a database.

use crate::{MigrationResult, VerificationCounts, count_rows, open_raw};
use std::path::Path;

/// TOTAL row counts (tombstoned included — the physical clone must preserve
/// every row, so the strictest comparable number is the gate) of the four
/// gated tables. Table names are the substrate schema's.
pub fn verification_counts(path: &Path, key: Option<&[u8]>) -> MigrationResult<VerificationCounts> {
    let conn = open_raw(path, key)?;
    Ok(VerificationCounts {
        drawers: count_rows(&conn, "drawers")?,
        kg_facts: count_rows(&conn, "kg_facts")?,
        tunnels: count_rows(&conn, "tunnels")?,
        recall_traces: count_rows(&conn, "recall_trace")?,
    })
}
