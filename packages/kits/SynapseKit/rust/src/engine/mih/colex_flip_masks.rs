//! `colex_flip_masks`: colex enumeration of the flip masks of one radius.

// ── Colex flip-mask enumeration (§1.3) ──────────────────────────────────────

/// Call `f(flip_mask)` for each flip-mask of Hamming weight 0..=max_hamming
/// over `sub_bits` bit positions, in colex order (ascending flip-mask integer).
///
/// For d=0: one call with flip_mask=0. For d > sub_bits: no calls.
///
/// Uses Gosper's hack to iterate all d-bit combinations in ascending order.
pub(super) fn colex_flip_masks(sub_bits: u32, max_hamming: u32, mut f: impl FnMut(u64)) {
    if sub_bits == 0 || sub_bits > 64 { return; }
    let n = sub_bits as u32;

    for d in 0..=max_hamming {
        if d == 0 {
            f(0);
            continue;
        }
        if d > n { break; }

        // Start mask: lowest d bits set.
        let start_mask: u64 = if d == 64 {
            u64::MAX
        } else {
            (1u64 << d) - 1
        };

        // Upper limit: for n < 64, first mask >= 1<<n is excluded.
        // For n==64, all 64-bit values are valid; iterate until Gosper wraps.
        let limit: u64 = if n < 64 { 1u64 << n } else { 0u64 }; // 0 = sentinel for n==64

        let mut mask = start_mask;
        loop {
            if n < 64 && mask >= limit { break; }

            f(mask);

            // Gosper's hack: advance to next combination of same popcount.
            //   c    = lowest set bit of mask
            //   r    = mask + c  (clears trailing run of 1s, adds carry)
            //   next = (((r ^ mask) >> 2) / c) | r
            let c = mask & mask.wrapping_neg();
            let (r, overflow) = mask.overflowing_add(c);
            if overflow { break; }

            let xrm = r ^ mask;
            // c is a power of 2; xrm >> 2 divides exactly by c via right-shift.
            let next = (xrm >> 2) / c | r;

            // For n==64: detect wraparound (all combinations exhausted).
            if n == 64 && next <= mask { break; }

            mask = next;
        }
    }
}
