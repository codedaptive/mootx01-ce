import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {

    /// File the ACTIVE `supersedes` tunnels for a meeting-capture
    /// report's `Replaces decision` references (F22): the replaced
    /// fact's source drawer is superseded by the replacing fact's
    /// source drawer. References to unknown fact ids are returned
    /// unresolved — the grammar accepted the line, the estate just has
    /// no such fact (yet).
    ///
    /// - Parameter now: The caller's filing instant for every supersession tunnel.
    func fileSupersessions(
        in handle: EstateHandle,
        report: MeetingDecisionCaptureReport,
        now: Date
    ) async throws -> (filedTunnelIDs: [String], unresolved: [String]) {
        guard !report.replacesByFactID.isEmpty else { return ([], []) }
        let estate = try estate(for: handle)
        let store = try await ensureKGStore(for: handle, now: now)
        var filed: [String] = []
        var unresolved: [String] = []
        for (factID, replacedFactID) in report.replacesByFactID.sorted(by: { $0.key < $1.key }) {
            guard let newFact = try await store.getKGFact(id: factID),
                  let oldFact = try await store.getKGFact(id: replacedFactID),
                  !oldFact.sourceDrawerID.isEmpty, !newFact.sourceDrawerID.isEmpty
            else {
                unresolved.append(replacedFactID)
                continue
            }
            let ids = [newFact.sourceDrawerID, oldFact.sourceDrawerID]
            let drawers = try await estate.hydrateBodies(ids: ids)
            let byID = Dictionary(uniqueKeysWithValues: drawers.map { ($0.id, $0) })
            guard let newDrawer = byID[newFact.sourceDrawerID],
                  let oldDrawer = byID[oldFact.sourceDrawerID] else {
                unresolved.append(replacedFactID)
                continue
            }
            let names = try await estate.resolveNodeNames(
                parentNodeIds: [newDrawer.parentNodeId, oldDrawer.parentNodeId])
            guard let nNames = names[newDrawer.parentNodeId],
                  let oNames = names[oldDrawer.parentNodeId] else {
                unresolved.append(replacedFactID)
                continue
            }
            // Source = the SUPERSEDING drawer, target = the superseded
            // one (LocusKit supersedes convention). ACTIVE because the
            // controlled grammar's Replaces line IS the acceptance.
            let tunnel = try await captureTunnel(handle, TunnelCaptureFrame(
                sourceWing: nNames.wing,
                sourceRoom: nNames.room,
                targetWing: oNames.wing,
                targetRoom: oNames.room,
                label: "\(meetingDecisionExtractorID): replaces \(replacedFactID)",
                addedBy: "conflict-projection",
                sourceDrawerId: newFact.sourceDrawerID,
                targetDrawerId: oldFact.sourceDrawerID,
                kind: .supersedes,
                originClass: .derived,
                lifecycle: .active), now: now)
            filed.append(tunnel.id)
        }
        return (filed, unresolved)
    }
}
