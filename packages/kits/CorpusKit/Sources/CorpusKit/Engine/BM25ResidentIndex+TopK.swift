extension BM25ResidentIndex {
    public func topK(
        queryTerms: [String], k: Int, parameters: BM25Parameters = BM25Parameters(),
        algorithm: InvertedIndex.Algorithm = .blockMaxWand
    ) -> [SparseHit] {
        let pruning = BM25Weighting.boundsAreExact(parameters) ? algorithm : nil
        return rank(queryTerms, k: k, parameters: parameters, algorithm: pruning) { _ in true }
    }
}
