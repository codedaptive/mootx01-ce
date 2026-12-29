// StressTest/measureHamming.swift
//
// Times one hamming_distance_batch cell, batched and sequential.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func measureHamming(_ kernel: SubstrateKernel, _ rng: inout Harness.SplitMix64,
                    _ batchSize: Int, _ warmupNS: UInt64, _ measureNS: UInt64)
    -> (Measurement, Measurement)
{
    let probe = fingerprintFromRNG(&rng)
    let candidates: [Fingerprint256] = (0..<batchSize).map { _ in fingerprintFromRNG(&rng) }
    let (itB, mnB, muB, sdB) = timeLoop(warmupNS: warmupNS, measureNS: measureNS) {
        let result = kernel.hammingDistanceBatch(probe: probe, candidates: candidates)
        return UInt64(result.first ?? 0)
    }
    let (itS, mnS, muS, sdS) = timeLoop(warmupNS: warmupNS, measureNS: measureNS) {
        var total = 0
        for cand in candidates { total &+= kernel.hammingDistance256(probe, cand) }
        return UInt64(total)
    }

    return (
        Measurement(kernel: kernel.kind, op: .hammingDistanceBatch,
                    batchSize: batchSize, mode: .batched,
                    iterations: itB, nsMin: mnB, nsMean: muB, nsStddev: sdB),
        Measurement(kernel: kernel.kind, op: .hammingDistanceBatch,
                    batchSize: batchSize, mode: .sequential,
                    iterations: itS, nsMin: mnS, nsMean: muS, nsStddev: sdS)
    )
}
