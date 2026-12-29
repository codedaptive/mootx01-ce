import Foundation

// MARK: - Colex flip-mask enumeration (§1.3)

/// Call `body(flipMask)` for each flip-mask of Hamming weight 0..maxHamming
/// over `subBits` bit positions, in colex order.
///
/// Colex order (§1.3): increasing subset size d = 0,1,...,maxHamming.
/// Within fixed d, combinations of bit positions in ascending integer order
/// of the flip mask (equivalently: ascending value of OR of chosen
/// (1 << position) bits). Position 0 = LSB.
///
/// For d=0: one call with flipMask=0.
/// For d > subBits: no calls (no combinations exist).
///
/// This function is the canonical enumeration per §1.3 of the retrieval
/// algorithms reference. The final k-NN output order is sort-invariant,
/// but pinning enumeration order ensures reproducible intermediate state
/// for trace logging and conformance vector generation.
///
/// Implementation uses Gosper's hack to advance through all d-bit
/// combinations in ascending integer order.
///
/// Internal (not private) so the `matchesActualEnumerationCount` parity
/// test in CumulativeChooseTests can verify cumulativeChoose against the real
/// enumeration count without duplicating the algorithm.
internal func colexFlipMasks(subBits: Int, maxHamming: Int, body: (UInt64) -> Void) {
    guard subBits > 0 && subBits <= 64 && maxHamming >= 0 else { return }
    let n = subBits

    for d in 0...maxHamming {
        if d == 0 {
            body(0)
            continue
        }
        if d > n { break } // no combinations of d from n when d > n

        // Start mask: lowest d bits set (ascending-first in colex order).
        var mask: UInt64
        if d == 64 {
            mask = UInt64.max
        } else {
            mask = (UInt64(1) << d) &- 1
        }

        // Upper limit: first mask with bit n set (excluded).
        // For n=64, the limit wraps to 0, so we guard on d==n specially.
        let limit: UInt64
        if n < 64 {
            limit = UInt64(1) << n
        } else {
            limit = 0  // n==64: all 64-bit masks are valid; stop after mask overflow
        }

        // Iterate over all d-bit combinations in ascending order (Gosper's hack).
        while true {
            // Bounds check: for n < 64 stop at limit; for n==64 stop on overflow.
            if n < 64 && mask >= limit { break }

            body(mask)

            // Gosper's hack: compute the next combination in ascending order.
            //   c    = lowest set bit of mask
            //   r    = mask + c        (clears the trailing run of 1s, then carries)
            //   next = (((r ^ mask) >> 2) / c) | r
            // This advances mask to the next integer with the same popcount.
            let c = mask & (0 &- mask)        // lowest set bit
            let (r, overflow) = mask.addingReportingOverflow(c)
            if overflow { break }             // mask + c overflowed: done

            let xrm = r ^ mask
            // xrm >> 2 divides by 4; c is a power of 2.
            // c is a power of two (c >= 1), so the division is a right shift by
            // log2(c) and never divides by zero.
            let next = (xrm >> 2) / c | r

            // For n == 64: check if we've cycled back (all combinations exhausted).
            if n == 64 && next <= mask { break }

            mask = next
        }
    }
}
