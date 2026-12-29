// AuditEventRecord.swift

import Foundation
import PersistenceKit
import SubstrateTypes

struct AuditEventRecord: Sendable {
    let event: AuditEvent

    /// The dedup key is (eventID, hlc) with the full HLC value, as SPEC I-6
    /// and C-5 require. It matches the Rust twin `idempotent_key`
    /// (rust/src/inmemory/in_memory_audit_log.rs), which keys on (event_id,
    /// physical_time, logical_count, node_id). No packed HLC form is used:
    /// the 8-byte `HLC.packed` drops high bits and collides for some
    /// distinct HLCs.
    struct Key: Hashable, Sendable {
        let eventID: UUID
        let hlc: HLC
    }

    var key: Key { Key(eventID: event.eventID, hlc: event.hlc) }
}
