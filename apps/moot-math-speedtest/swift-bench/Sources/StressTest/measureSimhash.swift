// StressTest/measureSimhash.swift
//
// Times one simhash_block_batch cell, batched and sequential.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func measureSimhash(_ kernel: SubstrateKernel, _ rng: inout Harness.SplitMix64,
                    _ batchSize: Int, _ warmupNS: UInt64, _ measureNS: UInt64)
    -> (Measurement, Measurement)
{
    let blockIndex = 0
    let inputBitLength = 192
    let inputWordCount = (inputBitLength + 63) / 64
    let hyperplaneSeed = rng.next()
    let seedBytes = expandSeedTo32(hyperplaneSeed)
    let family = HyperplaneFamily.generate(
        seed: seedBytes, blockIndex: blockIndex,
        inputBitLength: inputBitLength, density: 1.0)

    var inputs: [[UInt64]] = []
    inputs.reserveCapacity(batchSize)
    for _ in 0..<batchSize {
        var w = [UInt64]()
        w.reserveCapacity(inputWordCount)
        for _ in 0..<inputWordCount { w.append(rng.next()) }
        inputs.append(w)
    }
    let (itB, mnB, muB, sdB) = timeLoop(warmupNS: warmupNS, measureNS: measureNS) {
        let result = kernel.simhashBlockBatch(inputs: inputs, family: family)
        return result.first ?? 0
    }
    let (itS, mnS, muS, sdS) = timeLoop(warmupNS: warmupNS, measureNS: measureNS) {
        var total: UInt64 = 0
        for inp in inputs { total &+= SimHash.block(over: inp, family: family) }
        return total
    }

    return (
        Measurement(kernel: kernel.kind, op: .simhashBlockBatch,
                    batchSize: batchSize, mode: .batched,
                    iterations: itB, nsMin: mnB, nsMean: muB, nsStddev: sdB),
        Measurement(kernel: kernel.kind, op: .simhashBlockBatch,
                    batchSize: batchSize, mode: .sequential,
                    iterations: itS, nsMin: mnS, nsMean: muS, nsStddev: sdS)
    )
}
