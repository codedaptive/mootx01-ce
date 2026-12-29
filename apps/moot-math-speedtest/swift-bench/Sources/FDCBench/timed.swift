// FDCBench/timed.swift
//
// The fdc-bench timing loop: a warmup window, then a measured window.

import Foundation

func timed(warmupNs: UInt64, measureNs: UInt64, _ body: () -> Int) -> (Int, UInt64, UInt64, UInt64) {
    var checksum = 0
    let warm = DispatchTime.now().uptimeNanoseconds
    repeat { checksum ^= body() } while DispatchTime.now().uptimeNanoseconds - warm < warmupNs
    var samples: [UInt64] = []
    let startWindow = DispatchTime.now().uptimeNanoseconds
    repeat {
        let start = DispatchTime.now().uptimeNanoseconds
        checksum ^= body()
        samples.append(DispatchTime.now().uptimeNanoseconds - start)
    } while DispatchTime.now().uptimeNanoseconds - startWindow < measureNs
    withExtendedLifetime(checksum) {}
    let min = samples.min() ?? 0
    let meanD = samples.reduce(0.0) { $0 + Double($1) } / Double(max(1, samples.count))
    let variance = samples.reduce(0.0) { $0 + pow(Double($1) - meanD, 2) } / Double(max(1, samples.count))
    return (samples.count, min, UInt64(meanD.rounded()), UInt64(sqrt(variance).rounded()))
}
