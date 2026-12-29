extension BM25Weighting {
    public static func impactBound(
        maxTermFrequency: Int, minDocLength: Int, idf: Double, averageDocLength: Double, parameters: BM25Parameters
    ) -> Int32 {
        let value = impact(termFrequency: maxTermFrequency, docLength: minDocLength, idf: idf,
                           averageDocLength: averageDocLength, parameters: parameters)
        return value == .max ? value : value + 1
    }
}
