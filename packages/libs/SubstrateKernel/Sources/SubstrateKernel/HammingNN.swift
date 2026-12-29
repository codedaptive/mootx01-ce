// HammingNN.swift
//
// Top-K Hamming nearest-neighbor search per cookbook § 8.2.
//
// Brute-force exact NN over fingerprints. For 1M-row estates at
// 32 bytes/fingerprint the working set is 32 MB; at roughly 60 GB/s
// (approximate LPDDR5 bandwidth on Apple Silicon M-series) one full
// scan is on the order of 500 µs. Top-K is held in a bounded max-heap
// of K entries. A candidate that does not beat the current worst costs one
// comparison; each replacement costs O(log K) heap work.
//
// The structure here is deliberate:
//
//   1. A candidate sequence supplied by the caller. This function does
//      not index or prune it; any bitmap-tier filter runs upstream.
//   2. For each candidate, Hamming distance over the selected blocks
//      via `Hamming.distance` (SubstrateTypes).
//   3. Maintain a fixed-size max-heap of the K smallest distances.
//   4. Return them sorted ascending by (distance, rowID.uuidString).
//
// Tie-break: equal-distance hits are ordered by rowID.uuidString
// ascending, so results are reproducible across runs and across the
// Swift and Rust ports (SUBSTRATEKERNEL_SPEC §5.7). PortableKernel's
// hammingTopK breaks ties by index ascending instead; the two
// conventions differ.
//
// No product path calls HammingNN (SUBSTRATEKERNEL_SPEC § 9 item 5).
// Cookbook §11.2 (recall_similar_moments) describes the recall contract
// this search is intended to serve.

import Foundation
import SubstrateTypes

/// Reference top-K Hamming-NN over a candidate row list.
///
/// `candidates` is any sequence of `(rowID, fingerprint)` pairs. The
/// caller chooses the source and any pruning; this function scans the
/// sequence once.
///
/// `blocks` defaults to all four; supply a subset for per-block
/// similarity (e.g. `[1]` for topic-only).
public enum HammingNN {

    public static func topK<S: Sequence>(
        anchor: Fingerprint256,
        candidates: S,
        k: Int,
        blocks: BlockMask = .all
    ) -> [HammingNNHit] where S.Element == (UUID, Fingerprint256) {
        precondition(k > 0, "k must be positive")

        // Keep the best k hits in a bounded max-heap.
        // Reserve using the sequence's lower-bound count so a huge k
        // does not reserve k slots for fewer candidates.
        var heap = [HammingNNHit]()
        heap.reserveCapacity(initialHeapCapacity(k: k, candidateLowerBound: candidates.underestimatedCount))

        for (rowID, fingerprint) in candidates {
            let d = Hamming.distance(anchor, fingerprint, blocks: blocks)
            let newHit = HammingNNHit(rowID: rowID, distance: d)
            if heap.count < k {
                heap.append(newHit)
                heapifyUp(&heap)
            } else if heapLarger(heap[0], newHit) {
                // Root is strictly worse than the new hit; evict root.
                heap[0] = newHit
                heapifyDown(&heap)
            }
        }

        // Sort in place by (distance, rowID.uuidString) so the result keeps the reserved buffer.
        heap.sort {
            if $0.distance != $1.distance { return $0.distance < $1.distance }
            return $0.rowID.uuidString < $1.rowID.uuidString
        }; return heap
    }

    // MARK: - Heap ordering — max-heap where root is the worst retained hit

    // "Larger" in heap terms = worse = should be evicted soonest.
    // Primary: larger distance is worse. Secondary: larger uuidString
    // is worse, so ties evict the candidate with the higher row ID,
    // keeping the candidate with the lower row ID in the result.
    @inline(__always)
    private static func heapLarger(_ a: HammingNNHit, _ b: HammingNNHit) -> Bool {
        if a.distance != b.distance { return a.distance > b.distance }
        return a.rowID.uuidString > b.rowID.uuidString
    }

    // MARK: - Max-heap helpers (root has the worst/largest hit)

    private static func heapifyUp(_ heap: inout [HammingNNHit]) {
        var i = heap.count - 1
        while i > 0 {
            let parent = (i - 1) / 2
            if heapLarger(heap[i], heap[parent]) {
                heap.swapAt(i, parent)
                i = parent
            } else {
                break
            }
        }
    }

    private static func heapifyDown(_ heap: inout [HammingNNHit]) {
        var i = 0
        let n = heap.count
        while true {
            let left = 2 * i + 1
            let right = 2 * i + 2
            var largest = i
            if left < n && heapLarger(heap[left], heap[largest]) {
                largest = left
            }
            if right < n && heapLarger(heap[right], heap[largest]) {
                largest = right
            }
            if largest == i { break }
            heap.swapAt(i, largest)
            i = largest
        }
    }
}

// MARK: - Batched / vectorized paths
//
// The bulk backends live in PortableKernel: ScalarKernel is the
// reference, with SimdKernel, NeonKernel, and MetalKernel as the
// alternatives. Each must match the scalar reference bit for bit
// (SUBSTRATEKERNEL_SPEC I-7). The conformance gate is
// `validate-vectors` against the canonical vectors in
// docs/validation/substrate_math_performance/.

// MARK: - GPU implementation
//
// The Metal backend is implemented in `PortableKernel-Metal.swift`
// (embedded shader string, explicit `KernelKind.metal` selection).
// It is NOT automatically selected: `kernelForCurrentPlatform()`
// returns the SIMD kernel on arm64. Metal must be requested explicitly
// via `PortableKernel.kernel(of: .metal)`.
