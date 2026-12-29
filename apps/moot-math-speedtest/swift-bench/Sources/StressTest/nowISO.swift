// StressTest/nowISO.swift
//
// The report's generated_at timestamp.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference

func nowISO() -> String {
    let fmt = ISO8601DateFormatter()
    fmt.formatOptions = [.withInternetDateTime]
    return fmt.string(from: Date())
}
