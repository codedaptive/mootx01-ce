// HealthKitExtractor.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

public struct HealthKitExtractor {
    let hyperplanes: [HyperplaneFamily]

    public init(hyperplanes: [HyperplaneFamily]) {
        self.hyperplanes = hyperplanes
    }

    public func extract(_ s: HealthKitSample,
                        hlc: HLC,
                        rowId: RowId) -> AmbientSampleRow {
        var subhashes = Array<UInt64>(repeating: 0, count: 4)
        subhashes[0] = FNV.hash64(s.quantityType)
        subhashes[1] = UInt64(bitPattern: FeatureNarrowing.int64(s.value * 1_000_000))
        subhashes[2] = UInt64(bitPattern: FeatureNarrowing.int64(s.endDate * 1000))
        subhashes[3] = FNV.hash64(s.sourceDevice)
        let fp = SimHash.fingerprint(fromSubhashes: subhashes, hyperplanes: hyperplanes)
        let lattice = LatticeAnchor.udc("613.71")     // health, body care
        let payload = encodePayload([
            "type": s.quantityType,
            "value": String(s.value),
            "unit": s.unit,
            "src": s.sourceDevice
        ])
        return AmbientSampleRow(rowId: rowId,
                                captureHLC: hlc,
                                streamSource: StreamSourceFlag.healthkit.rawValue,
                                fingerprint: fp,
                                lattice: lattice,
                                payload: payload)
    }
}
