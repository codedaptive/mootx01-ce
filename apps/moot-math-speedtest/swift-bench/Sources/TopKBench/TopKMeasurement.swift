// TopKBench/TopKMeasurement.swift
//
// One topk-bench result row: a (kernel, N, K) cell.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

struct TopKMeasurement {
    let kernel: KernelKind
    let n: Int
    let k: Int
    let iterations: UInt64
    let nsMin: UInt64
    let nsMean: UInt64
    let nsStddev: UInt64
}
