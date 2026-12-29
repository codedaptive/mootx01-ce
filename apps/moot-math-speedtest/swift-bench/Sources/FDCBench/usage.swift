// FDCBench/usage.swift
//
// The fdc-bench usage line; exits 2.

import Foundation

func usage() -> Never {
    fputs("usage: fdc-bench [--out <path>] [--quick]\nDefault output: apps/moot-math-speedtest/results/<date>-<hw>/fdc-swift.json\n", stderr)
    exit(2)
}
