// MLBench/measureNMF.swift
//
// Times NMFAlternatingLeastSquares.factorize.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func measureNMF(_ rng: inout SplitMix64SW, _ wu: UInt64, _ me: UInt64) -> [Measurement] {
    var out: [Measurement] = []
    let shapes: [(Int, Int)] = [(16, 16), (32, 32), (64, 64), (128, 128)]
    for (m, n) in shapes {
        for rank in [4, 8, 16] {
            if rank >= min(m, n) { continue }
            var localRng = SplitMix64SW(seed: DEFAULT_SEED ^ UInt64(m * 1000 + n * 10 + rank))
            var V: [[Float32]] = []
            for _ in 0..<m {
                var row: [Float32] = []
                for _ in 0..<n { row.append(localRng.nextF32()) }
                V.append(row)
            }
            let t = timeLoop(warmupNs: wu, measureNs: me) {
                blackHole(NMFAlternatingLeastSquares.factorize(V: V, rank: rank, maxIterations: 25, tolerance: 1e-4, seed: DEFAULT_SEED))
            }
            out.append(make("nmf_factorize", "m=\(m),n=\(n),rank=\(rank)", t))
        }
    }
    return out
}
