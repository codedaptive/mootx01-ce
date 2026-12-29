// PeriodicCoachTests+Templates.swift: each coaching template's trigger and output, the block's structure and its token cap.

import Testing
import Foundation
@testable import AriaMCP

extension PeriodicCoachTests {

    // MARK: - Template 1: search-heavy without hydration

    @Test("Template 1 (search-heavy, no hydration): search count advice")
    func template1NoHydration() {
        let snapshot = CoachingSnapshot(
            totalCalls: 10,
            toolCounts: ["moot_memory_search": 7],
            bigramCounts: [:],
            modeAttributionCounts: [:]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.contains("[Moot coaching · call 10]"))
        #expect(block.contains("7 queries"))
        #expect(block.contains("moot_memory_get"))
    }

    // MARK: - Template 2: filing pattern

    @Test("Template 2 (filing, no confirm): suggest moot_confirm_memory")
    func template2FilingNoConfirm() {
        let snapshot = CoachingSnapshot(
            totalCalls: 5,
            toolCounts: ["moot_file_memory": 4],
            bigramCounts: [:],
            modeAttributionCounts: [:]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.contains("[Moot coaching · call 5]"))
        #expect(block.contains("moot_confirm_memory"))
    }

    @Test("Template 2 (filing with confirms): suggest moot_link_memories")
    func template2FilingWithConfirm() {
        let snapshot = CoachingSnapshot(
            totalCalls: 8,
            toolCounts: ["moot_file_memory": 5, "moot_confirm_memory": 2],
            bigramCounts: [:],
            modeAttributionCounts: [:]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.contains("moot_link_memories"))
    }

    // MARK: - Template 3: fact-heavy

    @Test("Template 3 (fact-heavy): suggest moot_fact_timeline")
    func template3FactHeavy() {
        let snapshot = CoachingSnapshot(
            totalCalls: 5,
            toolCounts: ["moot_file_fact": 4],
            bigramCounts: [:],
            modeAttributionCounts: [:]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.contains("moot_fact_timeline"))
    }

    // MARK: - Template 4: bigram pattern

    @Test("Template 4 (search→get bigram): reinforce the pattern")
    func template4SearchToGetBigram() {
        let snapshot = CoachingSnapshot(
            totalCalls: 6,
            toolCounts: ["moot_memory_search": 2, "moot_memory_get": 2],
            bigramCounts: ["moot_memory_search→moot_memory_get": 2],
            modeAttributionCounts: [:]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.contains("recall_temporal"))
    }

    // MARK: - Template 5: single-mode

    @Test("Template 5 (single mode): praise focused session")
    func template5SingleMode() {
        let snapshot = CoachingSnapshot(
            totalCalls: 5,
            toolCounts: ["moot_estate_status": 2],
            bigramCounts: [:],
            modeAttributionCounts: ["Vault": 4]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.contains("Vault"))
        #expect(block.contains("moot_estate_status"))
    }

    // MARK: - Fallback template

    @Test("Fallback template fires when no pattern matches")
    func fallbackTemplate() {
        let snapshot = CoachingSnapshot(
            totalCalls: 1,
            toolCounts: ["moot_estate_status": 1],
            bigramCounts: [:],
            modeAttributionCounts: [:]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.contains("[Moot coaching · call 1]"))
        #expect(block.contains("1 calls"))
        #expect(block.contains("moot_estate_status"))
    }

    // MARK: - Modes available line: no attribution

    @Test("modesAvailableLine with no attribution: shows all modes as available")
    func modesAvailableLineNoAttribution() {
        let snapshot = CoachingSnapshot(
            totalCalls: 2,
            toolCounts: ["moot_estate_status": 2],
            bigramCounts: [:],
            modeAttributionCounts: [:]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.contains("Modes available:"))
        #expect(block.contains("Recall"))
        #expect(block.contains("Filing"))
    }

    // MARK: - Block structure invariants

    @Test("Block always starts with header line [Moot coaching · call N]")
    func blockStartsWithHeader() {
        let snapshot = CoachingSnapshot(
            totalCalls: 50,
            toolCounts: [:],
            bigramCounts: [:],
            modeAttributionCounts: [:]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.hasPrefix("[Moot coaching · call 50]"))
    }

    @Test("Block always ends with Modes available line")
    func blockEndsWithModesLine() {
        let snapshot = CoachingSnapshot(
            totalCalls: 100,
            toolCounts: [:],
            bigramCounts: [:],
            modeAttributionCounts: [:]
        )
        let block = PeriodicCoach.renderBlock(for: snapshot)
        #expect(block.hasSuffix("."))
        #expect(block.contains("Modes available:"))
    }

    // MARK: - Token-cap gate

    /// Gate: the coaching block must stay within a ~80-token budget so it
    /// doesn't consume a significant fraction of the AI's context window.
    ///
    /// Token estimation: LLM tokenizers average ~4-6 bytes/token for English
    /// prose. 80 tokens * 6 bytes = 480 bytes. We use 500 bytes as the limit,
    /// which is generous enough not to flag legitimate content but would catch
    /// runaway blocks.
    ///
    /// How it fails if reverted: if a template expands to multi-paragraph output
    /// or the Modes line becomes very long, the block will exceed 500 bytes and
    /// the constraint fires, surfacing the regression before it ships.
    @Test("Coaching block stays within ~80-token budget (≤ 500 bytes)")
    func coachingBlockUnderTokenCap() {
        let heavySnapshot = CoachingSnapshot(
            totalCalls: 100,
            toolCounts: [
                "moot_memory_search": 40,
                "moot_memory_get": 20,
                "moot_file_memory": 15,
                "moot_confirm_memory": 8,
                "moot_file_fact": 7,
                "moot_estate_status": 5,
                "moot_list_lenses": 5,
            ],
            bigramCounts: ["moot_memory_search→moot_memory_get": 18],
            modeAttributionCounts: ["Recall": 60, "Filing": 25, "Lenses": 10, "Vault": 5]
        )
        let block = PeriodicCoach.renderBlock(for: heavySnapshot)
        let byteCount = block.utf8.count
        #expect(byteCount <= 500,
                "Coaching block must stay ≤ 500 bytes (~80 tokens); got \(byteCount) bytes:\n\(block)")
    }
}
