// CatalogBench/Timing.swift
//
// The timing windows a catalog-bench report records.

struct Timing: Codable {
    let warmupMs: Int
    let measureMs: Int
    let quickMode: Bool

    enum CodingKeys: String, CodingKey {
        case warmupMs = "warmup_ms"
        case measureMs = "measure_ms"
        case quickMode = "quick_mode"
    }
}
