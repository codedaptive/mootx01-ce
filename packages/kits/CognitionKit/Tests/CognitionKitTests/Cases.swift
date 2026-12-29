// Cases.swift
//
// The shared composed-recall executor cases (Fixtures/composed_recall_cases.json),
// decoded by both ports.

import Foundation
@testable import LocusKit
@testable import CognitionKit
@testable import GeniusLocusKit

/// The shared executor cases.
struct Cases: Decodable {
    struct FilterSpec: Decodable { let admit_superseded: Bool; let event_before: Int? }
    struct Trace: Decodable, Equatable {
        let gathered: Int; let bounded: Int; let units: Int; let afterThreshold: Int; let picked: Int
    }
    struct Expected: Decodable {
        let units: [[String]]; let replaced_by: [Int?]; let bodies: [[String]]; let cut: [String?]
        let scores: [[String: Double]]; let absent: [ScoreSignal]; let withheld: Int; let trace: Trace
    }
    struct Case: Decodable {
        let name: String; let filter: FilterSpec; let as_of: Int?; let span: Bool
        let config: ComposedRecallConfig; let expected: Expected
    }
    struct Refusal: Decodable {
        let name: String; let config: ComposedRecallConfig; let as_of: Int?; let parameter: String; let reason: String
    }

    let wire: ComposedRecallConfig
    let cases: [Case]
    let refusals: [Refusal]
    let absent_refusal: Refusal

    static let url = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()
        .appendingPathComponent("Fixtures")
        .appendingPathComponent("composed_recall_cases.json")

    static func load() throws -> Cases {
        try JSONDecoder().decode(Cases.self, from: Data(contentsOf: url))
    }

    /// The raw `undecodable` configurations, one JSON object each.
    static func undecodable() throws -> [Data] {
        let root = try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as! [String: Any]
        return try (root["undecodable"] as! [Any]).map { try JSONSerialization.data(withJSONObject: $0) }
    }
}
