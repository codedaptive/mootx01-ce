// StressTest/measureOrReduce.swift
//
// Times one or_reduce_batch cell, batched and sequential.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func measureOrReduce(_ kernel: SubstrateKernel, _ rng: inout Harness.SplitMix64,
                     _ batchSize: Int, _ warmupNS: UInt64, _ measureNS: UInt64)
    -> (Measurement, Measurement)
{
    let innerCount = 8
    var batches: [[Fingerprint256]] = []
    batches.reserveCapacity(batchSize)
    for _ in 0..<batchSize {
        var cohort = [Fingerprint256]()
        cohort.reserveCapacity(innerCount)
        for _ in 0..<innerCount { cohort.append(fingerprintFromRNG(&rng)) }
        batches.append(cohort)
    }
    let (itB, mnB, muB, sdB) = timeLoop(warmupNS: warmupNS, measureNS: measureNS) {
        let result = kernel.orReduceBatch(batches: batches)
        return result.first?.block0 ?? 0
    }
    let (itS, mnS, muS, sdS) = timeLoop(warmupNS: warmupNS, measureNS: measureNS) {
        var totalB0: UInt64 = 0
        for cohort in batches { totalB0 &+= kernel.orReduce256(cohort).block0 }
        return totalB0
    }

    return (
        Measurement(kernel: kernel.kind, op: .orReduceBatch,
                    batchSize: batchSize, mode: .batched,
                    iterations: itB, nsMin: mnB, nsMean: muB, nsStddev: sdB),
        Measurement(kernel: kernel.kind, op: .orReduceBatch,
                    batchSize: batchSize, mode: .sequential,
                    iterations: itS, nsMin: mnS, nsMean: muS, nsStddev: sdS)
    )
}
