// SimdKernel+SimhashCompute.swift: SimdKernel's simhashCompute.

import SubstrateTypes

extension SimdKernel {
    // MARK: - simhashCompute (delegates to SimHash.fingerprint; one fingerprint
    //         does not amortize a packed-family construction, so no SIMD packing)

    public func simhashCompute(subhashes: [UInt64],
                               families: [HyperplaneFamily]) -> Fingerprint256 {
        return SimHash.fingerprint(fromSubhashes: subhashes, hyperplanes: families)
    }
}
