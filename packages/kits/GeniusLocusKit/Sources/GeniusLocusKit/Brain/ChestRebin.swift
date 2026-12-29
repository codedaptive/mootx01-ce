// ChestRebin.swift — the chest re-bin duty (ADR-026; GENIUSLOCUSKIT_SPEC
// § DUTY_LIFECYCLE "Chest re-bin is a Class B duty", LocusKit spec § 12).
//
// A room is owed a re-bin when any of its containers (a chest, or the room
// itself while it holds drawers directly) is at or above
// `ChestPlacement.capacity`. One batch re-bins `chestRebinBatch` such rooms
// whole through `Estate.rebinRoom`: one sort, one transaction, one audit
// event.
//
// The anomaly sweep never scores a container at capacity (it skips it and
// leaves it to this duty), so `mootx01 drain` settles this duty before the
// sweep and a finished estate has no oversized container.

import EngramLib
import Foundation
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    /// The rooms owed a re-bin: any container at or above capacity. Nil when
    /// the walk gave way to foreground work before it finished.
    func chestRebinOwedRooms(_ handle: EstateHandle) async throws -> [(wing: String, room: String)]? {
        let estate = try estate(for: handle)
        var owed: [(wing: String, room: String)] = []
        for entry in try await estate.roomLevelFingerprints() {
            if dutyCountGivesWay() { return nil }
            let containers = try await estate.containers(in: entry.wing, room: entry.room)
            if containers.contains(where: { $0.count >= ChestPlacement.capacity }) {
                owed.append((entry.wing, entry.room))
            }
        }
        return owed
    }

    func runChestRebinBatch(_ handle: EstateHandle, limit: Int, now: Date) async throws -> Int {
        let estate = try estate(for: handle)
        let openGeneration = derivedRebuildGenerations[handle]
        let checkpoints = try await factCheckpoints(handle)
        var rebinned = 0
        var gaveWay = false
        var paidScopes: [String] = []
        var standing: [AnomalyContainer] = []
        for scope in try await dutyOwedScopes(.chestRebin, in: handle, now: now) {
            if rebinned >= max(0, limit) { break }
            if dutyCountGivesWay() {
                gaveWay = true
                break
            }
            let (wing, room) = Self.chestRebinRoom(scope)
            let containers = try await estate.containers(in: wing, room: room)
            if containers.contains(where: { $0.count >= ChestPlacement.capacity }) {
                standing += try await rebinChestRoom(estate: estate, checkpoints: checkpoints,
                                                     wing: wing, room: room, before: containers, now: now)
                rebinned += 1
            }
            guard isStillOpen(handle, since: openGeneration) else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            paidScopes.append(scope)
        }
        for container in standing { noteAnomalySweepOwed(container, for: handle) }
        for scope in paidScopes { dutyScopePaid(.chestRebin, scope: scope, in: handle) }
        if gaveWay { dutyBatchRan(.chestRebin, in: handle) }
        if rebinned > 0 {
            GLKLog.kit
                .debug("chestRebinBatch: \(rebinned, privacy: .public) room(s) re-binned")
        }
        return rebinned
    }
}

extension GeniusLocusKit {
    static func chestRebinScope(wing: String, room: String) -> String {
        wing + "\u{1F}" + room
    }

    private static func chestRebinRoom(_ scope: String) -> (wing: String, room: String) {
        let parts = scope.split(separator: "\u{1F}", maxSplits: 1, omittingEmptySubsequences: false)
        return (String(parts[0]), parts.count > 1 ? String(parts[1]) : "")
    }

    private func rebinChestRoom(estate: LocusKit.Estate, checkpoints: QueueCheckpointStore, wing: String, room: String,
                                before: [ChestRange], now: Date) async throws -> [AnomalyContainer] {
        let retiring = Set(before.map { $0.chestNodeId.lowercased() })
        try await estate.rebinRoom(wing: wing, room: room, now: now)
        let after = try await anomalyContainers(estate: estate, wing: wing, room: room)
        for retired in retiring.subtracting(after.map { $0.0.nodeId.lowercased() }) {
            _ = try await checkpoints.delete(id: Self.anomalySweepRosterID(containerNodeId: retired),
                                             stream: Self.anomalySweepStream)
        }
        for (container, _) in after {
            try await writeAnomalySweepDirty(checkpoints, container: container, now: now)
        }
        return after.map { $0.0 }
    }
}
