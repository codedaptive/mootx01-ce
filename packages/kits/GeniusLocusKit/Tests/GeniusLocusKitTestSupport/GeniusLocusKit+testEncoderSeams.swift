import GeniusLocusKit

public extension GeniusLocusKit {
    /// Test seam: `provisionedEncoderBatch(for:)` answers through `read` instead of the manifest; `nil` clears it.
    func setTestEncoderBatchRead(_ read: (@Sendable (EstateHandle) async -> Int)?) {
        testEncoderBatchRead = read
    }

    /// Test seam: activation reads the thread setting from `environment` instead of the process; `nil` clears it.
    func setTestEncoderEnvironment(_ environment: [String: String]?) {
        testEncoderEnvironment = environment
    }
}
