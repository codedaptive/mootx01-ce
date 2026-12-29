// CatalogBench/usage.swift
//
// The catalog-bench usage line; exits 2.

import Foundation

func usage() -> Never {
    fputs("usage: catalog-bench --vectors <dir> [--primitive <name>] [--out <path>] [--quick]\nDefault output: apps/moot-math-speedtest/results/<date>-<hw>/catalog-swift.json\n", stderr)
    exit(2)
}
