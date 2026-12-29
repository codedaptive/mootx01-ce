// Over 150 lines: knn is one 116-line function body, and it shares this file's private
// logger with build; a wider logger would clash with the other files' private `log`.

import Foundation
import MootProductIdentity
import EngramLib
import IntellectusLib
import OSLog

// Enumeration-budget guard:
//   Progressive-radius expansion is cheap when the k nearest codes are close
//   to the probe.
//   On sparse/random data the k-th best Hamming distance can be ~120 bits,
//   causing the per-band colex enumeration to reach C(64,30) =
//   1620288010530347424 (about 1.6 × 10^18) masks
//   — a hang. The guard tracks a running maskCount and, before each new
//   radius band, checks whether the projected total would exceed the budget
//   B = max(n, 2^20). When the budget would be exceeded and the heap is not
//   yet exact, the query falls back to a full O(n) brute-scan over `slotCodes`
//   (already in memory). The brute scan reuses BoundedMaxHeap and EngramLib
//   distances — output is provably identical to BruteForceIndex. The fallback
//   degrades latency, never correctness. A .notice log line and an Intellectus
//   metric fire on fallback so operators see when m is poorly chosen.

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "SynapseKit")

extension MIHIndex {
    // MARK: - DenseIndex — build

    /// Rebuild the MIH index from a ResidentVectorArray.
    ///
    /// Clears all existing state, then inserts every live
    /// (non-tombstoned) record. O(n·m) substring insertions.
    /// Each record is keyed by its full VectorRecordKey so that distinct
    /// vectors sharing the same itemID (different vectorIndex or modelID)
    /// are all retained independently.
    public func build(from array: ResidentVectorArray) async {
        slotKeys = []; slotCodes = []; slotHashes = []; slotOf = [:]; liveCount = 0
        slotKeys.reserveCapacity(Int(array.count))
        slotCodes.reserveCapacity(Int(array.count))
        slotHashes.reserveCapacity(Int(array.count))
        tables = Array(repeating: SubstringTable(), count: Int(m))

        for slot in 0..<Int(array.count) {
            guard !array.isTombstoned(slot) else { continue }
            guard let bytes = array.vectorBytes(at: slot) else { continue }
            let k = array.keys[slot]
            do {
                let engram = try VectorPayload(kind: .binary, dim: 256, bytes: bytes).asEngram()
                appendRecord(key: k, engram: engram)
            } catch {
                log.error("MIHIndex.build: skipping corrupted slot \(slot): \(error)")
            }
        }
    }

    // MARK: - Progressive-radius k-NN (§1.4) with enumeration-budget guard

