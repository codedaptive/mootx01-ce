import Foundation

/// Compute the float distance between two float32 vectors.
///
/// All three float metrics are computed here:
/// - cosine: 1 − dot(a,b) / (‖a‖ × ‖b‖). Range 0…2 (0 = identical
///   direction); the similarity is clamped to [−1, 1] first.
/// - l2: √Σ(aᵢ−bᵢ)². Non-negative. Lower = nearer.
/// - dot: −Σ(aᵢ×bᵢ). Negated so that "smaller = nearer" sorting works
///   consistently for pre-normalised vectors where maximising dot product
///   is the goal. Consumers who need the raw dot should negate the result.
///
/// Float determinism: reproducible within one build/config on one
/// platform. NOT guaranteed bit-identical across machines. This is
/// the documented float-lane boundary per arch spec §6.
public extension FloatMetric {
    /// The distance this metric assigns between `probe` and `candidate`: the
    /// same kernel the brute-force index scores every stored vector with, so a
    /// caller that reads one stored vector and scores it here (the recall
    /// dense back-fill) gets the value the nearest-neighbour search would have
    /// reported for it. Cosine: `1 − cos`; L2: Euclidean; dot: the negated
    /// inner product. The two vectors must have the same count.
    func distance(probe: [Float], candidate: [Float]) -> Float {
        floatDistance(probe: probe, candidate: candidate, metric: self)
    }
}
