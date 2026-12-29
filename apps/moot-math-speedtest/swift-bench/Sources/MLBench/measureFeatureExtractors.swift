// MLBench/measureFeatureExtractors.swift
//
// Times the HealthKit and CoreLocation feature extractors.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureFeatureExtractors(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    let seedBytes = [UInt8](repeating: 0, count: 32)
    let f0 = HyperplaneFamily.generate(seed: seedBytes, blockIndex: 0, inputBitLength: 64, density: 0.5)
    let f1 = HyperplaneFamily.generate(seed: seedBytes, blockIndex: 1, inputBitLength: 64, density: 0.5)
    let f2 = HyperplaneFamily.generate(seed: seedBytes, blockIndex: 2, inputBitLength: 64, density: 0.5)
    let f3 = HyperplaneFamily.generate(seed: seedBytes, blockIndex: 3, inputBitLength: 64, density: 0.5)
    let hyperplanes: [HyperplaneFamily] = [f0, f1, f2, f3]
    let hlc = HLC(physicalTime: 1_700_000_000_000, logicalCount: 0, nodeID: 1)
    let hkExt = HealthKitExtractor(hyperplanes: hyperplanes)
    let hkSample = HealthKitSample(quantityType: "stepCount", value: 8500.0, unit: "count",
                                    startDate: 1_700_000_000.0,
                                    endDate: 1_700_003_600.0,
                                    sourceDevice: "iPhone")
    let rowID = UUID()
    let t1 = timeLoop(warmupNs: wu, measureNs: me) { blackHole(hkExt.extract(hkSample, hlc: hlc, rowId: rowID)) }
    out.append(make("feature_extractor_healthkit", "single_sample", t1))
    let clExt = CoreLocationExtractor(hyperplanes: hyperplanes)
    let clSample = CoreLocationSample(latitude: 37.7749, longitude: -122.4194, altitude: 16.0,
                                       speed: 0.0, course: 0.0,
                                       timestamp: 1_700_000_000.0,
                                       horizontalAccuracy: 5.0)
    let t2 = timeLoop(warmupNs: wu, measureNs: me) { blackHole(clExt.extract(clSample, hlc: hlc, rowId: rowID)) }
    out.append(make("feature_extractor_corelocation", "single_sample", t2))
    return out
}
