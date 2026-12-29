//! The event the cross-port step writes from each port.

use persistence_kit::AuditEvent;
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// Event `k` (1-based) of the cross-port run. Odd events are Rust's, even
/// ones Swift's; the Swift test builds the same values. The physical times
/// are real millisecond clocks (beyond `packed`'s 40 bits), so the split
/// columns are what carries them across.
pub(super) fn cross_port_event(k: i64) -> AuditEvent {
    let id = |tag: u8| Uuid::from_bytes([tag, 0, 0, 0, 0, 0, 0x40, 0, 0x80, 0, 0, 0, 0, 0, 0, k as u8]);
    let even = k % 2 == 0;
    AuditEvent {
        event_id: id(0xE0),
        estate_uuid: Uuid::from_bytes([0xE5; 16]),
        row_id: Uuid::from_bytes([0xA0, 1, 2, 3, 4, 5, 0x46, 7, 0x88, 9, 10, 11, 12, 13, 14, 15]),
        hlc: HLC { physical_time: 1_760_000_000_000 + k, logical_count: k as i32, node_id: k as i32 - 3 },
        verb: if even { "update".into() } else { "store".into() },
        before_adjective: if even { Some(k) } else { None },
        before_operational: if even { Some(k + 1) } else { None },
        before_provenance: if even { Some(k + 2) } else { None },
        after_adjective: 10 * k,
        after_operational: 10 * k + 1,
        after_provenance: 10 * k + 2,
        before_lattice_anchor: if even { Some(100 * k as u64) } else { None },
        after_lattice_anchor: 100 * k as u64 + 1,
        before_lattice_qid: if even { Some(1000 * k as u64) } else { None },
        after_lattice_qid: 1000 * k as u64 + 1,
        actor: if even { "swift".into() } else { "rust".into() },
        reason: if even { None } else { Some(format!("step {k}")) },
    }
}
