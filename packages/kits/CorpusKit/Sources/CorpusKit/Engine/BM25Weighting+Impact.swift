extension BM25Weighting {
    public static func impact(
        termFrequency: Int, docLength: Int, idf: Double, averageDocLength: Double, parameters: BM25Parameters
    ) -> Int32 {
        let tf = Double(termFrequency)
        let denom = tf + parameters.k1 * (1.0 - parameters.b + parameters.b * Double(docLength) / (averageDocLength < 1.0 ? 1.0 : averageDocLength))
        return quantizeImpact(idf * (tf * (parameters.k1 + 1.0)) / (denom < 0.0001 ? 0.0001 : denom))
    }
}
