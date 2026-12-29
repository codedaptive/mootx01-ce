// MLBench/timeLoop.swift
//
// The ml-bench timing loop: warmup, batch calibration, then measured samples.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func timeLoop(warmupNs: UInt64, measureNs: UInt64, _ body: () -> Void) -> (Int, UInt64, UInt64, UInt64) {
    let warmupEnd = DispatchTime.now().uptimeNanoseconds + warmupNs
    while DispatchTime.now().uptimeNanoseconds < warmupEnd { body() }
    // DispatchTime can return the same tick around sub-50 ns operations. Choose
    // a per-sample batch large enough to cross a 10 µs timing floor, then divide
    // back to ns/call.
    var callsPerSample = 1
    while callsPerSample < 1_048_576 {
        let t0 = DispatchTime.now().uptimeNanoseconds
        for _ in 0..<callsPerSample { body() }
        if DispatchTime.now().uptimeNanoseconds - t0 >= 10_000 { break }
        callsPerSample *= 2
    }
    let measureEnd = DispatchTime.now().uptimeNanoseconds + measureNs
    var samples: [UInt64] = []
    samples.reserveCapacity(1024)
    while DispatchTime.now().uptimeNanoseconds < measureEnd {
        let t0 = DispatchTime.now().uptimeNanoseconds
        for _ in 0..<callsPerSample { body() }
        let elapsed = DispatchTime.now().uptimeNanoseconds - t0
        let divisor = UInt64(callsPerSample)
        samples.append((elapsed + divisor - 1) / divisor)
    }
    let n = samples.count
    if n == 0 { return (0, 0, 0, 0) }
    let mn = samples.min()!
    let sum = samples.reduce(UInt64(0), +)
    let mean = sum / UInt64(n)
    var sq: UInt64 = 0
    for s in samples {
        let d = s > mean ? s - mean : mean - s
        sq &+= d &* d
    }
    let stddev = UInt64(Double(sq / UInt64(n)).squareRoot())
    return (n * callsPerSample, mn, mean, stddev)
}
