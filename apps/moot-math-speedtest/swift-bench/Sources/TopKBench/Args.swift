// TopKBench/Args.swift
//
// The parsed topk-bench command line.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

struct Args {
    var seed: UInt64 = DEFAULT_SEED
    var out: String? = nil
    var kernel: KernelKind? = nil
    var nList: [Int] = DEFAULT_N
    var kList: [Int] = DEFAULT_K
    var quick: Bool = false
    var metric: String = "hamming"
}
