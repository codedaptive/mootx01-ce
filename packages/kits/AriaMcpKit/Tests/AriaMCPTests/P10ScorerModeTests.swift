import AriaMCPWire
import Foundation
import GeniusLocusKit
import Testing
@testable import AriaMCP

@Suite("P10 explicit learned filing route")
struct P10ScorerModeTests {
    @Test func scorerReviewDefaultsToNoWritesAndApplyNeedsSelection() throws {
        let request = try AriaV2DataMobilityRequest.decode(tool: "moot_reclassify_fdc",
            arguments: .object(["mode": .string("scorer")]))
        guard case .reclassifyFDCScorer(_, let apply, _, let selections) = request else {
            Issue.record("Expected scorer route"); return
        }
        #expect(!apply)
        #expect(selections.isEmpty)
        #expect(throws: Error.self) {
            _ = try AriaV2DataMobilityRequest.decode(tool: "moot_reclassify_fdc",
                arguments: .object(["mode": .string("scorer"), "apply": .bool(true)]))
        }
        let selected = try AriaV2DataMobilityRequest.decode(tool: "moot_reclassify_fdc",
            arguments: .object(["mode": .string("scorer"), "apply": .bool(true),
                "selections": .array([.object([
                    "source_id": .string("source-1"), "result_id": .string("result-1"),
                    "source_revision_digest": .string(String(repeating: "a", count: 64))])])]))
        guard case .reclassifyFDCScorer(_, let selectedApply, _, let selectedEntries) = selected else {
            Issue.record("Expected explicit scorer apply route"); return
        }
        #expect(selectedApply && selectedEntries.count == 1)
    }
}
