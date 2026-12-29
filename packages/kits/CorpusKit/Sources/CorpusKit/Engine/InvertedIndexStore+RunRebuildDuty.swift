extension InvertedIndexStore {
    func runRebuildDuty(
        mayContinue: @escaping @Sendable () async -> Bool
    ) async throws -> BM25RebuildOutcome {
        if residency == .nonResident(.diskBacked) { return .notNeeded }
        if !dropPending, resident?.passesRebuildBound == false { return .notNeeded }
        switch try await buildAside(mayContinue: mayContinue) {
        case .gaveWay: return .gaveWay
        case .refused: return .refused
        case .busy: return .busy
        case let .built(index, token):
            if await catchUpAndPublish(index, token: token) { return .swapped }
            if refusedToken == token { return .refused }
            return .replayFailed
        }
    }
}
