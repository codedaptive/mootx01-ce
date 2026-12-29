import EngramLib
import Foundation
import QueueKit
import SubstrateTypes
import MootProductIdentity
import LocusKit
import OSLog
import SubstrateML

extension GeniusLocusKit {

    /// The containers a drawer parent id denotes, named through the node
    /// tree; nil when the id is not a room or a chest.
    private func anomalyContainer(estate: LocusKit.Estate, parentNodeId: String) async throws -> AnomalyContainer? {
        let names = try await estate.resolveNodeNames(parentNodeIds: [parentNodeId])
        guard let name = names[parentNodeId] else { return nil }
        return AnomalyContainer(nodeId: parentNodeId, wing: name.wing, room: name.room)
    }

    /// Every container of a room, from the tree (chests, plus the room
    /// itself while it holds drawers directly).
    func anomalyContainers(estate: LocusKit.Estate, wing: String, room: String) async throws -> [(AnomalyContainer, count: Int)] {
        anomalySweepRoomListings += 1
        return try await estate.containers(in: wing, room: room).map {
            (AnomalyContainer(nodeId: $0.chestNodeId, wing: wing, room: room), $0.count)
        }
    }

    func anomalySweepOwedContainers(_ handle: EstateHandle, now: Date) async throws -> [AnomalyContainer]? {
        let estate = try estate(for: handle)
        let checkpoints = try await factCheckpoints(handle)
        let stream = Self.anomalySweepStream
        let stamp = HLC(physicalTime: EpochMillis.from(now), logicalCount: 0, nodeID: 0)

        // The roster rows, read once per open (before the tree is listed):
        // container -> dirty.
        var known: [String: Bool]?
        if !(anomalySweepOwedByHandle[handle]?.listed ?? false) {
            var rows: [String: Bool] = [:]
            for payload in try await checkpoints.payloads(stream: stream) {
                guard let row = try? JSONDecoder().decode(AnomalySweepRosterRow.self, from: payload) else { continue }
                rows[row.container] = row.dirty
            }
            known = rows
        }
        // 0. An estate never swept (no cursor) in which no container is
        //    scored clean: the listing below owes every container that is
        //    dirty or has no row, which is every container the audit history
        //    could name, so the history adds nothing. The cursor starts at the
        //    last instant before `now` instead of folding the whole history,
        //    which is costly on a large estate. A clean row (the whole-estate
        //    sweep writes them and no cursor) is not owed by the listing, so a
        //    write after it is seen only in the history, and that estate folds it.
        var cursorData = try await checkpoints.read(id: Self.anomalySweepCursorID, stream: stream)
        if cursorData == nil, let known, !known.values.contains(false) {
            let nowMillis = Int64((now.timeIntervalSince1970 * 1000).rounded(.down))
            let head = try JSONEncoder().encode(AnomalySweepCursor(
                hlc: HLC(physicalTime: nowMillis - 1, logicalCount: Int32.max, nodeID: Int32.max)))
            if try await checkpoints.compareAndSwap(id: Self.anomalySweepCursorID, stream: stream,
                                                    expected: nil, payload: head, stamp: stamp) {
                cursorData = head
            } else {
                cursorData = try await checkpoints.read(id: Self.anomalySweepCursorID, stream: stream)
            }
        }
        var after = try cursorData.map { try JSONDecoder().decode(AnomalySweepCursor.self, from: $0).hlc }
        var folds = 0
        while folds < 8 {
            let events = try await estate.auditEvents(after: after, limit: Self.anomalySweepAuditFold)
            guard let last = events.last else { break }
            let ids = LocusID.spellings(Set(events.map { $0.rowId.uuidString }))
            let drawers = try await estate.getDrawers(ids: ids)
            var pageOwed: [AnomalyContainer] = []
            var touched: Set<String> = []
            for drawer in drawers where touched.insert(drawer.parentNodeId).inserted {
                if dutyCountGivesWay() { return nil }
                guard let container = try await anomalyContainer(estate: estate, parentNodeId: drawer.parentNodeId) else { continue }
                try await writeAnomalySweepDirty(checkpoints, container: container, now: now)
                let count = try await estate.liveDrawerCount(containerNodeId: drawer.parentNodeId)
                if count < ChestPlacement.capacity { pageOwed.append(container) }
            }
            let drawerIds = Set(drawers.map { $0.id.lowercased() })
            for event in events where event.verb == LocusKit.Estate.chestRebinVerb
                && !drawerIds.contains(event.rowId.uuidString.lowercased()) {
                let roomId = event.rowId.uuidString
                guard let name = try await estate.resolveNodeNames(parentNodeIds: [roomId])[roomId] else { continue }
                for (container, count) in try await anomalyContainers(estate: estate, wing: name.wing, room: name.room) {
                    if dutyCountGivesWay() { return nil }
                    try await writeAnomalySweepDirty(checkpoints, container: container, now: now)
                    if count < ChestPlacement.capacity { pageOwed.append(container) }
                }
            }
            for container in pageOwed { noteAnomalySweepOwed(container, for: handle) }
            let next = try JSONEncoder().encode(AnomalySweepCursor(hlc: last.hlc))
            _ = try await checkpoints.compareAndSwap(id: Self.anomalySweepCursorID, stream: stream,
                expected: cursorData, payload: next, stamp: stamp)
            cursorData = next
            after = last.hlc
            folds += 1
            if events.count < Self.anomalySweepAuditFold { break }
        }

        if let known {
            var listed: [AnomalyContainer] = []
            for entry in try await estate.roomLevelFingerprints() {
                if dutyCountGivesWay() { return nil }
                for (container, count) in try await anomalyContainers(estate: estate, wing: entry.wing, room: entry.room)
                where count < ChestPlacement.capacity && known[container.nodeId.lowercased()] ?? true {
                    listed.append(container)
                }
            }
            for container in listed { noteAnomalySweepOwed(container, for: handle) }
            anomalySweepOwedByHandle[handle, default: AnomalySweepOwed()].listed = true
        }
        return anomalySweepOwedByHandle[handle]?.containers ?? []
    }
}
