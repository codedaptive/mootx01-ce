// CoreLocationExtractor.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

public struct CoreLocationExtractor {
    let hyperplanes: [HyperplaneFamily]

    public init(hyperplanes: [HyperplaneFamily]) {
        self.hyperplanes = hyperplanes
    }

    public func extract(_ s: CoreLocationSample,
                        hlc: HLC,
                        rowId: RowId) -> AmbientSampleRow {
        let latQ = FeatureNarrowing.int64(s.latitude * 1_000_000)
        let lonQ = FeatureNarrowing.int64(s.longitude * 1_000_000)
        let altQ = FeatureNarrowing.int64(s.altitude)
        let geohash = Self.quantizeGeohash(lat: s.latitude,
                                           lon: s.longitude,
                                           precision: 6)
        var subhashes = Array<UInt64>(repeating: 0, count: 4)
        subhashes[0] = UInt64(bitPattern: latQ) &* 0x100000001B3
        subhashes[1] = UInt64(bitPattern: lonQ) &* 0x100000001B3
        subhashes[2] = UInt64(bitPattern: altQ)
        subhashes[3] = FNV.hash64(geohash)
        let fp = SimHash.fingerprint(fromSubhashes: subhashes, hyperplanes: hyperplanes)
        return AmbientSampleRow(rowId: rowId,
                                captureHLC: hlc,
                                streamSource: StreamSourceFlag.corelocation.rawValue,
                                fingerprint: fp,
                                lattice: .udc("914"),
                                // No human-readable payload — fingerprint carries all
                                // recall-relevant signal for this stream.
                                payload: Data())
    }

    static func quantizeGeohash(lat: Double, lon: Double, precision: Int) -> String {
        let scale = pow(10.0, Double(precision))
        let latBucket = FeatureNarrowing.int64((lat * scale).rounded(.down))
        let lonBucket = FeatureNarrowing.int64((lon * scale).rounded(.down))
        return "\(latBucket),\(lonBucket)"
    }
}
