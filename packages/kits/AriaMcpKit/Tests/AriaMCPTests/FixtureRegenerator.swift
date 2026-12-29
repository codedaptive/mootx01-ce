// FixtureRegenerator.swift: the FixtureRegeneratorTests suite and its one test.
// The reconcile pass is in FixtureRegeneratorTests+RegeneratedFixture.swift; the
// schema readers and sorted-key serializer are in FixtureRegeneratorTests+Support.swift.

import Foundation
import Testing
import AriaMCPWire
@testable import AriaMCP

/// Regenerates aria_v2_mission02_vectors.json from the live Swift catalog.
///
/// Gate: set REGENERATE_FIXTURE=1 in the environment to write the fixture.
/// Ordinary suite runs regenerate in memory and assert byte-for-byte equality
/// with the committed fixture.
///
/// The generator is a reconciler, not a from-scratch writer. It loads the
/// existing fixture with JSONValue.parse, overwrites the live-derivable fields
/// on every row, carries help.example and help.nearest_alternative forward
/// unchanged, applies the three renames (updating each example's inner "name"
/// string), and writes the file back with all object keys sorted so the output
/// is deterministic across runs. The generator iterates the live registry and
/// rebuilds every row in place. Nothing is appended.
///
/// Catalog variants, optional operations, and non-callable help records are
/// rebuilt from the same live availability projections used by the server.
///
/// Removes moot_memory_recall_transcript from
/// negative_catalog_assertions.absent and from absent_reason, because the
/// fixture and the live catalog both carry that operation.
///
/// The generator also writes base_full_feature_roster.expected_tool_count as
/// a derived field equal to the operation count from the rebuilt operations
/// list.
///
/// Live sources:
///   ToolProjection.tools(environment: [:])          -> description, inputSchema, outputSchema
///   AriaV2SelectedCatalog.registry(environment: [:])  -> identity, effect, availability, help
///
/// Rename mapping (dead fixture name -> live name):
///   moot_confirm_migration -> moot_migration_confirm
///   moot_run_migration     -> moot_migration_run
///   moot_federated_search  -> moot_federated_recall
///
/// Run via:
///   REGENERATE_FIXTURE=1 make test-one DIR=packages/kits/AriaMcpKit SWIFT_TEST_ARGS="--filter FixtureRegeneratorTests"
@Suite("FixtureRegenerator")
struct FixtureRegeneratorTests {

    @Test func regenerateAriaV2Mission02Fixture() throws {
        // Locate the fixture from this source file's compile-time path.
        let fixturePath = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()   // .../Tests/AriaMCPTests
            .deletingLastPathComponent()   // .../Tests
            .appendingPathComponent("Conformance/aria_v2_mission02_vectors.json")

        let existingData = try Data(contentsOf: fixturePath)
        let regeneratedData = try regeneratedFixture(from: existingData)

        if ProcessInfo.processInfo.environment["REGENERATE_FIXTURE"] == "1" {
            try regeneratedData.write(to: fixturePath, options: .atomic)
        }

        let committedData = try Data(contentsOf: fixturePath)
        #expect(
            try regeneratedFixture(from: committedData) == committedData,
            "Regenerating aria_v2_mission02_vectors.json must reproduce its committed bytes"
        )

        if ProcessInfo.processInfo.environment["REGENERATE_FIXTURE"] == "1" {
            print("Regenerated \(fixturePath.lastPathComponent) deterministically.")
        }
    }
}
