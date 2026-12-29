// StressTest/usage.swift
//
// The stress-test usage text; exits 2.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func usage() -> Never {
    FileHandle.standardError.write("""
    usage: stress-test [--seed <0xhex>] [--op <name>] \
    [--kernel <name> | --all] [--out <path>] [--quick]

    Ops:     hamming, simhash, or_reduce, all (default: all)
    Kernels: scalar, simd, or use --all for the default sweep, scalar
             then simd (default: --all). neon and metal run only when
             named by --kernel.
    Output:  --out <path> may be a directory (the binary names the
             file) or a .json path. Default:
             apps/moot-math-speedtest/results/{date}-{hw}/ directory.

    """.data(using: .utf8)!)
    exit(2)
}
