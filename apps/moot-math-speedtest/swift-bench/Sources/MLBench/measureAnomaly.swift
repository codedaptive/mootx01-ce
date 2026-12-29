// MLBench/measureAnomaly.swift
//
// Times the AnomalyDetection z-score paths.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureAnomaly(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for n in [100, 1_000, 10_000, 100_000] {
        var window: [Float32] = []
        window.reserveCapacity(n)
        for _ in 0..<n { window.append(rng.nextF32()) }
        let current = rng.nextF32()
        var t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(AnomalyDetection.rollingZScore(window: window, current: current)) }
        out.append(make("anomaly_z_score", "n=\(n)", t))
        t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(AnomalyDetection.rollingModifiedZScore(window: window, current: current)) }
        out.append(make("anomaly_modified_z_score", "n=\(n)", t))
    }
    return out
}
