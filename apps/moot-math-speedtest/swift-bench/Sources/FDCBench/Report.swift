// FDCBench/Report.swift
//
// The fdc-bench JSON report (schema fdc-1).

struct Report: Codable {
    let schemaVersion = "fdc-1"
    let language = "swift"
    let op = "fdc_classifier_v4"
    let date: String
    let generatedAt: String
    let hardwareTag: String
    let commitSha: String
    let classifierVersion: String
    let dataVersion: String
    let semanticModelVersion: String
    let semanticModelSHA256: String
    let coldStartNs: UInt64
    let timing: [String: Int]
    let quickMode: Bool
    let measurements: [Measurement]

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case language, op, date
        case generatedAt = "generated_at"
        case hardwareTag = "hardware_tag"
        case commitSha = "commit_sha"
        case classifierVersion = "classifier_version"
        case dataVersion = "data_version"
        case semanticModelVersion = "semantic_model_version"
        case semanticModelSHA256 = "semantic_model_sha256"
        case coldStartNs = "cold_start_ns"
        case timing
        case quickMode = "quick_mode"
        case measurements
    }
}
