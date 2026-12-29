struct BM25TermScorer: Sendable {
    let term: String
    let idf: Double
    let averageDocLength: Double
    let parameters: BM25Parameters
    let docLengths: [Int32]

    func impact(tf: Int, length: Int) -> Int32 {
        BM25Weighting.impact(termFrequency: tf, docLength: length, idf: idf,
                             averageDocLength: averageDocLength, parameters: parameters)
    }

    func bound(maxTF: Int32, minDL: Int32) -> Int32 {
        BM25Weighting.impactBound(maxTermFrequency: Int(maxTF), minDocLength: Int(minDL), idf: idf,
                                  averageDocLength: averageDocLength, parameters: parameters)
    }
}
