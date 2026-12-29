// ComposerConformanceTests+Support.swift: fixture loading and fixture-row decoding for the composer conformance suite.

import Testing
import Foundation
@testable import AriaMCP

extension ComposerConformanceTests {

    // MARK: - Fixture path (compile-time via #filePath)

    // #filePath expands at compile time to the path of this source file:
    //   …/Tests/AriaMCPTests/ComposerConformanceTests+Support.swift
    // Two .deletingLastPathComponent() calls give …/Tests/.
    func fixtureURL() -> URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()  // → …/Tests/AriaMCPTests
            .deletingLastPathComponent()  // → …/Tests
            .appendingPathComponent("Conformance/composer_fixtures.json")
    }

    func loadCases() throws -> [[String: Any]] {
        let data = try Data(contentsOf: fixtureURL())
        let root = try JSONSerialization.jsonObject(with: data) as? [String: Any] ?? [:]
        return root["cases"] as? [[String: Any]] ?? []
    }

    // MARK: - Decoding helpers

    /// Decode one CandidateRowData from a fixture row dictionary.
    /// Row format: uuid · subject · bestSpan · sscFacts · eventTime · score (S1).
    func candidateRow(from json: [String: Any]) -> CandidateRowData {
        let id = json["id"] as? String ?? ""
        let subject = json["subject"] as? String
        let bestSpan = json["bestSpan"] as? String
        let sscFacts = json["sscFacts"] as? String
        let eventTime = json["eventTime"] as? String ?? ""
        let score = json["score"] as? Double
        return CandidateRowData(
            id: id,
            subject: subject,
            bestSpan: bestSpan,
            sscFacts: sscFacts,
            eventTime: eventTime,
            score: score,
            retrievalSource: json["retrievalSource"] as? String,
            distilled: json["distilled"] as? String,
            representation: json["representation"] as? String,
            tier: json["tier"] as? String,
            estateID: json["estateID"] as? String,
            content: json["content"] as? String
        )
    }

    /// Decode a ControlSignals from a fixture control dictionary.
    /// temporalCapability is an optional nested object; absent when nil in the fixture.
    func controlSignals(from json: [String: Any]) -> ControlSignals {
        let temporalCapability: TemporalCapability? = (json["temporalCapability"] as? [String: Any]).map { tc in
            TemporalCapability(
                mode: tc["mode"] as? String ?? "",
                source: tc["source"] as? String ?? "",
                grab: tc["grab"] as? String ?? "",
                from: tc["from"] as? String ?? "",
                to: tc["to"] as? String ?? "",
                widenedDays: tc["widenedDays"] as? Int
            )
        }
        return ControlSignals(
            discrimination: json["discrimination"] as? String,
            temporalNarration: json["temporalNarration"] as? String,
            temporalCapability: temporalCapability,
            walkStage: json["walkStage"] as? String,
            walkStoppedEarly: json["walkStoppedEarly"] as? Bool,
            degradedStages: json["degradedStages"] as? [String] ?? [],
            tieNote: json["tieNote"] as? Bool ?? false,
            hint: json["hint"] as? String
        )
    }
}
