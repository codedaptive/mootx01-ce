// TopKBench/measureJaccardTopK.swift
//
// Times one jaccard_top_k cell (scalar brute-force scan).

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

func measureJaccardTopK(_ rng: inout Harness.SplitMix64,
                        _ n: Int, _ k: Int,
                        _ warmupNS: UInt64, _ measureNS: UInt64) -> TopKMeasurement
{
    let probe = substrateFingerprintFromRNG(&rng)
    let candidates: [SubstrateTypes.Fingerprint256] = (0..<n).map { _ in
        substrateFingerprintFromRNG(&rng)
    }
    var sink: Double = 0

    let (its, mn, mu, sd) = timeLoop(warmupNS: warmupNS, measureNS: measureNS) {
        let result = jaccardTopK(probe: probe, candidates: candidates, k: k)
        if !result.isEmpty { sink += result[0].similarity }
    }
    if sink == -1 { print("# sink: \(sink)") }

    return TopKMeasurement(
        kernel: .scalar, n: n, k: k,
        iterations: its, nsMin: mn, nsMean: mu, nsStddev: sd)
}
