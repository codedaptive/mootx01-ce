// AssociationRulesTests+LabelOverflow.swift
//
// AssociationRulesTests: more than 64 distinct labels sets labelOverflow and
// rules still mine over the kept labels.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
@testable import CognitionKit
import CognitionKitTestSupport

extension AssociationRulesTests {

    // CK-AR-OV: more than 64 distinct labels trips the documented cap.
    // 62 unique rooms plus the three fixed labels every drawer carries
    // (kind, channel, sensitivity) make 65 labels, over the 64-label table.
    // The Rust twin captures the same 62 rooms, the smallest
    // count that crosses the cap. The recipe flags the overflow AND still
    // mines rules over the kept labels — the sorted table
    // keeps channel:/kind: labels (they precede room:* alphabetically),
    // which co-occur in every drawer.
    @Test("label overflow past 64 is flagged and rules still mine")
    func labelOverflowIsFlaggedAndRulesStillMine() async throws {
        let handle = makeTestHandle()
        let drawers = (0..<62).map { makeCategorizedTestDrawer($0, room: String(format: "room%02d", $0)) }
        let fake = RecipeEstateReadsFake(recallFrame: { _, _ in Array(drawers.reversed()) })

        let input = AssociationRules.Input(
            frame: LocusKit.RecallFrame(filterChain: [.unconfirmed], limit: 100),
            thresholds: .init(minSupport: 0.0, minConfidence: 0.0),
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let out = try await AssociationRules().run(
            input: input, estate: handle, reads: fake)

        #expect(out.labelOverflow, "more than 64 distinct labels flags the cap")
        #expect(out.drawerCount == 62)
        #expect(!out.rules.isEmpty,
                "rules still mine over the kept (sorted-first-64) labels")
    }
}
