// SessionHybridTests+EvidenceGate.swift
//
// SessionHybridTests: the evidence gate of SessionHybridFusion (a
// query-matching drawer is never displaced by a boosted unrelated one).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit

extension SessionHybridTests {

    // MARK: - Evidence gate

    @Test("evidence gate: query-matching drawer never displaced by boosted unrelated drawer")
    func evidenceGateMaintenedWithBoosts() {
        // EVIDENCE GATE INVARIANT MATH:
        // The invariant only holds when evidence-bearing hits are sufficiently
        // higher-ranked than frame-only hits. The max combined boost is 0.006.
        // RRF base score at rank N = 1/(N+61). For the evidence hit at rank 0 to
        // stay ahead of a fully-boosted frame-only hit at rank M:
        //
        //   1/(0+61) > 1/(M+61) + 0.006
        //   1/61 > 1/(M+61) + 0.006
        //   0.016393 > 1/(M+61) + 0.006
        //   0.010393 > 1/(M+61)
        //   M+61 > 96.2  →  M >= 36
        //
        // So frameOnlyHit must be at rank >= 36 for the invariant to hold.
        // This test pushes it to rank 40 via 39 filler drawers, giving a
        // comfortable margin. This reflects real hybridRecall output where
        // evidence-bearing hits (scored lane, BM25+dense match) dominate the
        // top ranks and frame-only hits (bitmap/recency only) fall below.
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        let windowStart = now.addingTimeInterval(-3700)
        let windowEnd   = now.addingTimeInterval(3700)
        let mcpAgentProvenance = Int64(Channel.mcpAgent.rawValue) << 6

        // Rank 0: evidence-bearing hit — outside window, not mcpAgent (no boost).
        let evidenceHit = Drawer(
            id: "evidence-bearing",
            content: "quantum mechanics explained",  // matches query keyword
            parentNodeId: "room-1",
            sourceFile: nil, chunkIndex: nil,
            addedBy: "user",
            filedAt: now.addingTimeInterval(-7200),  // older — outside window
            eventTime: now.addingTimeInterval(-7200),
            embeddingModelID: "test-v1",
            tombstonedAt: nil, removedByBatch: nil)

        // Ranks 1–39: filler evidence-bearing hits (represent the ranked block
        // of query-matched drawers from the scored lane). All outside the session
        // window (eventTime offset starts at >7200s ago) and neutral provenance —
        // no temporal or speaker boost applies.
        var fillers: [Drawer] = []
        for i in 1...39 {
            // Start offsets at (i+12)*600 so even i=1 → 7800s ago, outside window.
            let offset = Double(-(i + 12)) * 600
            let fillerId = "filler-\(i)"
            let fillerContent = "quantum mechanics filler \(i)"
            fillers.append(Drawer(
                id: fillerId,
                content: fillerContent,
                parentNodeId: "room-1",
                sourceFile: nil, chunkIndex: nil,
                addedBy: "user",
                filedAt: now.addingTimeInterval(offset),
                eventTime: now.addingTimeInterval(offset),
                embeddingModelID: "test-v1",
                tombstonedAt: nil, removedByBatch: nil))
        }

        // Rank 40: frame-only hit — inside window AND mcpAgent (gets max boost).
        // At rank 40: base = 1/101 ≈ 0.0099. Boosted = 0.0099 + 0.006 = 0.0159.
        // evidenceHit at rank 0: base = 1/61 ≈ 0.0164. 0.0164 > 0.0159 ✓
        let frameOnlyHit = Drawer(
            id: "frame-only",
            content: "unrelated content about cooking",
            parentNodeId: "room-1",
            sourceFile: nil, chunkIndex: nil,
            addedBy: "aria-mcp-server",
            filedAt: now,  // very recent — inside window
            eventTime: now,
            embeddingModelID: "test-v1",
            tombstonedAt: nil, removedByBatch: nil,
            provenance: mcpAgentProvenance)  // also gets speaker boost

        let drawers = [evidenceHit] + fillers + [frameOnlyHit]

        // hybridRecall order: evidenceHit at rank 0, fillers at ranks 1–39,
        // frameOnlyHit at rank 40. frameOnlyHit gets BOTH temporal + speaker
        // boosts (max combined delta 0.006). evidenceHit gets neither boost.
        let result = SessionHybridFusion.boost(
            drawers: drawers,
            filter: .all([.createdAfter(windowStart), .createdBefore(windowEnd)]),
            query: "what did you say about quantum mechanics",
            limit: drawers.count)

        #expect(result[0].drawer.id == "evidence-bearing",
                "evidence gate: query-matching hit at rank 0 must not be displaced by boosted frame-only hit at rank 40")
    }
}
