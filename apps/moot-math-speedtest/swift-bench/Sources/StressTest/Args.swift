// StressTest/Args.swift
//
// The parsed stress-test command line.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

struct Args {
    var seed: UInt64 = DEFAULT_SEED
    var out: String? = nil
    var kernel: KernelKind? = nil    // nil → the default sweep, defaultSweepKernels()
    var op: String = "all"
    var quick: Bool = false
}
