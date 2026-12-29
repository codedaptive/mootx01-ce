// SystemTelemetryExtractor.swift
//
// Part of the per-stream feature extractors; the overview is in FeatureExtractors.swift.

import Foundation
import SubstrateTypes

public struct SystemTelemetryExtractor {
    let hyperplanes: [HyperplaneFamily]

    public init(hyperplanes: [HyperplaneFamily]) {
        self.hyperplanes = hyperplanes
    }

    public func extract(_ s: SystemTelemetrySample,
                        hlc: HLC,
                        rowId: RowId) -> AmbientSampleRow {
        var subhashes = Array<UInt64>(repeating: 0, count: 4)
        subhashes[0] = FeatureNarrowing.uint64(s.cpuPercent * 100) &* 0x100000001B3
        subhashes[1] = s.memoryUsedBytes
        subhashes[2] = s.networkUpBytes &+ s.networkDownBytes
        subhashes[3] = FeatureNarrowing.bits(s.thermalState) &* 0x10000
                     &+ FeatureNarrowing.uint64(s.batteryLevel * 1000)
        let fp = SimHash.fingerprint(fromSubhashes: subhashes, hyperplanes: hyperplanes)
        return AmbientSampleRow(rowId: rowId,
                                captureHLC: hlc,
                                streamSource: StreamSourceFlag.systemTelemetry.rawValue,
                                fingerprint: fp,
                                lattice: .udc("004.2"),
                                // No human-readable payload — fingerprint carries all
                                // recall-relevant signal for this stream.
                                payload: Data())
    }
}
