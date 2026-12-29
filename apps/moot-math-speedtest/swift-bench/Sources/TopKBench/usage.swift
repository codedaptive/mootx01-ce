// TopKBench/usage.swift
//
// The topk-bench usage text; exits 2.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

func usage() -> Never {
    FileHandle.standardError.write("""
    usage: topk-bench [--seed <0xhex>] [--metric <hamming|jaccard>] [--kernel <name>] \
    [--n <comma-list>] [--k <comma-list>] [--out <path>] [--quick]

    Defaults:
      N: 256, 1024, 4096, 16384, 65536, 262144, 1048576
      K: 1, 4, 10, 32, 100

    Output:  --out <path> is written verbatim as a .json file. Default:
             apps/moot-math-speedtest/results/{date}-{hw}/ directory.

    """.data(using: .utf8)!)
    exit(2)
}
