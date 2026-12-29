// PeriodicCoachTests.swift
//
// Golden-pin tests for PeriodicCoach.renderBlock().
//
// The canonical fixture is at:
//   Tests/Conformance/modes_coaching_fixture.json
//
// The Rust port's modes_tests.rs reads the same fixture and asserts the
// same expected_block, ensuring both ports produce byte-identical output.
// If either port diverges, the golden-pin test in that port fails.
//
// ## Template coverage
// The fixture targets Template 1 (search-heavy + hydration). Other templates
// are covered by unit-level tests in PeriodicCoachTests+Templates.swift that
// verify their trigger conditions and output format without requiring the
// shared fixture.

import Testing
import Foundation
@testable import AriaMCP

@Suite("PeriodicCoach rendering")
struct PeriodicCoachTests {

    // MARK: - Fixture loading

    /// Absolute path to the shared Conformance fixture directory.
    ///
    /// Derived from this file's source location so the path is stable
    /// regardless of the SwiftPM build directory.
    static var conformanceFixtureURL: URL {
        URL(fileURLWithPath: #filePath)           // …/Tests/AriaMCPTests/PeriodicCoachTests.swift
            .deletingLastPathComponent()           // …/Tests/AriaMCPTests
            .deletingLastPathComponent()           // …/Tests
            .appendingPathComponent("Conformance/modes_coaching_fixture.json")
    }

    /// Decode the shared coaching fixture.
    private func loadFixture() throws -> (snapshot: CoachingSnapshot, expectedBlock: String) {
        let data = try Data(contentsOf: Self.conformanceFixtureURL)
        let json = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let snapDict  = json?["snapshot"] as? [String: Any]
        let expected  = json?["expected_block"] as? String
        let toolCounts = snapDict?["toolCounts"] as? [String: Int] ?? [:]
        let bigramCounts = snapDict?["bigramCounts"] as? [String: Int] ?? [:]
        let modeCounts = snapDict?["modeAttributionCounts"] as? [String: Int] ?? [:]
        let totalCalls = snapDict?["totalCalls"] as? Int ?? 0

        let snapshot = CoachingSnapshot(
            totalCalls: totalCalls,
            toolCounts: toolCounts,
            bigramCounts: bigramCounts,
            modeAttributionCounts: modeCounts
        )
        return (snapshot, expected ?? "")
    }

    // MARK: - Golden pin (shared with Rust)

    @Test("Golden-pin: renderBlock produces byte-identical output for fixture snapshot (both ports must pass)")
    func goldenPinFixtureBlock() throws {
        let (snapshot, expectedBlock) = try loadFixture()
        let actual = PeriodicCoach.renderBlock(for: snapshot)
        #expect(actual == expectedBlock,
                "Golden-pin mismatch.\nExpected:\n\(expectedBlock)\n\nActual:\n\(actual)")
    }

    // MARK: - Golden pin: tiebreak case (shared with Rust)

    static var tieFixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance/modes_coaching_tie_fixture.json")
    }

    /// Decode the shared tie-break fixture.
    private func loadTieFixture() throws -> (snapshot: CoachingSnapshot, expectedBlock: String) {
        let data = try Data(contentsOf: Self.tieFixtureURL)
        let json = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let snapDict  = json?["snapshot"] as? [String: Any]
        let expected  = json?["expected_block"] as? String
        let toolCounts = snapDict?["toolCounts"] as? [String: Int] ?? [:]
        let bigramCounts = snapDict?["bigramCounts"] as? [String: Int] ?? [:]
        let modeCounts = snapDict?["modeAttributionCounts"] as? [String: Int] ?? [:]
        let totalCalls = snapDict?["totalCalls"] as? Int ?? 0
        let snapshot = CoachingSnapshot(
            totalCalls: totalCalls,
            toolCounts: toolCounts,
            bigramCounts: bigramCounts,
            modeAttributionCounts: modeCounts
        )
        return (snapshot, expected ?? "")
    }

    /// Gate: when two modes have equal attribution count, the sort is ascending by
    /// mode name (Filing < Recall). Without the tiebreak, Swift's dictionary sort
    /// is non-deterministic and the modes line order would vary between runs.
    @Test("Golden-pin tiebreak: tied attribution counts sort ascending by mode name (both ports must agree)")
    func goldenPinTieFixtureBlock() throws {
        let (snapshot, expectedBlock) = try loadTieFixture()
        let actual = PeriodicCoach.renderBlock(for: snapshot)
        #expect(actual == expectedBlock,
                "Tiebreak golden-pin mismatch.\nExpected:\n\(expectedBlock)\n\nActual:\n\(actual)")
    }

    // MARK: - Golden pin: template-5 tie (shared with Rust)

    /// Golden-pin: template-5 with a genuine two-mode tie (Filing=3, Recall=3).
    ///
    /// Verifies the name-ascending tiebreak in `topMode` selects Filing over Recall
    /// (F < R), producing "Focused Filing session" in the block. Without the tiebreak
    /// `Dictionary.max(by:)` is non-deterministic across runs and could emit
    /// either mode, causing intermittent cross-port parity failures.
    ///
    /// Both Swift and Rust ports assert against the same
    /// `modes_coaching_template5_tie_fixture.json` fixture.
    @Test("Template-5 tie: Filing wins over Recall via name-ascending tiebreak (golden-pin)")
    func goldenPinTemplate5TieFixtureBlock() throws {
        let fixtureURL = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()  // …/AriaMCPTests
            .deletingLastPathComponent()  // …/Tests
            .appendingPathComponent("Conformance/modes_coaching_template5_tie_fixture.json")

        let data = try Data(contentsOf: fixtureURL)
        let json = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        guard
            let snapJSON = json?["snapshot"] as? [String: Any],
            let totalCalls = snapJSON["totalCalls"] as? Int,
            let toolCountsRaw = snapJSON["toolCounts"] as? [String: Int],
            let bigramCountsRaw = snapJSON["bigramCounts"] as? [String: Int],
            let modeCountsRaw = snapJSON["modeAttributionCounts"] as? [String: Int],
            let expectedBlock = json?["expected_block"] as? String
        else {
            Issue.record("modes_coaching_template5_tie_fixture.json has unexpected structure")
            return
        }

        let snapshot = CoachingSnapshot(
            totalCalls: totalCalls,
            toolCounts: toolCountsRaw,
            bigramCounts: bigramCountsRaw,
            modeAttributionCounts: modeCountsRaw
        )
        let actual = PeriodicCoach.renderBlock(for: snapshot)
        #expect(actual == expectedBlock,
                "Template-5 tie block must match fixture (Filing wins via name-ascending tiebreak).\nExpected:\n\(expectedBlock)\n\nActual:\n\(actual)")
    }
}
