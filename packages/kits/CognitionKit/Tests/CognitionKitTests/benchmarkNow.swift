// benchmarkNow.swift
//
// The caller clock for every MigrationBenchmark run in the benchmark tests.

import Foundation

/// Fixed caller `now` for every benchmark run; the recipe reads no clock.
let benchmarkNow = Date(timeIntervalSince1970: 1_700_000_000)
