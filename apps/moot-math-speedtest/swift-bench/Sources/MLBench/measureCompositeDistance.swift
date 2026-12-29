// MLBench/measureCompositeDistance.swift
//
// Times CompositeDistance.distance.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureCompositeDistance(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    let t = timeLoop(warmupNs: wu, measureNs: me) {
        blackHole(CompositeDistance.distance(latticeDistance: 0.42, fingerprintHammingDistance: 73,
                                             alphaLattice: 0.6, alphaFingerprint: 0.4, compatibleSeedScope: true))
    }
    return [make("composite_distance", "single_call", t)]
}
