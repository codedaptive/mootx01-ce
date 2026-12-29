import Foundation

extension Estate {
    public func recomputeAllMerkleRoots(now: Date) async throws {
        _ = try await recomputeAllMerkleRootsUntil(now: now, shouldContinue: { true })
    }

    public func rollupAllMerkleRoots(now: Date) async throws {
        try await recomputeAllMerkleRoots(now: now)
    }
}
