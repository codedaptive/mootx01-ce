// SessionHybridTests+SpeakerBoost.swift
//
// SessionHybridTests: the speaker-aware boost of SessionHybridFusion
// (self-reference detection and the mcpAgent lift).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit

extension SessionHybridTests {

    // MARK: - Speaker-aware boost

    @Test("speaker boost is active only for self-reference queries")
    func speakerBoostDetection() {
        #expect(SessionHybridFusion.isSelfReferenceQuery("what did you say about that"))
        #expect(SessionHybridFusion.isSelfReferenceQuery("you mentioned the deadline"))
        #expect(SessionHybridFusion.isSelfReferenceQuery("your earlier response was correct"))
        #expect(SessionHybridFusion.isSelfReferenceQuery("as you said, the answer is"))

        // Non-self-reference queries should NOT trigger the boost.
        #expect(!SessionHybridFusion.isSelfReferenceQuery("what is quantum entanglement"))
        #expect(!SessionHybridFusion.isSelfReferenceQuery("find sessions about databases"))
        #expect(!SessionHybridFusion.isSelfReferenceQuery("recent notes on Swift concurrency"))
    }

    @Test("speaker boost lifts mcpAgent drawer for self-reference query")
    func speakerBoostMcpAgentRank() {
        // Two drawers with identical content. One has channel == .mcpAgent
        // (AI-authored); the other has channel == .uiTyped (user-authored).
        // For a self-reference query, the AI-authored drawer should score higher.
        //
        // Provenance packing: channel occupies bits 6–11 of the provenance
        // bitmap. mcpAgent has rawValue 2, so provenance = 2 << 6 = 128.
        // uiTyped has rawValue 0, so provenance = 0.
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        let mcpAgentProvenance = Int64(Channel.mcpAgent.rawValue) << 6
        let userProvenance = Int64(Channel.uiTyped.rawValue) << 6

        let mcpDrawer = Drawer(
            id: "mcp-authored",
            content: "I said the deployment was ready",
            parentNodeId: "room-1",
            sourceFile: nil, chunkIndex: nil,
            addedBy: "aria-mcp-server",
            filedAt: now,
            eventTime: now,
            embeddingModelID: "test-v1",
            tombstonedAt: nil, removedByBatch: nil,
            provenance: mcpAgentProvenance)

        let userDrawer = Drawer(
            id: "user-authored",
            content: "the deployment was ready",
            parentNodeId: "room-1",
            sourceFile: nil, chunkIndex: nil,
            addedBy: "human-user",
            filedAt: now,
            eventTime: now,
            embeddingModelID: "test-v1",
            tombstonedAt: nil, removedByBatch: nil,
            provenance: userProvenance)

        // Place user-authored first (would win without boost), mcp-authored second.
        let drawers = [userDrawer, mcpDrawer]
        let result = SessionHybridFusion.boost(
            drawers: drawers,
            filter: .unconfirmed,
            query: "what did you say about the deployment",
            limit: 10)

        #expect(result[0].drawer.id == "mcp-authored",
                "speaker boost must lift AI-authored drawer for self-reference query")
    }

    @Test("speaker boost is inactive for non-self-reference queries")
    func speakerBoostInactiveForNonSelfReference() {
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        let mcpAgentProvenance = Int64(Channel.mcpAgent.rawValue) << 6
        let mcpDrawer = Drawer(
            id: "mcp-authored",
            content: "deployment notes",
            parentNodeId: "room-1",
            sourceFile: nil, chunkIndex: nil,
            addedBy: "aria-mcp-server",
            filedAt: now,
            eventTime: now,
            embeddingModelID: "test-v1",
            tombstonedAt: nil, removedByBatch: nil,
            provenance: mcpAgentProvenance)

        let userDrawer = Drawer(
            id: "user-authored",
            content: "deployment notes",
            parentNodeId: "room-1",
            sourceFile: nil, chunkIndex: nil,
            addedBy: "human-user",
            filedAt: now,
            eventTime: now,
            embeddingModelID: "test-v1",
            tombstonedAt: nil, removedByBatch: nil)

        // Not a self-reference query — speaker boost is inactive.
        let result = SessionHybridFusion.boost(
            drawers: [userDrawer, mcpDrawer],
            filter: .unconfirmed,
            query: "find deployment notes",
            limit: 10)

        // Without speaker boost, original order is preserved (user-authored first).
        #expect(result[0].drawer.id == "user-authored",
                "no speaker boost for non-self-reference query — hybridRecall order kept")
    }
}
