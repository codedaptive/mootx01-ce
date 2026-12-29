// CatalogBench/measure.swift
//
// The catalog-bench timing loop: a warmup window, then a measured window.

import Foundation

func measure(
    warmupNs: UInt64,
    measureNs: UInt64,
    body: () throws -> UInt32
) rethrows -> (Int, UInt64, UInt64, UInt64) {
    let warmupStart = DispatchTime.now().uptimeNanoseconds
    var checksum: UInt32 = 0
    repeat {
        checksum ^= try body()
    } while DispatchTime.now().uptimeNanoseconds - warmupStart < warmupNs

    var samples: [UInt64] = []
    let measureStart = DispatchTime.now().uptimeNanoseconds
    repeat {
        let start = DispatchTime.now().uptimeNanoseconds
        checksum ^= try body()
        samples.append(DispatchTime.now().uptimeNanoseconds - start)
    } while DispatchTime.now().uptimeNanoseconds - measureStart < measureNs
    withExtendedLifetime(checksum) {}
    let (minimum, mean, stddev) = stats(samples)
    return (samples.count, minimum, mean, stddev)
}
