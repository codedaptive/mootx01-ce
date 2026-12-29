import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// The repair's write of one active, pending or contested fact: `write`
    /// with the tighten-only merge `stricter`, so the fact keeps whatever it
    /// holds that is stricter than its source, and with `floorOverride`, the
    /// floor `LaxFactRegrade.reDerivedFloor` derived against the source at
    /// filing time (nil: the stored floor, or an unrecorded one read against
    /// the source now, which the repair passes when the two readings agree),
    /// and `note` appended to the event reason.
    static func writeLax(fact: StorageRow, source: StorageRow, sourceID: String, floorOverride: Int64?, note: String,
                         rows: any RowStore, auditLog: any AuditLog, estateUuid: UUID, actor: String,
                         stamp: () throws -> HLC) async throws -> FactWrite {
        // No demotion reason applies: the repair sees no accepted fact.
        try await write(fact: fact, source: source, sourceID: sourceID, priorSource: nil, floorOverride: floorOverride,
                        note: note,
                        merge: { stricter(fact: $0, source: $1) }, reason: "", rows: rows,
                        auditLog: auditLog, estateUuid: estateUuid, actor: actor, stamp: stamp).write
    }

    /// The backfill's write of one accepted fact: `write` (which takes the
    /// stricter of each field for an accepted fact) with no known prior.
    static func writeAccepted(fact: StorageRow, source: StorageRow, sourceID: String, rows: any RowStore,
                              auditLog: any AuditLog, estateUuid: UUID, actor: String,
                              stamp: () throws -> HLC) async throws -> FactWrite {
        try await write(fact: fact, source: source, sourceID: sourceID, priorSource: nil,
                        merge: { regraded(fact: $0, source: $1) },
                        reason: demotionReason(sourceID: sourceID, prior: nil, after: 0), rows: rows,
                        auditLog: auditLog, estateUuid: estateUuid, actor: actor, stamp: stamp).write
    }
}
