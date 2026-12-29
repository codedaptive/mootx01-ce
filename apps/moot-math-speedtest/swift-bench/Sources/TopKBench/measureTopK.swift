// TopKBench/measureTopK.swift
//
// Times one hamming_top_k cell on one kernel.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

func measureTopK(_ kernel: SubstrateKernel,
                 _ rng: inout Harness.SplitMix64,
                 _ n: Int, _ k: Int,
                 _ warmupNS: UInt64, _ measureNS: UInt64) -> TopKMeasurement
{
    let probe = fingerprintFromRNG(&rng)
    let candidates: [GeniusLocusReference.Fingerprint256] = (0..<n).map { _ in fingerprintFromRNG(&rng) }
    var sink: Int = 0

    let (its, mn, mu, sd) = timeLoop(warmupNS: warmupNS, measureNS: measureNS) {
        let result = kernel.hammingTopK(probe: probe, candidates: candidates, k: k)
        if !result.isEmpty { sink &+= result[0].distance }
    }
    if sink == 0xDEADBEEF { print("# sink: \(sink)") }

    return TopKMeasurement(
        kernel: kernel.kind, n: n, k: k,
        iterations: its, nsMin: mn, nsMean: mu, nsStddev: sd)
}
