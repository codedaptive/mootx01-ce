// MLBench/Measurement.swift
//
// One ml-bench result row: an algorithm timed at one size.

struct Measurement {
    let algorithm: String
    let params: String
    let iterations: Int
    let nsPerCallMin: UInt64
    let nsPerCallMean: UInt64
    let nsPerCallStddev: UInt64
}
