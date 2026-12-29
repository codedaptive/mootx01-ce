// CatalogBench/Measurement.swift
//
// One catalog-bench result row: a primitive's canonical vector batch, timed.

struct Measurement: Codable {
    let primitive: String
    let cookbookSection: String
    let casesPerIteration: Int
    let iterations: Int
    let nsPerBatchMin: UInt64
    let nsPerBatchMean: UInt64
    let nsPerBatchStddev: UInt64
    let nsPerCaseMin: Double

    enum CodingKeys: String, CodingKey {
        case primitive
        case cookbookSection = "cookbook_section"
        case casesPerIteration = "cases_per_iteration"
        case iterations
        case nsPerBatchMin = "ns_per_batch_min"
        case nsPerBatchMean = "ns_per_batch_mean"
        case nsPerBatchStddev = "ns_per_batch_stddev"
        case nsPerCaseMin = "ns_per_case_min"
    }
}
