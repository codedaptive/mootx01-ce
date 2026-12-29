import Foundation
import QueueKit

extension GeniusLocusKit {
    func anomalySweepBatchOutcome(_ handle: EstateHandle, limit: Int,
                                  now: Date) async throws -> (scored: Int, gaveWay: Bool) {
        let estate = try estate(for: handle)
        let openGeneration = derivedRebuildGenerations[handle]
        let checkpoints = try await factCheckpoints(handle)
        guard let owed = try await anomalySweepOwedContainers(handle, now: now) else { return (0, true) }
        let scored = owed.prefix(max(0, limit))
        for container in scored {
            _ = try await scoreContainer(estate: estate, checkpoints: checkpoints, container: container,
                                         threshold: Self.anomalySweepDefaultThreshold, whole: false, now: now)
        }
        if !scored.isEmpty {
            GLKLog.kit.debug("anomalySweepBatch: \(scored.count, privacy: .public) container(s) scored")
        }
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        for container in scored {
            try await settleAnomalySweepContainer(container, checkpoints: checkpoints, for: handle,
                                                  openGeneration: openGeneration)
        }
        if scored.isEmpty {
            dutyBatchRan(.anomalySweep, in: handle)
        } else {
            dutyBatchPaid(.anomalySweep, units: scored.count, in: handle)
        }
        return (scored.count, false)
    }

    private func settleAnomalySweepContainer(_ container: AnomalyContainer, checkpoints: QueueCheckpointStore,
                                             for handle: EstateHandle, openGeneration: UInt64?) async throws {
        let (_, row) = try await readRoster(checkpoints, containerNodeId: container.nodeId)
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        if row?.dirty != true { anomalySweepOwedByHandle[handle]?.remove(container) }
    }
}
