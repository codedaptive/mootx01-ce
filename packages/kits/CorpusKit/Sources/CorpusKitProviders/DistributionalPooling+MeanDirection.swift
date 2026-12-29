// DistributionalPooling+MeanDirection.swift
//
// The corpus-mean direction `DistributionalPooling.pool` centres against
// (pooling function: DistributionalPooling.swift).
//
// ## The corpus-mean direction
//
//   m = Σ_t df(t) · idf(t) · vector(t), keys in UTF-8 order;  m̂ = l2Normalize(m)
//
// Under the binary term weighting the pooling function uses (each distinct
// term counted once per document), Σ_d raw_d = Σ_t df(t)·idf(t)·vector(t)
// exactly, so m̂ IS the direction of the mean raw document vector — and it is
// a closed form over the maintained counts (df, N) and the vector table.
// That closed form is what lets the counts path (restore counts → finalize)
// produce a basis byte-identical to the corpus path: no second pass over the
// documents is needed to fit the mean.
//
import Foundation
import SubstrateKernel

extension DistributionalPooling {

    /// Fit the unit corpus-mean direction from the vector table and the
    /// maintained document frequencies:
    /// `m̂ = l2Normalize(Σ_t df(t)·idf(t)·vector(t))`, keys in UTF-8 order.
    ///
    /// Returns an empty array when nothing contributed (no terms, or every
    /// term has df 0 or idf 0), which `pool` treats as "no centring".
    ///
    /// - Parameters:
    ///   - vectors: term → context vector, every vector `dimension` long.
    ///   - idf: term → smoothed IDF weight.
    ///   - documentFrequency: term → number of documents containing it.
    ///   - dimension: vector dimensionality.
    public static func meanDirection(
        vectors: [String: [Float]],
        idf: [String: Float],
        documentFrequency: (String) -> Int,
        dimension: Int
    ) -> [Float] {
        let orderedTerms = vectors.keys.sorted { $0.utf8.lexicographicallyPrecedes($1.utf8) }
        var sum = [Float](repeating: 0, count: dimension)
        for term in orderedTerms {
            guard let cv = vectors[term], cv.count == dimension else { continue }
            guard let weight = idf[term], weight > 0 else { continue }
            let df = documentFrequency(term)
            guard df > 0 else { continue }
            // Float(df) * idf first, then scaled into the accumulator — the
            // same two-step product in the Rust port.
            let coefficient = Float(df) * weight
            for d in 0..<dimension {
                sum[d] += coefficient * cv[d]
            }
        }
        let unit = FloatVecOps.l2Normalize(sum)
        return unit.contains { $0 != 0 } ? unit : []
    }
}
