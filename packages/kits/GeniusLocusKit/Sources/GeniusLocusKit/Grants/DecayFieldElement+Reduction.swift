// MARK: - Clean-room provenance (load-bearing legal text — do not edit)
//
// Custody mode 3 is implemented clean-room from the algorithmic
// description in Darwish and Zarras, "Digital Forgetting Using Key
// Decay," ACM SAC 2023, DOI: 10.1145/3555776.3577641, licensed CC BY
// 4.0. No code from the authors' Python prototype is used or
// referenced. The implementation derives from the published algorithmic
// description only. The activating party's
// `experimentalIPClearanceConfirmed: true` assertion is recorded in the
// grant audit record and is their legal responsibility, not the
// substrate's. See federation disclosure controls
// Appendix B.3 and B.8.

extension DecayFieldElement {
    /// Multiply a little-endian limb array by a 64-bit scalar; returns the
    /// product with a trailing carry limb appended.
    private static func scalarMul(_ a: [UInt64], _ scalar: UInt64) -> [UInt64] {
        var result = [UInt64](repeating: 0, count: a.count + 1)
        var carry: UInt64 = 0
        for index in 0..<a.count {
            let (hi, lo) = a[index].multipliedFullWidth(by: scalar)
            let (s1, o1) = lo.addingReportingOverflow(carry)
            result[index] = s1
            carry = hi &+ (o1 ? 1 : 0)
        }
        result[a.count] = carry
        return result
    }

    /// Add two little-endian arrays of possibly different lengths; returns
    /// the full sum (length = max + 1 to hold any final carry).
    private static func addVarLength(_ a: [UInt64], _ b: [UInt64]) -> [UInt64] {
        let n = Swift.max(a.count, b.count)
        var result = [UInt64](repeating: 0, count: n + 1)
        var carry: UInt64 = 0
        for index in 0..<n {
            let av = index < a.count ? a[index] : 0
            let bv = index < b.count ? b[index] : 0
            let (s1, o1) = av.addingReportingOverflow(bv)
            let (s2, o2) = s1.addingReportingOverflow(carry)
            result[index] = s2
            carry = (o1 ? 1 : 0) + (o2 ? 1 : 0)
        }
        result[n] = carry
        return result
    }

    /// Reduce an arbitrary-width little-endian value into `[0, p)` using
    /// the pseudo-Mersenne identity `2²⁵⁶ ≡ 189 (mod p)`: fold every limb
    /// above the low four (which carry a factor of 2²⁵⁶) back into the low
    /// limbs multiplied by 189, repeating until only four limbs remain,
    /// then subtract p while the value is still ≥ p.
    static func reduce(_ input: [UInt64]) -> [UInt64] {
        var value = input
        if value.count < 4 { value += [UInt64](repeating: 0, count: 4 - value.count) }
        while value.count > 4 {
            let low = Array(value[0..<4])
            let high = Array(value[4...])              // numeric value of the > 2²⁵⁶ part / 2²⁵⁶
            let folded = scalarMul(high, reductionConstant)  // high · 189, placed at limb 0
            value = addVarLength(low, folded)
            // Trim a leading zero limb so the loop makes progress.
            while value.count > 4 && value.last == 0 { value.removeLast() }
        }
        // Exactly four limbs now; value < 2²⁵⁶ < 2p, so at most a couple of
        // conditional subtractions are required.
        var result = Array(value[0..<4])
        while greaterOrEqual(result, prime) {
            let (diff, _) = subLimbs(result, prime)
            result = diff
        }
        return result
    }

    /// Modular exponentiation by square-and-multiply, MSB to LSB over the
    /// 256-bit exponent. Used only for the Fermat inverse.
    static func pow(_ base: DecayFieldElement, _ exponent: [UInt64]) -> DecayFieldElement {
        var result = DecayFieldElement.one
        for limbIndex in stride(from: exponent.count - 1, through: 0, by: -1) {
            let limb = exponent[limbIndex]
            for bit in stride(from: 63, through: 0, by: -1) {
                result = result.multiplying(result)
                if (limb >> UInt64(bit)) & 1 == 1 {
                    result = result.multiplying(base)
                }
            }
        }
        return result
    }
}
