// StressTest/measureOneOp.swift
//
// Times one op over every batch size for one kernel.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func measureOneOp(_ op: Op, kernel: SubstrateKernel,
                  rng: inout Harness.SplitMix64,
                  warmupNS: UInt64, measureNS: UInt64) -> [Measurement]
{
    var out: [Measurement] = []
    out.reserveCapacity(BATCH_SIZES.count * 2)
    let err = FileHandle.standardError
    for bs in BATCH_SIZES {
        let (b, s): (Measurement, Measurement)
        switch op {
        case .hammingDistanceBatch:
            (b, s) = measureHamming(kernel, &rng, bs, warmupNS, measureNS)
        case .simhashBlockBatch:
            (b, s) = measureSimhash(kernel, &rng, bs, warmupNS, measureNS)
        case .orReduceBatch:
            (b, s) = measureOrReduce(kernel, &rng, bs, warmupNS, measureNS)
        }
        err.write(String(format: "    bs=%5d  batched: %7lluns  sequential: %7lluns\n",
                         bs, b.nsMin, s.nsMin).data(using: .utf8)!)
        out.append(b)
        out.append(s)
    }
    return out
}
