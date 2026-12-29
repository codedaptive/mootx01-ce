import PersistenceKit

extension InvertedIndexStore {
    public func buildIndex(
        parameters: BM25Parameters = BM25Parameters()
    ) async throws -> (index: InvertedIndex, termMapping: [String: UInt32]) {
        try await BM25Weighting.build(
            termFreqs: loadTermFreqsTransient(), docLengths: loadDocLengthsTransient(), parameters: parameters)
    }

    private func coldBuild() async throws {
        do {
            switch try await buildAside(waitForWriters: false, mayContinue: { true }) {
            case .busy: return
            case .built(let index, let token):
                coldBuildDone = true
                if await catchUpAndPublish(index, token: token) { return }
            case .refused, .gaveWay:
                coldBuildDone = true
            }
        } catch {
            coldBuildDone = true
            if resident == nil { dropResident(refused: false) }
            throw error
        }
        if resident == nil { dropResident(refused: false) }
    }

    private func queryIndex(_ terms: [String], k: Int, parameters: BM25Parameters,
                            algorithm: InvertedIndex.Algorithm?, isAllowed: (String) -> Bool) async throws -> [SparseHit] {
        func query(_ index: BM25ResidentIndex) -> [SparseHit] {
            if let algorithm {
                return index.topK(queryTerms: terms, k: k, parameters: parameters, algorithm: algorithm)
            }
            return index.topK(queryTerms: terms, k: k, parameters: parameters, isAllowed: isAllowed)
        }
        if let resident { return query(resident) }
        let current = try await liveCounts()
        if let resident { return query(resident) }
        if buildsOnQuery, residency != .nonResident(.diskBacked) {
            try await coldBuild()
            if let resident { return query(resident) }
        }
        return try await sqliteScore(terms, k: k, parameters: parameters, counts: current, isAllowed: isAllowed)
    }

    public func topK(
        queryTerms: [String], k: Int, parameters: BM25Parameters = BM25Parameters(),
        algorithm: InvertedIndex.Algorithm = .blockMaxWand
    ) async throws -> [SparseHit] {
        try await queryIndex(queryTerms, k: k, parameters: parameters, algorithm: algorithm) { _ in true }
    }

    public func topK(
        queryTerms: [String], k: Int, parameters: BM25Parameters = BM25Parameters(),
        isAllowed: (String) -> Bool
    ) async throws -> [SparseHit] {
        try await queryIndex(queryTerms, k: k, parameters: parameters, algorithm: nil, isAllowed: isAllowed)
    }
}
