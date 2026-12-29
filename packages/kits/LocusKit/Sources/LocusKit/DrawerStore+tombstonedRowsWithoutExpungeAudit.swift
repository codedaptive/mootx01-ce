// DrawerStore+tombstonedRowsWithoutExpungeAudit.swift
//
// `tombstonedRowsWithoutExpungeAudit`: Query for tombstoned drawers that have no sealed
// "tombstone" or "expungeOrphan" audit event.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Query for tombstoned drawers that have no sealed "tombstone" or
    /// "expungeOrphan" audit event.
    ///
    /// Returns the set of rows that fell into the crash-window: step 1 of the
    /// §B-2a expunge (LocusKit storage tombstone+scrub) ran, but the process
    /// crashed before step 3 (audit seal) and the orphan-seal recovery path
    /// also did not complete. These rows are tombstoned and content-zeroed, but
    /// the audit trail is silent about the expunge.
    ///
    /// The GLK `runExpungeIntegritySweep` maintenance function calls this to
    /// enumerate the orphan set, then re-attempts the cross-kit delete and seals
    /// a synthetic "expungeOrphan" audit for each row via
    /// `sealExpungeOrphanForSweep`.
    ///
    /// Deterministic: does not call Date(); all timestamps come from existing
    /// stored data.
    ///
    /// - Throws: `LocusKitError` when the underlying storage query fails.
    ///   The caller treats this as fatal (the orphan set is unknown; sweep
    ///   cannot proceed).
    public func tombstonedRowsWithoutExpungeAudit() async throws -> [Drawer] {
        // Query every tombstoned row (tombstonedAt IS NOT NULL), regardless of
        // hydration level — the sweep needs the drawer's bitmaps and lattice
        // anchor to construct the synthetic audit event.
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .isNotNull(Column(table: "drawers", name: "tombstonedAt")),
            orderBy: [OrderClause(column: Column(table: "drawers", name: "tombstonedAt"), direction: .ascending)],
            limit: nil, offset: nil
        )
        let tombstoned = try decodeDrawerRows(rows)

        // Filter to only those with no tombstone or expungeOrphan audit event.
        var orphans: [Drawer] = []
        for drawer in tombstoned {
            guard let uuid = UUID(uuidString: drawer.id) else { continue }
            let events = try await storage.auditLog.eventsForRow(uuid)
            let hasExpungeAudit = events.contains(where: {
                $0.verb == "tombstone" || $0.verb == "expungeOrphan"
            })
            if !hasExpungeAudit {
                orphans.append(drawer)
            }
        }
        return orphans
    }
}
