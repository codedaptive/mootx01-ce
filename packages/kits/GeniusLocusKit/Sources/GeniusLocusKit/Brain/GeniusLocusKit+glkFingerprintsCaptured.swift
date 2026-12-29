import Foundation
import LocusKit
import SubstrateTypes

public extension GeniusLocusKit {
    func glkFingerprintsCaptured(
        in handle: EstateHandle,
        window: ClosedRange<Date>,
        now: Date
    ) async throws -> [Fingerprint256] {
        let store = try await ensureFingerprintStore(for: handle, now: now)
        return try await store.fingerprintsCaptured(in: window)
    }
}
