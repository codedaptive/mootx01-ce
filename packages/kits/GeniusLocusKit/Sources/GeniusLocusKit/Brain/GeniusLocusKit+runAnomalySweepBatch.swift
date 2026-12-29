import Foundation

extension GeniusLocusKit {
    func runAnomalySweepBatch(_ handle: EstateHandle, limit: Int, now: Date) async throws -> Int {
        try await anomalySweepBatchOutcome(handle, limit: limit, now: now).scored
    }
}
