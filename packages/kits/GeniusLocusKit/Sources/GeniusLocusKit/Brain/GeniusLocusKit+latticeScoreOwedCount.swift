import Foundation

extension GeniusLocusKit {
    public func latticeScoreOwedCount(_ handle: EstateHandle) async throws -> Int {
        try await latticeScoreOwedCount(handle, until: { true }) ?? 0
    }
}
