// SessionHybridTests+NoBoost.swift
//
// SessionHybridTests: with no temporal bounds and no self-reference,
// SessionHybridFusion returns the hybridRecall order unchanged.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit

extension SessionHybridTests {

    // MARK: - No-boost no-op

    @Test("no-boost: SessionHybridFusion preserves hybridRecall order when no boosts apply")
    func noBoostPreservesOrder() {
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        let drawers = (0..<4).map { i -> Drawer in
            Drawer(
                id: "d-\(i)",
                content: "item \(i)",
                parentNodeId: "room-1",
                sourceFile: nil, chunkIndex: nil,
                addedBy: "user",
                filedAt: now.addingTimeInterval(Double(-i) * 300),
                eventTime: now.addingTimeInterval(Double(-i) * 300),
                embeddingModelID: "test-v1",
                tombstonedAt: nil, removedByBatch: nil)
        }

        // Filter with no temporal bounds, query with no self-reference.
        let result = SessionHybridFusion.boost(
            drawers: drawers,
            filter: .unconfirmed,
            query: "find items",
            limit: 10)

        let expectedOrder = ["d-0", "d-1", "d-2", "d-3"]
        let actualOrder = result.map { $0.drawer.id }
        #expect(actualOrder == expectedOrder,
                "no boosts active — SessionHybridFusion must return input order unchanged")
    }
}
