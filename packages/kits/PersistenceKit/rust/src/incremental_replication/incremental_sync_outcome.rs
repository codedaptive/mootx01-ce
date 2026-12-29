//! IncrementalSyncOutcome: the result of one incremental sync cycle.

use crate::replication::ReplicationCursor;

// MARK: - IncrementalSyncOutcome

/// The result of one incremental sync cycle: the cursor to persist, plus what
/// the cycle had to do to resolve what it observed.
///
/// The cursor alone cannot carry this. `ReplicationCursor` is the DURABLE
/// watermark a caller stores and passes back on the next run; cycle resolution
/// is a report about a single run and has no meaning once persisted. Keeping
/// them apart also means a caller that only wants the watermark keeps reading
/// `.cursor` and is unaffected by anything here.
///
/// A caller that ignores `unresolved_tables` still cannot lose data silently:
/// the watermark in `cursor` did not advance for an incomplete cycle, so the
/// next run re-reads the same audit range.
#[derive(Debug, Clone, PartialEq)]
pub struct IncrementalSyncOutcome {
    /// The watermark to persist and pass to the next `sync` call.
    ///
    /// For an incomplete cycle this carries the INCOMING watermark unchanged —
    /// see `unresolved_tables`.
    pub cursor: ReplicationCursor,

    /// Tables this cycle re-scanned in full because it observed a change it
    /// could not attribute to a row (sorted).
    ///
    /// Non-empty is normal, not an error: deletes, updates with unknown or
    /// primary-key changed columns, and changes without decodable key values
    /// land here. A whole-table re-scan costs O(table), not O(dirty rows), so a
    /// caller watching replication cost needs to see when that happens.
    pub rescanned_tables: Vec<String>,

    /// Tables carrying a change this cycle could resolve at NO granularity —
    /// the table declares no primary key, so it can be neither named nor
    /// reconciled (sorted).
    ///
    /// Non-empty means the cycle is INCOMPLETE: no audit events were copied and
    /// `cursor.hlc_watermark` is the incoming watermark, unmoved. Row work that
    /// COULD be resolved was still propagated — an unresolvable change withholds
    /// the watermark, it does not veto the rest of the cycle.
    pub unresolved_tables: Vec<String>,
}

impl IncrementalSyncOutcome {
    /// Whether every observed change was resolved. `false` means the audit
    /// watermark deliberately did not advance.
    pub fn is_complete(&self) -> bool {
        self.unresolved_tables.is_empty()
    }
}
