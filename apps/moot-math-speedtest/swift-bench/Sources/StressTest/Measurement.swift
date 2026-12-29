// StressTest/Measurement.swift
//
// One stress-test result row: a (kernel, op, batch size, mode) cell.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

struct Measurement {
    let kernel: KernelKind
    let op: Op
    let batchSize: Int
    let mode: Mode
    let iterations: UInt64
    let nsMin: UInt64
    let nsMean: UInt64
    let nsStddev: UInt64
}
