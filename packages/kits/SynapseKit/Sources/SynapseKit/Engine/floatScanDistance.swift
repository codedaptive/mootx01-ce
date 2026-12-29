import Foundation

/// Distance between `probe` and the stored vector `bytes` (little-endian
/// f32, `probe.count` lanes) under `metric`, lower meaning closer for all
/// three metrics:
///
///   - cosine: `1 − cos(a, b)`, clamped, 1.0 when either norm is zero.
///   - l2: `√Σ(aᵢ−bᵢ)²`.
///   - dot: `−Σ aᵢbᵢ`, negated so the largest dot product ranks first.
///
/// The arithmetic is `FloatBruteForceIndex`'s, lane for lane: one Float
/// accumulator per sum seeded with +0, lanes in order, the same clamp, so the
/// same bits come out and a scan agrees with the resident index. `bytes`
/// must hold at least `4 · probe.count` bytes; trailing bytes are ignored.
internal func floatScanDistance(
    probe: UnsafeBufferPointer<Float>,
    bytes: UnsafeRawBufferPointer,
    metric: FloatMetric
) -> Float {
    let lanes = probe.count
    // Lane `i` of the stored vector. `loadUnaligned` because a payload's
    // backing store promises no alignment; `littleEndian:` because the
    // payload format is little-endian on every host.
    @inline(__always) func lane(_ i: Int) -> Float {
        Float(bitPattern: UInt32(littleEndian: bytes.loadUnaligned(fromByteOffset: i &* 4, as: UInt32.self)))
    }
    // The loops below are `while` loops on purpose. A `for i in 0..<n` over a
    // Range allocates one block per iteration in an unoptimised (Debug)
    // build, measured with the allocation probe; the allocation test of the
    // scan runs in that build, and a scan that allocates per lane would pass
    // for the wrong reason or fail for it. Optimised builds compile both
    // forms to the same loop.
    var i = 0
    switch metric {
    case .cosine:
        var dot: Float = 0
        var normA: Float = 0
        var normB: Float = 0
        while i < lanes {
            let p = probe[i]
            let v = lane(i)
            dot += p * v
            normA += p * p
            normB += v * v
            i += 1
        }
        let denom = normA.squareRoot() * normB.squareRoot()
        guard denom > 0 else { return 1.0 }
        // Same expression as the resident kernel's clamp, which also decides
        // what a NaN quotient becomes.
        return 1.0 - Swift.max(-1.0, Swift.min(1.0, dot / denom))
    case .l2:
        var sum: Float = 0
        while i < lanes {
            let diff = probe[i] - lane(i)
            sum += diff * diff
            i += 1
        }
        return sum.squareRoot()
    case .dot:
        var sum: Float = 0
        while i < lanes {
            sum += probe[i] * lane(i)
            i += 1
        }
        return -sum
    }
}
