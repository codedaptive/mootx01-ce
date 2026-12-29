extension BM25Weighting {
    static func boundsAreExact(_ parameters: BM25Parameters) -> Bool {
        parameters.k1.isFinite && parameters.b.isFinite && parameters.k1 >= 0 && (0...1).contains(parameters.b)
    }
}
