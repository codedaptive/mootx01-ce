// TopKBench/nowNS.swift
//
// The monotonic raw clock the topk-bench timing loop reads.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

@inline(__always)
func nowNS() -> UInt64 {
    var ts = timespec()
    clock_gettime(CLOCK_MONOTONIC_RAW, &ts)
    return UInt64(ts.tv_sec) * 1_000_000_000 + UInt64(ts.tv_nsec)
}
