import CorpusKit
import Foundation

extension GeniusLocusKit {
    func drainProviderTraining(
        _ corpus: CorpusContentEngine, in handle: EstateHandle, since openGeneration: UInt64?, now: Date
    ) async throws -> Int {
        try await runProviderJobsWhileOpen(
            estateUUID: handle.estateUUID,
            isOpen: { isStillOpen(handle, since: openGeneration) },
            runJob: { try await corpus.runProviderTrainDuty(now: now) })
    }
}
