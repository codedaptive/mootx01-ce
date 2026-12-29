import Foundation
import LocusKit

package extension GeniusLocusKit {
    func rebuildPendingRoots(
        _ handle: EstateHandle, now: Date, shouldContinue: @Sendable () -> Bool
    ) async throws -> RootRebuildFinish {
        let openGeneration = derivedRebuildGenerations[handle]
        let estate = try estate(for: handle)
        guard try await rootRebuildMetaPending(estate) else { return .notCleared }
        let landed = roomRollupsLanded[handle]
        guard try await estate.recomputeAllMerkleRootsUntil(now: now, shouldContinue: shouldContinue).completed
        else { return .discarded }
        guard isStillOpen(handle, since: openGeneration), roomRollupsLanded[handle] == landed,
              (roomRollupsInFlight[handle] ?? 0) == 0 else { return .discarded }
        guard pendingRoomRollups[handle] == nil else {
            rootRebuildsOwed.remove(handle)
            return .notCleared
        }
        try await estate.setMeta(key: Self.roomRollupPendingMetaKey, value: "0")
        guard isStillOpen(handle, since: openGeneration) else { return .discarded }
        rootRebuildsOwed.remove(handle)
        return .cleared
    }
}