    /// The MIH exact k-NN algorithm with progressive radius expansion.
    ///
    /// Correctness invariant: after the loop processes total radius r,
    /// every code at full Hamming distance ≤ r has been examined
    /// (pigeonhole, §1.1). The stopping rule (heap full AND worstDist ≤ r)
    /// then guarantees no un-examined code can displace a retained
    /// neighbour. The output equals a brute-force sort-and-truncate.
    ///
    /// Enumeration-budget guard: before each new radius, the projected
    /// cumulative flip-mask count is checked against `budget` (computed
    /// as max(n, 2^20) unless overridden). When the projection exceeds
    /// the budget and the heap is not yet exact, the function falls back
    /// to `bruteScan` — an O(n) scan over the live slots that is identical in
    /// result to the enumeration that would have completed. Budget
    /// arithmetic is integer-only, so the fallback radius is deterministic.
    func knn(
        probe:  Engram,
        k:      Int,
        filter: MetadataFilter?
    ) -> [DenseHit] {
        let n = liveCount
        // Budget: max(n, 2^20) unless caller supplied a fixed override.
        // 2^20 ≈ 1M floor keeps clustered-but-deep legitimate queries working.
        // The `n` term means we never enumerate past the cost of a full scan.
        let budget = fixedMaskBudget ?? max(n, 1 << 20)

        // seen: one flag per slot, set when the record has been
        // full-distance-checked, so no record is processed more than once
        // across bands and radii. Slots are per full VectorRecordKey, so two
        // records that share an itemID but differ in vectorIndex or modelID
        // are tracked and distance-checked independently. `seenCount` is the
        // short-circuit's count of distinct records seen.
        var seen = [Bool](repeating: false, count: slotKeys.count)
        var seenCount = 0

        var heap = BoundedMaxHeap(capacity: k, population: n)

        // Precompute the query band keys for all m bands. These are
        // constant for the whole progressive-radius loop.
        let probeBands: [UInt64] = (0..<Int(m)).map { t in
            extractBand(from: probe, bandIndex: UInt32(t))
        }

        // Running count of flip-mask evaluations across all radii and bands.
        // Compared against `budget` before each new radius to bound work.
        var maskCount = 0

        var r = 0
        while true {
            // Per-band radius for this total radius r (§1.1):
            //   ⌊r/m⌋ for (m − r%m) bands,
            //   ⌊r/m⌋+1 for the first (r%m) bands.
            let rho   = r / Int(m)   // integer division = ⌊r/m⌋
            let extra = r % Int(m)   // first `extra` bands use rho+1

            // The maximum per-band rho at this radius (the first `extra`
            // bands use rho+1; remaining use rho).
            let maxBandRho = rho + (extra > 0 ? 1 : 0)

            // Projection: cumulative flip-masks the whole query would consume
            // at the next radius step. This is m × Σ_{d=0..maxBandRho} C(subBits,d).
            // Using the conservative upper bound (all m bands at maxBandRho)
            // avoids a per-band sum while remaining integer-only.
            let projected = Int(m) * cumulativeChoose(subBits: Int(subBits), rho: maxBandRho)

            // If the projected total would exceed the budget AND the heap is
            // not yet exact, abandon enumeration and fall back to a full O(n)
            // brute scan over the live slots. The scan is identical in result.
            if maskCount + projected > budget {
                let isExact = heap.size == k && heap.worstDist <= r
                if !isExact {
                    log.notice("MIHIndex fell back to brute scan: m=\(self.m) n=\(n) rho=\(maxBandRho) budget=\(budget)")
                    Intellectus.report(.metric(
                        name: "synapsekit.mih.enumeration_fallback",
                        value: 1.0,
                        tags: [
                            "kit":    "SynapseKit",
                            "m":      "\(self.m)",
                            "n":      "\(n)",
                            "rho":    "\(maxBandRho)",
                            "budget": "\(budget)"
                        ],
                        ts: Date().timeIntervalSince1970
                    ))
                    return bruteScan(probe: probe, k: k, filter: filter)
                }
            }

            // Iterate bands in fixed order 0,1,...,m-1 (§1.8 rule 1).
            for t in 0..<Int(m) {
                let bandRho  = rho + (t < extra ? 1 : 0)
                let querySub = probeBands[t]

                // Enumerate all flip-combinations of the query substring
                // within band Hamming radius bandRho, look up each key
                // in the band table, and full-distance-check new candidates.
                // maskCount is incremented once per flip-mask call via the
                // closure wrapper below.
                enumerateBandCandidatesCounted(
                    table:     tables[t],
                    querySub:  querySub,
                    rho:       bandRho,
                    probe:     probe,
                    filter:    filter,
                    seen:      &seen,
                    seenCount: &seenCount,
                    heap:      &heap,
                    maskCount: &maskCount
                )
            }

            // STOPPING RULE (§1.4): heap is full AND worst retained distance
            // ≤ r. Every un-examined code has distance > r ≥ worstDist —
            // it cannot improve the heap. Exact.
            if heap.size == k && heap.worstDist <= r { break }
            // Short-circuit: once every indexed code has been seen, no further
            // candidates exist regardless of how much Hamming space remains.
            // Prevents O(2^subBits) enumeration when n < k.
            if seenCount >= liveCount { break }
            if r == 256 { break } // fewer than k codes exist; exhausted
            r += 1
        }

        // Build DenseHit array from the sorted heap output
        // ((dist ASC, vecHash ASC, key ASC) where key is the full
        // VectorRecordKey). The key is stored directly in the heap
        // element — no secondary lookup.
        return heap.sortedAscending().map { (dist, _, key) in
            DenseHit(key: key, hammingDistance: dist)
        }
    }
}
