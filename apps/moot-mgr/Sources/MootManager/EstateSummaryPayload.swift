// EstateSummaryPayload.swift
//
// One estate as an estate lifecycle state names it (`EstateSummary` in the
// Community contract). Every other key the daemon sends is dropped.

/// An estate's id, name and schema version label.
struct EstateSummaryPayload: Codable, Equatable, Sendable {
    let id: String
    let name: String
    let schemaVersion: String
}
