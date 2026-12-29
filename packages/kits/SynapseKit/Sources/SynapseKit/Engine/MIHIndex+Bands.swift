import Foundation
import EngramLib

extension MIHIndex {
    // MARK: - Band candidate enumeration (§1.3)

    /// Enumerate candidate ids from `table` within band radius `rho` of
    /// `querySub` (colex order), full-distance-check each new one, offer
    /// to `heap`. Increments `maskCount` once per flip-mask evaluated.
    ///
    /// Enumeration order (§1.3 canonical): increasing subset size d =
    /// 0,1,...,rho; within fixed d, colex order of bit-position subsets
    /// (ascending order of the flip-mask integer). Position indices are
    /// 0..(subBits-1) with 0 = LSB.
    func enumerateBandCandidatesCounted(
        table:     SubstringTable,
        querySub:  UInt64,
        rho:       Int,
        probe:     Engram,
        filter:    MetadataFilter?,
        seen:      inout [Bool],
        seenCount: inout Int,
        heap:      inout BoundedMaxHeap,
        maskCount: inout Int
    ) {
        colexFlipMasks(subBits: Int(subBits), maxHamming: rho) { flipMask in
            maskCount += 1
            let lookupKey = querySub ^ flipMask
            guard let posting = table.map[lookupKey] else { return }
            // posting is sorted ascending by slot (§1.2 invariant) — a
            // deterministic order; postings hold live slots only.
            for slot32 in posting {
                let slot = Int(slot32)
                // Deduplicate by slot, one per full VectorRecordKey, so two
                // records sharing the same itemID (but differing in vectorIndex
                // or modelID) are each checked independently — neither is
                // suppressed as "already seen."
                if seen[slot] { continue }
                seen[slot] = true
                seenCount += 1
                let recordKey = slotKeys[slot]
                // Per-record metadata filter.
                if let f = filter, !f.accepts(recordKey) { continue }
                // I-7: ALL Hamming distances through EngramLib (SubstrateKernel).
                let dist = EngramLib.distance(probe, slotCodes[slot])
                // vecHash is the FNV-1a of the engram's wire bytes — the same
                // 32 bytes the brute-force engine hashes from the payload, so
                // both engines produce identical tie orders (conformance gate).
                heap.offer(dist: dist, vecHash: slotHashes[slot], key: recordKey)
            }
        }
    }

    // MARK: - Band extraction (§1.7)

    /// Extract band `bandIndex` from a 256-bit Engram as a UInt64.
    ///
    /// Canonical bit numbering (§0.1): bit i lives in word w[i/64] at
    /// position i%64 (0 = LSB). The four words w[0..3] map to:
    ///   w[0] = block0 (bits 0-63)
    ///   w[1] = block1 (bits 64-127)
    ///   w[2] = block2 (bits 128-191)
    ///   w[3] = block3 (bits 192-255)
    ///
    /// For m ∈ {4,8,16,32}: sub_bits ∈ {64,32,16,8}. Every band lies
    /// wholly within one word (lo_off + sub_bits ≤ 64 always). The
    /// word-straddle else-branch from §1.7 is dead code for these m values.
    ///
    /// Reference formula (§1.7):
    ///   start   = bandIndex * sub_bits
    ///   lo_word = start / 64
    ///   lo_off  = start % 64
    ///   mask    = (sub_bits==64) ? UInt64.max : (1<<sub_bits)-1
    ///   return (w[lo_word] >> lo_off) & mask
    func extractBand(from engram: Engram, bandIndex: UInt32) -> UInt64 {
        let start  = bandIndex &* subBits
        let loWord = Int(start / 64)
        let loOff  = start % 64

        // Select the word containing this band.
        let word: UInt64
        switch loWord {
        case 0: word = engram.block0
        case 1: word = engram.block1
        case 2: word = engram.block2
        case 3: word = engram.block3
        default: word = 0  // unreachable for m ∈ {4,8,16,32}
        }

        // subBits == 64 only when m == 4 (one word per band); mask is all-ones.
        // Otherwise mask covers the low subBits bits.
        let mask: UInt64 = subBits == 64 ? UInt64.max : (UInt64(1) << subBits) &- 1
        return (word >> loOff) & mask
    }
}
