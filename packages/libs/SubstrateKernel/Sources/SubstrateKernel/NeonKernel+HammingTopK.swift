// NeonKernel+HammingTopK.swift: NeonKernel's top-K Hamming-NN.

import simd
import SubstrateTypes

extension NeonKernel {
    /// Top-K Hamming-NN with the byte-level SIMD distance inner loop.
    /// Keeps a bounded max-heap of K entries during the scan.
    public func hammingTopK(probe: Fingerprint256,
                            candidates: [Fingerprint256],
                            k: Int) -> [(index: Int, distance: Int)] {
        // Heap-of-K selection: O(N log K) time, O(K) auxiliary storage. Output is
        // distance ascending, then index ascending on ties (the ScalarKernel order).
        guard k > 0 else { return [] }
        let pb = NeonKernel.toBytes(probe)
        var heap = ScalarKernelMaxHeap()
        for (idx, cand) in candidates.enumerated() {
            let cb = NeonKernel.toBytes(cand)
            let xb = pb ^ cb
            let dist = NeonKernel.horizontalSum(NeonKernel.popcountBytes(xb))
            let scored = ScalarKernelScored(distance: dist, index: idx)
            if heap.count < k {
                heap.push(scored)
            } else if let top = heap.peek(), scored < top {
                _ = heap.pop()
                heap.push(scored)
            }
        }
        var result: [(index: Int, distance: Int)] = []
        result.reserveCapacity(heap.count)
        while let next = heap.pop() {
            result.append((index: next.index, distance: next.distance))
        }
        result.reverse()  // heap drains largest-first; want smallest-first
        return result
    }
}
