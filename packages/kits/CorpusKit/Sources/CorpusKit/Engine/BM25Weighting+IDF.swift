import Foundation

extension BM25Weighting {
    public static func idf(numDocs: Int, docFreq: Int) -> Double {
        log(1.0 + (Double(numDocs) - Double(docFreq) + 0.5) / (Double(docFreq) + 0.5))
    }
}
