import Foundation

// MARK: - Float distance kernels (FloatBruteForceIndex+Scan, FloatMetric+Distance)

func floatDistance(
    probe: [Float],
    candidate: [Float],
    metric: FloatMetric
) -> Float {
    precondition(probe.count == candidate.count,
                 "floatDistance: probe.count \(probe.count) != candidate.count \(candidate.count)")
    switch metric {
    case .cosine:
        return cosineDistance(probe, candidate)
    case .l2:
        return l2Distance(probe, candidate)
    case .dot:
        // Negate so that "more similar = smaller distance" for sort-ascending.
        return -dotProduct(probe, candidate)
    }
}

/// Cosine distance: 1 − cos(a, b) = 1 − dot(a,b)/(‖a‖·‖b‖).
///
/// Returns 1.0 when either vector is zero (safe fallback; undefined
/// cosine is treated as maximum distance to avoid surfacing zero vectors
/// as spurious nearest neighbours).
private func cosineDistance(_ a: [Float], _ b: [Float]) -> Float {
    var dot: Float = 0
    var normA: Float = 0
    var normB: Float = 0
    for i in 0..<a.count {
        dot  += a[i] * b[i]
        normA += a[i] * a[i]
        normB += b[i] * b[i]
    }
    let denom = normA.squareRoot() * normB.squareRoot()
    guard denom > 0 else { return 1.0 }
    // Clamp to avoid sqrt rounding producing values slightly outside [-1, 1].
    let cosineSimilarity = (dot / denom).clamped(to: -1.0...1.0)
    return 1.0 - cosineSimilarity
}

/// L2 (Euclidean) distance: √Σ(aᵢ−bᵢ)².
private func l2Distance(_ a: [Float], _ b: [Float]) -> Float {
    var sum: Float = 0
    for i in 0..<a.count {
        let diff = a[i] - b[i]
        sum += diff * diff
    }
    return sum.squareRoot()
}

/// Inner (dot) product: Σ(aᵢ × bᵢ).
///
/// The caller negates for "smaller = nearer" sorting.
private func dotProduct(_ a: [Float], _ b: [Float]) -> Float {
    var sum: Float = 0
    for i in 0..<a.count { sum += a[i] * b[i] }
    return sum
}

// MARK: - Float.clamped helper

private extension Float {
    /// Clamp to a closed range without importing any additional module.
    func clamped(to range: ClosedRange<Float>) -> Float {
        return Swift.max(range.lowerBound, Swift.min(range.upperBound, self))
    }
}
