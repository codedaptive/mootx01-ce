// CatalogBench/Report.swift
//
// The catalog-bench JSON report (schema catalog-1).

struct Report: Codable {
    let schemaVersion = "catalog-1"
    let language = "swift"
    let op = "canonical_primitive_validation"
    let date: String
    let generatedAt: String
    let hardwareTag: String
    let commitSha: String
    let vectorRoot: String
    let timing: Timing
    let platform: Platform
    let measurements: [Measurement]

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case language, op, date
        case generatedAt = "generated_at"
        case hardwareTag = "hardware_tag"
        case commitSha = "commit_sha"
        case vectorRoot = "vector_root"
        case timing, platform, measurements
    }
}
