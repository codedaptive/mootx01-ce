//! An audit row decoded to an `AuditEvent`.

use super::*;

/// Decode one audit row from rusqlite into an AuditEvent.
///
/// UUID columns (event_id, estate_uuid, row_id) are stored as uppercase TEXT.
/// An unparseable UUID string means the row is corrupt; return a rusqlite
/// `InvalidColumnType` error so the caller propagates a structured failure
/// rather than receiving an event with a silently fabricated nil UUID.
pub(super) fn decode_audit(row: &rusqlite::Row) -> rusqlite::Result<AuditEvent> {
    // Fail-loud UUID parse: map parse failure to rusqlite::Error so the
    // query_map chain propagates a typed error rather than nil-UUID substitution.
    let parse_uuid = |s: String, col: usize| -> rusqlite::Result<Uuid> {
        Uuid::parse_str(&s).map_err(|_| rusqlite::Error::InvalidColumnType(
            col,
            "UUID TEXT".to_string(),
            rusqlite::types::Type::Text,
        ))
    };
    Ok(AuditEvent {
        event_id: parse_uuid(row.get::<_, String>(0)?, 0)?,
        hlc: HLC {
            physical_time: row.get(2)?,
            logical_count: row.get::<_, i64>(3)? as i32,
            node_id: row.get::<_, i64>(4)? as i32,
        },
        estate_uuid: parse_uuid(row.get::<_, String>(5)?, 5)?,
        row_id: parse_uuid(row.get::<_, String>(6)?, 6)?,
        verb: row.get(7)?,
        before_adjective: row.get(8)?,
        before_operational: row.get(9)?,
        before_provenance: row.get(10)?,
        after_adjective: row.get(11)?,
        after_operational: row.get(12)?,
        after_provenance: row.get(13)?,
        before_lattice_anchor: row.get::<_, Option<i64>>(14)?.map(|v| v as u64),
        after_lattice_anchor: row.get::<_, i64>(15)? as u64,
        before_lattice_qid: row.get::<_, Option<i64>>(16)?.map(|v| v as u64),
        after_lattice_qid: row.get::<_, i64>(17)? as u64,
        actor: row.get(18)?,
        // reason at column index 19; NULL reads back as None.
        reason: row.get::<_, Option<String>>(19)?,
    })
}
