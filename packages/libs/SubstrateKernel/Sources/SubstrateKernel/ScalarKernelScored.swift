// ScalarKernelScored.swift: the (distance, index) entry of the top-K heap.

internal struct ScalarKernelScored: Comparable {
    let distance: Int
    let index: Int

    static func < (lhs: ScalarKernelScored, rhs: ScalarKernelScored) -> Bool {
        if lhs.distance != rhs.distance { return lhs.distance < rhs.distance }
        return lhs.index < rhs.index
    }
}
