// MLBench/measureFloatSimHash.swift
//
// Times FloatSimHash.project.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureFloatSimHash(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    for dim in [128, 384, 768, 1536] {
        var vec: [Float] = []
        vec.reserveCapacity(dim)
        for _ in 0..<dim { vec.append(rng.nextF32() * 2.0 - 1.0) }
        let t = timeLoop(warmupNs: wu, measureNs: me) { blackHole(FloatSimHash.project(vector: vec, seed: DEFAULT_SEED)) }
        out.append(make("float_simhash_project", "dim=\(dim)", t))
    }
    return out
}
