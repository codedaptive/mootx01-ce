// GeniusLocusKit+recordPhysicalRemovalEvents.swift
//
// The EstateMaintenance SPI step that appends audit-only expunge events for
// drawers an offline estate surgery is about to remove physically.

import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Append one balancing expunge event for every requested drawer whose
    /// audit stream still contributes a live Matrix row.
    ///
    /// Normal `expunge` is deliberately not used: it requires the ordinary
    /// accepted-to-tombstone transition and mutates the drawer projection. Estate
    /// surgery needs an audit-only statement of physical removal before raw SQL
    /// removes the projection. `beforeBitmaps` is nil so AuditBridge emits all
    /// three bitmap fields; MatrixTier therefore subtracts the complete capture
    /// fingerprint rather than only the adjective field changed by a normal
    /// tombstone transition.
    ///
    /// Throws `GeniusLocusKitError.counterExhausted` when the clock refuses a
    /// stamp; the events appended before the refusal stay.
    @_spi(EstateMaintenance)
    public func recordPhysicalRemovalEvents(
        for handle: EstateHandle,
        drawerIDs: [String],
        now: Date,
        actor: String = "estate-surgery"
    ) async throws -> PhysicalRemovalAuditSummary {
        let storage = try openStorage(handle)
        let drawerStore = try await DrawerStore(storage: storage, frozen: matrixFrozenHandles.contains(handle), now: now)
        await drawerStore.installFactDerivationAcceptanceSource(GLKFactDerivationAcceptanceSource(storage: storage))
        let estate = try estate(for: handle)
        let globalLog = try await auditLog(for: handle)
        let latestHLC = globalLog.orderedEntries.last?.hlc ?? .zero
        let nowMillis = EpochMillis.from(now)
        let initialPhysical = max(nowMillis, latestHLC.physicalTime == Int64.max
            ? latestHLC.physicalTime
            : latestHLC.physicalTime + 1)

        var appended = 0
        var alreadyNonLive = 0
        var missing = 0

        for drawerID in Array(Set(drawerIDs)).sorted() {
            guard let drawer = try await drawerStore.getDrawer(id: drawerID) else {
                missing += 1
                continue
            }
            guard let rowID = UUID(uuidString: drawer.id) else {
                throw GeniusLocusKitError.underlyingEstateFailure(
                    reason: "estate maintenance: drawer id is not a UUID: \(drawer.id)")
            }

            let rowLog = UnifiedAuditLog(
                entries: globalLog.entries(forRow: rowID, tier: .locus))
            guard MatrixTier.rebuild(from: rowLog).liveRowCount > 0 else {
                alreadyNonLive += 1
                continue
            }

            let anchor: SubstrateTypes.LatticeAnchor
            if let qid = drawer.wikidataQID {
                anchor = SubstrateTypes.LatticeAnchor.udcQid(drawer.udcCode, qid: qid)
            } else {
                anchor = SubstrateTypes.LatticeAnchor.udc(drawer.udcCode)
            }
            let bitmaps = (
                adjective: drawer.adjectiveBitmap,
                operational: drawer.operationalBitmap,
                provenance: drawer.provenance
            )
            let event = AuditEvent(
                estateUuid: await estate.estateUUID,
                rowId: rowID,
                hlc: try await drawEstateAuditStamp(estate, nowMillis: initialPhysical),
                verb: "expunge",
                beforeBitmaps: nil,
                afterBitmaps: bitmaps,
                beforeLatticeAnchor: nil,
                afterLatticeAnchor: anchor,
                actor: actor,
                reason: "offline physical removal by estate-surgery"
            )
            try await drawerStore.appendAuditEvent(event)
            appended += 1
        }

        return PhysicalRemovalAuditSummary(
            requested: Set(drawerIDs).count,
            appended: appended,
            alreadyNonLive: alreadyNonLive,
            missing: missing
        )
    }
}
