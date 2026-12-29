// ScreenTimeExtractor.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

public struct ScreenTimeExtractor {
    let hyperplanes: [HyperplaneFamily]

    public init(hyperplanes: [HyperplaneFamily]) {
        self.hyperplanes = hyperplanes
    }

    public func extract(_ s: ScreenTimeSample,
                        hlc: HLC,
                        rowId: RowId) -> AmbientSampleRow {
        var subhashes = Array<UInt64>(repeating: 0, count: 4)
        subhashes[0] = FNV.hash64(s.appBundleId)
        subhashes[1] = FNV.hash64(s.categoryIdentifier)
        subhashes[2] = FeatureNarrowing.bits(s.usageSeconds)
        subhashes[3] = FeatureNarrowing.bits(s.pickups) &* 0x100 &+ FeatureNarrowing.bits(s.notifications)
        let fp = SimHash.fingerprint(fromSubhashes: subhashes, hyperplanes: hyperplanes)
        return AmbientSampleRow(rowId: rowId,
                                captureHLC: hlc,
                                streamSource: StreamSourceFlag.screentime.rawValue,
                                fingerprint: fp,
                                lattice: .udc("004.5"),
                                // No human-readable payload — fingerprint carries all
                                // recall-relevant signal for this stream.
                                payload: Data())
    }
}
