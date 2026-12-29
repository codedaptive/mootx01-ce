// ScalarKernel.swift: the scalar reference kernel.

import SubstrateTypes

// MARK: - Scalar reference implementation

public struct ScalarKernel: SubstrateKernel {

    public init() {}

    public var kind: KernelKind { .scalar }

    @inlinable
    public func popcount64(_ x: UInt64) -> Int {
        return x.nonzeroBitCount
    }

    public func hammingDistance256(_ a: Fingerprint256, _ b: Fingerprint256) -> Int {
        return a.zip4(b, ^).popcount()
    }

    public func orReduce256(_ fingerprints: [Fingerprint256]) -> Fingerprint256 {
        return Fingerprint256.reduce4(fingerprints, |)
    }

    public func hammingTopK(probe: Fingerprint256,
                            candidates: [Fingerprint256],
                            k: Int) -> [(index: Int, distance: Int)] {
        // Heap-based top-K. Maintains a max-heap of size k keyed on (distance, index),
        // with row-index-ascending tie-break among equal distances. O(N log k).
        //
        // Conformance: ScalarKernel.hammingTopK is checked against a full-sort prefix
        // (PortableKernelTests, hammingTopKEqualsFullSortPrefix). The hamming_nn harness
        // vector does not exercise this function. It covers HammingNN.topK, a separate
        // implementation, and HammingNNConformanceVectorTests pins it at numeric CRC-32
        // 0xf115c6ea (harness text 0xeac615f1).
        guard k > 0 else { return [] }
        var heap = ScalarKernelMaxHeap()
        for (idx, fp) in candidates.enumerated() {
            let d = hammingDistance256(probe, fp)
            let scored = ScalarKernelScored(distance: d, index: idx)
            if heap.count < k {
                heap.push(scored)
            } else if let top = heap.peek(), scored < top {
                _ = heap.pop()
                heap.push(scored)
            }
        }
        // Drain the heap into a sorted-ascending array.
        var result: [(index: Int, distance: Int)] = []
        result.reserveCapacity(heap.count)
        while let next = heap.pop() {
            result.append((index: next.index, distance: next.distance))
        }
        result.reverse()  // heap drains largest-first; we want smallest-first
        return result
    }

    public func simhashCompute(subhashes: [UInt64],
                               families: [HyperplaneFamily]) -> Fingerprint256 {
        return SimHash.fingerprint(fromSubhashes: subhashes, hyperplanes: families)
    }
}
