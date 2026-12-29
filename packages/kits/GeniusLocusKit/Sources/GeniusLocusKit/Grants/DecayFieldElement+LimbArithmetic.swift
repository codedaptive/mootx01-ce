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
    // MARK: - Limb arithmetic primitives

    /// Add two equal-length little-endian limb arrays; returns the sum and
    /// the carry out of the top limb.
    static func addLimbs(_ a: [UInt64], _ b: [UInt64]) -> ([UInt64], UInt64) {
        precondition(a.count == b.count)
        var result = [UInt64](repeating: 0, count: a.count)
        var carry: UInt64 = 0
        for index in 0..<a.count {
            let (s1, o1) = a[index].addingReportingOverflow(b[index])
            let (s2, o2) = s1.addingReportingOverflow(carry)
            result[index] = s2
            carry = (o1 ? 1 : 0) + (o2 ? 1 : 0)
        }
        return (result, carry)
    }

    /// Subtract `b` from `a` (equal length); returns the difference and the
    /// borrow out of the top limb (1 if `a < b`).
    static func subLimbs(_ a: [UInt64], _ b: [UInt64]) -> ([UInt64], UInt64) {
        precondition(a.count == b.count)
        var result = [UInt64](repeating: 0, count: a.count)
        var borrow: UInt64 = 0
        for index in 0..<a.count {
            let (d1, o1) = a[index].subtractingReportingOverflow(b[index])
            let (d2, o2) = d1.subtractingReportingOverflow(borrow)
            result[index] = d2
            borrow = (o1 ? 1 : 0) + (o2 ? 1 : 0)
        }
        return (result, borrow)
    }

    /// `a >= b` for 4-limb little-endian values.
    static func greaterOrEqual(_ a: [UInt64], _ b: [UInt64]) -> Bool {
        for index in stride(from: a.count - 1, through: 0, by: -1) {
            if a[index] != b[index] { return a[index] > b[index] }
        }
        return true
    }

    /// Schoolbook 4×4-limb multiply producing an 8-limb product. Each
    /// 64×64 partial product is taken at full 128-bit width via
    /// `multipliedFullWidth`, then accumulated with explicit carries.
    static func mulFull(_ a: [UInt64], _ b: [UInt64]) -> [UInt64] {
        var result = [UInt64](repeating: 0, count: a.count + b.count)
        for i in 0..<a.count {
            var carry: UInt64 = 0
            for j in 0..<b.count {
                let (hi, lo) = a[i].multipliedFullWidth(by: b[j])
                // result[i+j] += lo + carry, then propagate hi into carry.
                let (s1, o1) = result[i + j].addingReportingOverflow(lo)
                let (s2, o2) = s1.addingReportingOverflow(carry)
                result[i + j] = s2
                carry = hi &+ (o1 ? 1 : 0) &+ (o2 ? 1 : 0)
            }
            result[i + b.count] = result[i + b.count] &+ carry
        }
        return result
    }

}
