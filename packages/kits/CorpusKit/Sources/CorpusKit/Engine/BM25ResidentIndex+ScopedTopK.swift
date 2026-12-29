extension BM25ResidentIndex {
    public func topK(
        queryTerms: [String], k: Int, parameters: BM25Parameters = BM25Parameters(), isAllowed: (String) -> Bool
    ) -> [SparseHit] {
        rank(queryTerms, k: k, parameters: parameters, algorithm: nil, isAllowed: isAllowed)
    }
}
