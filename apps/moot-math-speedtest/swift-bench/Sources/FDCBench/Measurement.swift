// FDCBench/Measurement.swift
//
// One fdc-bench result row: an operation timed on one workload.

struct Measurement: Codable {
    let operation: String
    let workload: String
    let bytes: Int
    let tokens: Int
    let iterations: Int
    let nsPerCallMin: UInt64
    let nsPerCallMean: UInt64
    let nsPerCallStddev: UInt64

    enum CodingKeys: String, CodingKey {
        case operation, workload, bytes, tokens, iterations
        case nsPerCallMin = "ns_per_call_min"
        case nsPerCallMean = "ns_per_call_mean"
        case nsPerCallStddev = "ns_per_call_stddev"
    }
}
