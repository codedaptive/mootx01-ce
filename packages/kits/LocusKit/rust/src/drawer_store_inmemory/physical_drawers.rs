//! Physical drawer decode and the corrupt-row-skipping scan decode.
use super::*;

/// Decode `rows` not yet in `seen`, each paired with its stored id in storage's
/// comparison form ([`storage_id_text`]). The pair keeps physical copies apart
/// that decode to one `Drawer::id`: a native UUID decodes to lowercase text, as
/// does a lowercase TEXT copy of the same UUID, while their stored ids differ.
pub(super) fn physical_drawers(
    rows: &[StorageRow],
    seen: &mut HashSet<Option<String>>,
) -> Result<Vec<(Option<String>, Drawer)>, LocusKitError> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let stored = storage_id_text(row.get("id"));
        if seen.insert(stored.clone()) {
            out.push((stored, drawer_from_row(row)?));
        }
    }
    Ok(out)
}

/// Decode a slice of `StorageRow` into `Drawer` values, skipping rows that
/// fail with `LocusKitError::CorruptStoredValue`.
///
/// ## Scan-level resilience
///
/// The per-value strict decode in `drawer_from_row` (fail-loud, no silent
/// identity lie) is preserved for POINT LOOKUPS. For CORPUS SCANS
/// (all_drawers, drawers_in_wing, etc.) a single corrupt row must NOT brick
/// the entire estate's recall and recall-adjacent paths. This helper
/// implements the skip-and-log policy for `drawer_from_row` failures (e.g.
/// unparseable lineageID UUID).
///
/// On the SQLite backend, timestamp corruption is handled one level up: scan
/// functions call `RowStore::query_skip_corrupt` (implemented at the SQLite
/// cursor level in `SqliteRowStore`) so rows with unparseable timestamp columns
/// are skipped before they reach `drawer_from_row`. On the InMemory backend a
/// non-ISO TEXT `filedAt` or `eventTime` reaches `drawer_from_row`, which
/// returns `CorruptStoredValue`, and this helper skips the row.
///
///   - `CorruptStoredValue` from `drawer_from_row` → log a warning, skip, continue.
///   - Any other error (backend connectivity, SQL errors, lock failures) →
///     re-raise immediately (systemic failure, not a data problem).
///
/// The log line is written to stderr so it appears in the process log without
/// requiring a tracing/logging dependency in PersistenceKit's crate.
pub(crate) fn decode_rows_skip_corrupt(rows: &[StorageRow], scan: &str) -> Result<Vec<Drawer>, LocusKitError> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        match drawer_from_row(row) {
            Ok(d) => out.push(d),
            Err(LocusKitError::CorruptStoredValue { ref table, ref column, ref stored_text }) => {
                eprintln!(
                    "[locus_kit] WARNING: skipping corrupt row in {} scan \
                     (table='{}' column='{}' stored_text='{}'). \
                     The row is readable by its id but will not appear in corpus scans \
                     until the corrupt value is repaired. Fix the upstream write path \
                     that produced this value.",
                    scan, table, column, stored_text
                );
                // Continue — skip this row, collect the rest.
            }
            Err(other) => return Err(other), // systemic failure — re-raise
        }
    }
    Ok(out)
}
