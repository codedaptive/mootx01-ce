// StressTest/timeLoop.swift
//
// The stress-test timing loop: warmup, batch calibration, then measured samples.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func timeLoop(warmupNS: UInt64, measureNS: UInt64, body: () -> UInt64)
    -> (UInt64, UInt64, UInt64, UInt64)
{
    let warmupEnd = nowNS() + warmupNS
    while nowNS() < warmupEnd { consumeStressResult(body()) }

    // A fast single call can fall below clock resolution and measure as zero.
    // Double the batch toward a measurable 10 us span, stopping at 2^20 calls
    // even if calibration does not reach that span.
    var callsPerSample: UInt64 = 1
    while callsPerSample < 1 << 20 {
        let t0 = nowNS()
        var checksum: UInt64 = 0
        for _ in 0..<callsPerSample { checksum ^= body() }
        let elapsed = nowNS() &- t0
        consumeStressResult(checksum)
        if elapsed >= 10_000 { break }
        callsPerSample &*= 2
    }

    var samples: [UInt64] = []
    samples.reserveCapacity(1 << 16)
    let measureEnd = nowNS() + measureNS
    while nowNS() < measureEnd {
        let t0 = nowNS()
        var checksum: UInt64 = 0
        for _ in 0..<callsPerSample { checksum ^= body() }
        let dt = nowNS() &- t0
        consumeStressResult(checksum)
        samples.append((dt &+ callsPerSample &- 1) / callsPerSample)
    }

    let sampleCount = UInt64(samples.count)
    if sampleCount == 0 { return (0, 0, 0, 0) }
    let iters = sampleCount &* callsPerSample
    let minNS = samples.min() ?? 0

    // Use Double for mean/stddev to keep this simple; sample counts
    // and ns values are well within Double's precision range for
    // our use.
    var sum: Double = 0
    for s in samples { sum += Double(s) }
    let mean = sum / Double(sampleCount)
    var varSum: Double = 0
    for s in samples {
        let d = Double(s) - mean
        varSum += d * d
    }
    let variance = varSum / Double(sampleCount)
    let stddev = variance.squareRoot()
    return (iters, minNS, UInt64(mean), UInt64(stddev))
}
