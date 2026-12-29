// ContextSynthesisKeyInsightsGateTests.swift
//
// The C-19 key-insights provenance gate of `ContextSynthesisEngine.makeKeyInsights`:
// which sensitivity tiers contribute an excerpt, and take-then-filter order.

import Testing
import Foundation
import GeniusLocusKit
@testable import NeuronKit

@Suite("ContextSynthesisKeyInsightsGate")
struct ContextSynthesisKeyInsightsGateTests {

    /// Rows: (provenance word, admitted). Sensitivity is the 6-bit field at bits 30-35.
    /// Rust twin: key_insights_gate_admits_only_normal_and_elevated
    @Test("key-insights gate admits only normal and elevated, fails closed",
          arguments: [
              (Int64(0), true),             // normal (field 0)
              (Int64(16) << 30, true),      // elevated
              (Int64(32) << 30, false),     // restricted
              (Int64(48) << 30, false),     // secret
              (Int64(1) << 30, false),      // undeclared raw 1
              (Int64(15) << 30, false),     // undeclared raw 15
              (Int64(40) << 30, false),     // undeclared raw 40
              (Int64(-1), false),           // every bit set: field reads 63, undeclared
              (Int64(1) << 36, true),       // normal: field 0, a bit above the field set
          ] as [(Int64, Bool)])
    func keyInsightsGateAdmitsOnlyNormalAndElevated(provenance: Int64, admitted: Bool) {
        let rows = [gateDrawer(content: "excerpt line\nbody", provenance: provenance)]
        let result = ContextSynthesisEngine.makeKeyInsights(rows: rows, maxCount: 1)
        #expect(result == (admitted ? ["excerpt line"] : []))
    }

    /// Take `maxCount` rows first, then filter: the refused first row is not
    /// replaced by the third row.
    /// Rust twin: key_insights_gate_takes_then_filters
    @Test("key-insights gate takes maxCount rows, then filters")
    func keyInsightsGateTakesThenFilters() {
        let rows = [
            gateDrawer(content: "first", provenance: Int64(32) << 30),  // restricted
            gateDrawer(content: "second", provenance: 0),               // normal
            gateDrawer(content: "third", provenance: 0),                // normal
        ]
        #expect(ContextSynthesisEngine.makeKeyInsights(rows: rows, maxCount: 2) == ["second"])
    }
}

// MARK: - helpers

private func gateDrawer(content: String, provenance: Int64) -> Drawer {
    Drawer(
        id: UUID().uuidString,
        content: content,
        parentNodeId: "test-room-node",
        sourceFile: nil,
        chunkIndex: nil,
        addedBy: "test",
        filedAt: Date(timeIntervalSince1970: 0),
        embeddingModelID: "test-embed-v1",
        tombstonedAt: nil,
        removedByBatch: nil,
        provenance: provenance,
        adjectiveBitmap: 0,
        operationalBitmap: 0,
        lineageID: UUID(),
        udcCode: "",
        udcFacets: nil,
        wikidataQID: nil,
        wikidataQidsSecondary: nil
    )
}
