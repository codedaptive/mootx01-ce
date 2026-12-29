import Foundation
import LocusKit
import SubstrateTypes

public extension GeniusLocusKit {
    func glkFingerprintBitSeries(
        in handle: EstateHandle,
        bit: Int,
        bucketSeconds: Int,
        bucketCount: Int,
        endingAt: Date,
        now: Date
    ) async throws -> [Bool] {
        let store = try await ensureFingerprintStore(for: handle, now: now)
        return try await store.fingerprintBitSeries(
            bit: bit,
            bucketSeconds: bucketSeconds,
            bucketCount: bucketCount,
            endingAt: endingAt
        )
    }
}
