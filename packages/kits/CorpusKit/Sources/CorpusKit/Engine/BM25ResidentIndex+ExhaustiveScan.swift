extension BM25ResidentIndex {
    public func exhaustiveScan(
        queryTerms: [String], k: Int, parameters: BM25Parameters = BM25Parameters()
    ) -> [SparseHit] {
        rank(queryTerms, k: k, parameters: parameters, algorithm: nil) { _ in true }
    }
}
