// PortableKernel+TopKAgrees.swift: the top-K agreement check between two kernels.

import SubstrateTypes

extension PortableKernel {
    /// Returns whether the two kernels' `hammingTopK` results agree: same
    /// length, and the same index and distance at each position. Returns false
    /// on any difference. No other operation is compared. Does not assert; the
    /// caller decides what a false result means.
    public static func topKAgrees(_ lhs: SubstrateKernel,
                                  _ rhs: SubstrateKernel,
                                  probe: Fingerprint256,
                                  candidates: [Fingerprint256],
                                  k: Int) -> Bool {
        let l = lhs.hammingTopK(probe: probe, candidates: candidates, k: k)
        let r = rhs.hammingTopK(probe: probe, candidates: candidates, k: k)
        guard l.count == r.count else { return false }
        for i in 0..<l.count {
            if l[i].index != r[i].index { return false }
            if l[i].distance != r[i].distance { return false }
        }
        return true
    }
}
