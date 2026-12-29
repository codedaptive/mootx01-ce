// MLBench/usage.swift
//
// The ml-bench usage line; exits 2.

import Foundation
import BenchPaths
import Harness
import SubstrateTypes
import SubstrateML
import GeniusLocusKit

func usage() -> Never {
    FileHandle.standardError.write("usage: ml-bench [--seed <0xhex>] [--algorithm <name>] [--out <path>] [--quick]\nDefault output: apps/moot-math-speedtest/results/<date>-<hw>/substrate_ml-swift.json\n".data(using: .utf8)!)
    exit(2)
}
