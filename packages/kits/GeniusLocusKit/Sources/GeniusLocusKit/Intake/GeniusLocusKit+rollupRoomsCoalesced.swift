import CorpusKit
import EideticLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// The encode rider's room rollup, coalesced across a burst of drain
    /// batches: a batch adds its containers (each with its latest `filedAt`;
    /// the latest batch's value wins) to the pending set, and the batch that
    /// leaves nothing pending on the encode stream rolls them all up, each
    /// room and wing once. A room root hashes every live drawer in the room,
    /// so rolling a growing room up after every batch cost the room's size per
    /// batch, quadratic over an import (sampled on a 1.17M-drawer import:
    /// most of the drain's time). The roots are the full recompute's; only
    /// the time they land moves, to the burst's last batch, still inside
    /// drain-completion accounting. A failed rollup stays pending for the
    /// next batch; a failed containers read is logged and adds nothing to
    /// pending. A close, or a close and reopen, during any await here ends
    /// the call: nothing more is written to the estate or to its pending set,
    /// which the close dropped.
    func rollupRoomsCoalesced(_ handle: EstateHandle, estate: Estate, drawerIDs: [String],
                              corpus: CorpusContentEngine) async {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        let batch: [UUID: Date]
        do {
            batch = try await estate.rollupContainers(forDrawers: drawerIDs)
        } catch {
            GLKLog.kit.warning("room rollup containers read failed: \(error, privacy: .public)")
            return
        }
        let wasPending = pendingRoomRollups[handle] != nil
        var pending = pendingRoomRollups[handle] ?? [:]
        pending.merge(batch) { _, latest in latest }
        // An unreadable depth rolls up now: never defer on a guess.
        if let depth = try? await corpus.ingestQueueDepth(), depth.pending > 0 {
            guard isStillOpen(handle, since: openGeneration) else { return }
            pendingRoomRollups[handle] = pending
            if !wasPending { try? await estate.setMeta(key: Self.roomRollupPendingMetaKey, value: "1") }
            return
        }
        await rollupPendingNow(handle, estate: estate, pending: pending, wasPending: wasPending,
                               openGeneration: openGeneration)
    }

    private func rollupPendingNow(_ handle: EstateHandle, estate: Estate, pending: [UUID: Date],
                                  wasPending: Bool, openGeneration: UInt64?) async {
        guard isStillOpen(handle, since: openGeneration) else { return }
        roomRollupsInFlight[handle, default: 0] += 1
        let rolledUp: Bool
        do {
            try await estate.rollupContainers(pending)
            rolledUp = true
        } catch {
            GLKLog.kit.warning("coalesced room rollup failed: \(error, privacy: .public)")
            rolledUp = false
        }
        guard isStillOpen(handle, since: openGeneration) else { return }
        roomRollupsInFlight[handle, default: 0] -= 1
        if rolledUp { roomRollupsLanded[handle, default: 0] += 1 }
        pendingRoomRollups[handle] = rolledUp ? nil : pending
        if rolledUp && wasPending && !rootRebuildsOwed.contains(handle) { try? await estate.setMeta(key: Self.roomRollupPendingMetaKey, value: "0") }
    }
}
