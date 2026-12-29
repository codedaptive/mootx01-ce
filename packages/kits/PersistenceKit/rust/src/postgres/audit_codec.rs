//! The `_storagekit_audit` row codec: columns, parameters, `decode_audit`.

use super::*;

pub(super) const AUDIT_COLS: &str = r#""event_id","hlc","physical_time","logical_count","node_id","estate_uuid","row_id","verb","before_adjective","before_operational","before_provenance","after_adjective","after_operational","after_provenance","before_lattice_anchor","after_lattice_anchor","before_lattice_qid","after_lattice_qid","actor","reason""#;

pub(super) fn audit_params(e: &AuditEvent) -> Vec<PgParam> {
    vec![
        Box::new(e.event_id.to_string().to_uppercase()),
        Box::new(e.hlc.packed() as i64),
        Box::new(e.hlc.physical_time),
        Box::new(e.hlc.logical_count as i64),
        Box::new(e.hlc.node_id as i64),
        Box::new(e.estate_uuid.to_string().to_uppercase()),
        Box::new(e.row_id.to_string().to_uppercase()),
        Box::new(e.verb.clone()),
        Box::new(e.before_adjective),
        Box::new(e.before_operational),
        Box::new(e.before_provenance),
        Box::new(e.after_adjective),
        Box::new(e.after_operational),
        Box::new(e.after_provenance),
        Box::new(e.before_lattice_anchor.map(|v| v as i64)),
        Box::new(e.after_lattice_anchor as i64),
        Box::new(e.before_lattice_qid.map(|v| v as i64)),
        Box::new(e.after_lattice_qid as i64),
        Box::new(e.actor.clone()),
        // reason: None persists as NULL; Some(s) persists as TEXT.
        Box::new(e.reason.clone()),
    ]
}

/// Parse a UUID string from the audit table.
///
/// Returns `CorruptStoredValue` rather than `Uuid::nil()` so that a corrupt
/// cell in `_storagekit_audit` surfaces as an error instead of silently
/// propagating an all-zeros identity through chain verification and replication.
/// Extracted from the `decode_audit` closure to enable direct unit-testing.
pub(super) fn parse_audit_uuid(s: String, col_name: &str) -> StorageResult<Uuid> {
    Uuid::parse_str(&s).map_err(|_| StorageError::CorruptStoredValue {
        table: "_storagekit_audit".to_string(),
        column: col_name.to_string(),
        stored_text: s,
    })
}

/// Narrow a stored BIGINT HLC component to the `i32` the HLC carries. A value
/// outside `i32` is `CorruptStoredValue`, never a silent wrap (SPEC I-3a).
fn narrow_i32(value: i64, column: &str) -> StorageResult<i32> {
    i32::try_from(value).map_err(|_| StorageError::CorruptStoredValue {
        table: "_storagekit_audit".to_owned(),
        column: column.to_owned(),
        stored_text: "postgres read failed: value is outside 32 bits".to_owned(),
    })
}

/// Decode one row from `_storagekit_audit` into an `AuditEvent`.
///
/// Fail-loud: an unparseable UUID string in `event_id`, `estate_uuid`, or
/// `row_id` returns `Err(StorageError::CorruptStoredValue)` rather than
/// silently substituting `Uuid::nil()`.
///
/// A nil UUID in the audit log would propagate a fabricated identity through
/// chain verification and replication under the audit seal.
pub(super) fn decode_audit(row: &postgres::Row) -> StorageResult<AuditEvent> {
    // Every cell reads through `read_cell`, so a value the driver cannot
    // decode is `CorruptStoredValue` naming its column, never a panic.
    let cell = |idx: usize, column: &str| -> StorageResult<i64> { read_cell(row, idx, "_storagekit_audit", column) };
    let opt = |idx: usize, column: &str| -> StorageResult<Option<i64>> {
        read_cell(row, idx, "_storagekit_audit", column)
    };
    let text = |idx: usize, column: &str| -> StorageResult<String> { read_cell(row, idx, "_storagekit_audit", column) };
    Ok(AuditEvent {
        event_id: parse_audit_uuid(text(0, "event_id")?, "event_id")?,
        hlc: HLC {
            physical_time: cell(2, "physical_time")?,
            logical_count: narrow_i32(cell(3, "logical_count")?, "logical_count")?,
            node_id: narrow_i32(cell(4, "node_id")?, "node_id")?,
        },
        estate_uuid: parse_audit_uuid(text(5, "estate_uuid")?, "estate_uuid")?,
        row_id: parse_audit_uuid(text(6, "row_id")?, "row_id")?,
        verb: text(7, "verb")?,
        before_adjective: opt(8, "before_adjective")?,
        before_operational: opt(9, "before_operational")?,
        before_provenance: opt(10, "before_provenance")?,
        after_adjective: cell(11, "after_adjective")?,
        after_operational: cell(12, "after_operational")?,
        after_provenance: cell(13, "after_provenance")?,
        before_lattice_anchor: opt(14, "before_lattice_anchor")?.map(|v| v as u64),
        after_lattice_anchor: cell(15, "after_lattice_anchor")? as u64,
        before_lattice_qid: opt(16, "before_lattice_qid")?.map(|v| v as u64),
        after_lattice_qid: cell(17, "after_lattice_qid")? as u64,
        actor: text(18, "actor")?,
        // reason at column index 19; NULL reads back as None.
        reason: read_cell(row, 19, "_storagekit_audit", "reason")?,
    })
}
