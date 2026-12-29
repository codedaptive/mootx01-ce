import Foundation
import LocusKit
import GeniusLocusKit

// JsonImportBridge.importSeedRelationships, phase 6 of a seed import: the seed's facts and tunnels.
extension JsonImportBridge {

    /// The relationship pass: files the seed's facts and creates its tunnels, skipping
    /// each one an earlier run of this seed already filed, and counts both into `report`.
    ///
    /// The caller holds `EstateImportExclusion` for `handle.estateUUID` for the whole call,
    /// including the deferred fact-vector batch paid when the facts are filed; this function
    /// takes no lock.
    ///
    /// - Parameters:
    ///   - present: the records the resume check found already in the estate, by record id.
    ///   - drawersByRecordID: the drawers this call wrote, by record id.
    ///   - drawerIDByRecordID: every record's drawer id, written now or already present.
    ///   - report: receives the fact and tunnel counts.
    func importSeedRelationships(
        file: JsonSeedFile,
        into handle: EstateHandle,
        present: [String: PresentRecord],
        drawersByRecordID: [String: Drawer],
        drawerIDByRecordID: [String: String],
        now: Date,
        report: inout JsonImportReport
    ) async throws {
        // Phase 6 — relationship pass. Facts and tunnels resolve their
        // endpoints through the id → drawer map (the validator guaranteed
        // every reference resolves, so a miss here is impossible by
        // construction). Facts anchor to the record's drawer and inherit
        // its bitmaps through the standard captureKGFact seam.
        //
        // A fact or tunnel can already exist only where its anchor (fact) or
        // source (tunnel) record was already present: a record written now
        // has no relationships yet. For those, the anchor's active facts and
        // the source's active tunnels are read once (indexed by drawer) and
        // each seed relationship consumes at most one matching stored one, so
        // a re-sent seed never duplicates a relationship an earlier run
        // filed, and a fact filed twice in the seed is still filed twice.
        var storedFacts: [String: [KGFact]] = [:]
        // The facts are filed with their vector debt set and paid together
        // when the pass ends, a page of facts per encoder call, rather than
        // one encoder call per fact.
        try await kit.beginDeferredFactVectors(handle)
        do {
        for fact in file.facts {
            let anchorID = drawerIDByRecordID[fact.recordID]!
            if present[fact.recordID] != nil {
                if storedFacts[anchorID] == nil {
                    storedFacts[anchorID] = try await kit.kgFacts(in: handle, sourceDrawerIDEq: anchorID)
                }
                if let hit = storedFacts[anchorID]!.firstIndex(where: {
                    $0.subject == fact.subject && $0.predicate == fact.predicate && $0.object == fact.object
                }) {
                    storedFacts[anchorID]!.remove(at: hit)
                    report.factsAlreadyPresent += 1
                    continue
                }
            }
            _ = try await kit.captureKGFact(
                handle,
                subject: fact.subject,
                predicate: fact.predicate,
                object: fact.object,
                sourceDrawerID: anchorID,
                addedBy: Self.addedBy,
                now: now)
            report.factsWritten += 1
        }
        } catch {
            // When the end call throws, its error is the one the import
            // throws and the facts loop's error is dropped; otherwise the
            // loop's error is rethrown.
            try await kit.endDeferredFactVectors(handle, now: now)
            throw error
        }
        try await kit.endDeferredFactVectors(handle, now: now)

        guard !file.tunnels.isEmpty else { return }
        // Endpoint wing/room names resolved once for every endpoint
        // (batch-returned drawers carry node ids, not names).
        var parentNodeIDByDrawerID: [String: String] = [:]
        for drawer in drawersByRecordID.values { parentNodeIDByDrawerID[drawer.id] = drawer.parentNodeId }
        for existing in present.values { parentNodeIDByDrawerID[existing.drawerID] = existing.parentNodeID }
        let nodeNames = try await kit.resolveNodeNames(
            handle, parentNodeIds: Array(Set(parentNodeIDByDrawerID.values)))
        var storedTunnels: [String: [Tunnel]] = [:]
        for tunnel in file.tunnels {
            let sourceID = drawerIDByRecordID[tunnel.from]!
            let targetID = drawerIDByRecordID[tunnel.to]!
            if present[tunnel.from] != nil {
                if storedTunnels[sourceID] == nil {
                    storedTunnels[sourceID] = try await kit.activeTunnels(in: handle, from: sourceID)
                }
                if let hit = storedTunnels[sourceID]!.firstIndex(where: {
                    $0.targetDrawerId == targetID && $0.kind == tunnel.kind
                        && (tunnel.label == nil || $0.label == tunnel.label)
                }) {
                    storedTunnels[sourceID]!.remove(at: hit)
                    report.tunnelsAlreadyPresent += 1
                    continue
                }
            }
            let sourceNames = nodeNames[parentNodeIDByDrawerID[sourceID] ?? ""]
            let targetNames = nodeNames[parentNodeIDByDrawerID[targetID] ?? ""]
            let sourceWing = sourceNames?.wing ?? ""
            let sourceRoom = sourceNames?.room ?? ""
            let targetWing = targetNames?.wing ?? ""
            let targetRoom = targetNames?.room ?? ""
            // Unlabeled tunnels get the same "source -> target"
            // fill-in the palace lane applies (I-5: non-empty body).
            let label = tunnel.label
                ?? "\(sourceWing)/\(sourceRoom) -> \(targetWing)/\(targetRoom)"
            let tunnelFrame = TunnelCaptureFrame(
                sourceWing: sourceWing,
                sourceRoom: sourceRoom,
                targetWing: targetWing,
                targetRoom: targetRoom,
                label: label,
                addedBy: Self.addedBy,
                sourceDrawerId: sourceID,
                targetDrawerId: targetID,
                kind: tunnel.kind,
                originClass: .imported)
            _ = try await kit.captureTunnel(handle, tunnelFrame, now: now)
            report.tunnelsCreated += 1
        }
    }
}
