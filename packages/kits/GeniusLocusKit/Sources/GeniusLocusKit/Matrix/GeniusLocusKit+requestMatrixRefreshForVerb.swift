import Foundation

extension GeniusLocusKit {
    func requestMatrixRefresh(forVerb verb: String, _ handle: EstateHandle, now: Date, frozen: Bool = false,
                              limits: MatrixRefreshLimits = .init(), trainingOnly: Bool = false) async throws -> MatrixRefreshDisposition {
        let worker = try matrixWorker(for: handle)
        do {
            return try await worker.request(now: now, frozen: frozen || matrixFrozenHandles.contains(handle), limits: limits,
                                            trainingOnly: trainingOnly) { [weak self, weak worker] tier in
                guard let self, let worker else { return }
                await self.acceptMatrixRefresh(tier, worker: worker, handle: handle)
            }
        } catch {
            throw remapMatrixRefresh(verb: verb, estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
