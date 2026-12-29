// TopKBench/todayDate.swift
//
// The UTC run date, yyyy-MM-dd.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

func todayDate() -> String {
    let fmt = DateFormatter()
    fmt.dateFormat = "yyyy-MM-dd"
    fmt.timeZone = TimeZone(identifier: "UTC")
    return fmt.string(from: Date())
}
