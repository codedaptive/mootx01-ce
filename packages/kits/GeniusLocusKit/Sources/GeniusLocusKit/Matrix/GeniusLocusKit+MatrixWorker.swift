import Foundation

extension GeniusLocusKit {
    func matrixWorker(for handle: EstateHandle) throws -> MatrixRefreshWorker {
        guard registry[handle] != nil, mountStates[handle] != .draining, let storage = storages[handle] else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        if let worker = matrixRefreshWorkers[handle] { return worker }
        let worker = MatrixRefreshWorker(storage: storage, estateID: handle.estateUUID)
        matrixRefreshWorkers[handle] = worker
        return worker
    }

    func acceptMatrixRefresh(_ tier: MatrixTier, worker: MatrixRefreshWorker, handle: EstateHandle) {
        // A recall's cached fetch never outlives this change.
        bumpRecallGeneration(handle)
        guard registry[handle] != nil, mountStates[handle] != .draining, matrixRefreshWorkers[handle] === worker else { return }
        matrixTiers[handle] = tier
    }

    func requestMatrixTraining(_ handle: EstateHandle, now: Date) async throws -> MatrixRefreshDisposition {
        try await requestMatrixRefresh(forVerb: "runTrainingTick", handle, now: now, trainingOnly: true)
    }
}
