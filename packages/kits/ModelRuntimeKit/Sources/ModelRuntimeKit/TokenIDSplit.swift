/// A host-side split of token ids into small integer digits for models whose
/// engine refuses Int32 inputs (the Neural Engine does). Such a model takes
/// its ids as Float16 planes instead, and Float16 holds every integer up to
/// 2048 exactly, so each digit stays at or below 2047. The model rebuilds the
/// id from the digits inside its graph.
///
/// Every digit is a non-negative integer no greater than 2047; a caller makes
/// one `Float16` from each with no rounding.
public enum TokenIDSplit: Equatable, Sendable {
    /// Two planes `[hi, lo]`, `id = hi * 256 + lo`. Accepts `0...524_287`
    /// (hi at most 2047, lo at most 255). The Core AI exports take this form.
    case hiLo
    /// Three planes `[high, mid, low]`, `id = (high * 64 + mid) * 64 + low`.
    /// Accepts `0...8_388_607` (high at most 2047, mid and low at most 63).
    /// The ONNX exports take this form.
    case base64

    /// The largest id the form can represent with its top digit at most 2047.
    private var maximumID: Int {
        switch self {
        case .hiLo: 524_287
        case .base64: 8_388_607
        }
    }

    /// The place value of each plane, most significant first: the top digit
    /// is `id / divisors[0]`, and each later digit is what remains divided by
    /// the next place value.
    private var divisors: [Int] {
        switch self {
        case .hiLo: [256, 1]
        case .base64: [4_096, 64, 1]
        }
    }

    /// The digit planes of `ids`, most significant first; each plane holds
    /// `ids.count` digits in id order. Throws `RuntimeFailure.inferenceFailed`
    /// when any id is below 0 or above the form's bound, before any digit is
    /// made, so one bad id refuses the whole call.
    public func digits(_ ids: [Int]) throws -> [[UInt16]] {
        // The range check comes first: every later UInt16 conversion is then
        // of a value in 0...2047 and cannot trap.
        guard ids.allSatisfy({ (0...maximumID).contains($0) }) else {
            throw RuntimeFailure.inferenceFailed
        }
        var planes = divisors.map { _ in [UInt16]() }
        for index in planes.indices { planes[index].reserveCapacity(ids.count) }
        for id in ids {
            var rest = id
            for (plane, divisor) in divisors.enumerated() {
                planes[plane].append(UInt16(rest / divisor))
                rest %= divisor
            }
        }
        return planes
    }
}
