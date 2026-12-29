// AnswerArgDispatchTests+AnswerBlock.swift: answer:"always" wire serialization of the
// answer block (E) and the near: anchor excluded from packager signals (F).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension AnswerArgDispatchTests {

    // MARK: - E. answer:"always" produces serialized answer block

    /// answer:"always" must produce a serialized MCP response containing an
    /// "answer: " line (the answer block). This tests the wire JSON path:
    /// ToolDispatch serializes the packager's answer block as text lines
    /// before the row table when level is L1Full or L0AnswerOnly.
    ///
    /// Fixture design: exactly ONE memory is filed with content
    /// matching the query. A single-hit recall result gives m1=1.0, m3=1.0 —
    /// both well above t1_prime=0.05 and t3_prime=0.10 — so the WEAK gate
    /// never fires. m2=0.0 (LocusOnly lane, no union profile) means CONFIDENT
    /// fails; the result is classified INTERMEDIATE. With "always" mode and a
    /// non-empty composedAnswer (ContextSynthesizer always produces a non-empty
    /// "N drawers; dominant node …" string), the answer block IS emitted.
    /// This fixture therefore guarantees CONFIDENT-or-INTERMEDIATE confidence
    /// and an unconditional answer block — no OR-tolerant fallback needed.
    ///
    /// The invariant under test: the answer block serialization code path is
    /// reachable and wired to the packager output (spec §3).
    @Test("answer:always serializes answer block in MCP response when content is present")
    func alwaysAnswerSerializesAnswerBlock() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()
        // File exactly ONE memory so the single-hit case forces m1=1.0
        // (Swift: `return top.isEmpty ? 0.0 : 1.0` for the single-element path).
        // Single hit → m1=1.0, m3=1.0 → WEAK gate does NOT fire → answer block IS emitted.
        try await fileMemory(
            content: "xenolith quartz prismatic geological crystal formation volcanic xenolith quartz",
            location: "answer-always-e/1",
            dispatcher: dispatcher
        )

        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "query": .string("xenolith quartz prismatic geological"),
                "answer": .string("always"),
            ])
        )
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""

        // The answer block is prepended BEFORE the found-N header.
        // Text layout: "answer: ...\nconfidence: ...\nsignals: ...\nfound N candidate..."
        // So we use contains(), not hasPrefix(), for the found-N header.
        #expect(text.contains("found 1 candidate memory"), "always-mode response must contain found-N header; got: \(text.prefix(120))")

        // Single-hit fixture → INTERMEDIATE confidence guaranteed → answer block emitted.
        // The answer block is at the START of the text (no preceding newline).
        let hasAnswerLine = text.hasPrefix("answer: ")
        #expect(
            hasAnswerLine,
            "answer:always with single-hit INTERMEDIATE fixture must produce answer block; signals: \(text.prefix(300))"
        )
        // Signals line must accompany the answer block (spec §3: both always present).
        // Signals is on the third line, so it IS preceded by a newline.
        #expect(
            text.contains("\nsignals: "),
            "signals: line must accompany answer block; got: \(text.prefix(300))"
        )
    }

    // MARK: - F. near: anchor excluded from packager signals, not just from rows

    /// answer:"always" with a near:<anchor_id> query: the PACKAGER must receive
    /// the post-anchor-exclusion hit list so gate signals (m1, m4) are computed
    /// on the ranked set the caller receives — not on the pre-exclusion list that
    /// includes the pivot row.
    ///
    /// Fixture design:
    ///   1. File ONE anchor memory (its content becomes the near: query).
    ///   2. File ONE non-anchor memory so there is exactly one hit after exclusion.
    ///   3. The anchor self-matches as rank-0 (highest score: query = anchor
    ///      content verbatim); the non-anchor is rank-1.
    ///   4. After exclusion the packager receives a single-hit result.
    ///      Single-hit → m1=1.0 (Swift: `return top.isEmpty ? 0.0 : 1.0`).
    ///      After round2: margin=1.0. The signals: line must say `margin=1.0`.
    ///
    /// Discriminating gate: if the packager received the PRE-exclusion list
    /// (anchor + non-anchor = 2 hits), m1 would be (anchorScore - nonAnchorScore)
    /// / anchorScore < 1.0, and the signals line would say `margin=X.XX` where
    /// X.XX < 1.0. The assertion `margin=1.0` would fail.
    ///
    /// FoundCount gate: the response must contain "found 1 candidate memory" — the
    /// packager's totalCount is 1 because it received only the non-anchor hit
    /// (a pre-exclusion list would give totalCount 2, failing here).
    /// The answer block is prepended before found-N, so use contains().
    @Test("near: anchor excluded from packager signals (discriminating: margin=1.0 proves post-filter)")
    func nearAnchorExcludedFromPackagerSignals() async throws {
        let (dispatcher, _, _) = try await makeDispatcher()

        // File the anchor memory and capture its UUID from the response.
        let anchorIDRaw = try await fileMemory(
            content: "zephyr luminescent abstract pivot node proximity search anchor testing fixture",
            location: "near-tests-f/anchor",
            dispatcher: dispatcher
        )
        // fileMemory returns the UUID directly (first line, "filed memory " stripped).
        let anchorID = anchorIDRaw.trimmingCharacters(in: .whitespacesAndNewlines)

        guard !anchorID.isEmpty, UUID(uuidString: anchorID) != nil else {
            // Anchor ID extraction failed — the filing response format may have changed.
            Issue.record("Could not extract anchor UUID from filing response: '\(anchorIDRaw)'")
            return
        }

        // File exactly ONE non-anchor memory. After anchor exclusion, this is the
        // only hit the packager sees → single-hit → m1=1.0 (guaranteed).
        try await fileMemory(
            content: "related proximity fixture memory zephyr luminescent abstract testing",
            location: "near-tests-f/related",
            dispatcher: dispatcher
        )

        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object([
                "near": .string(anchorID),
                // answer:"always" is required to surface the signals: line.
                // The single-hit post-exclusion result is NOT WEAK (m1=1.0, m3=1.0),
                // so the answer block IS emitted and signals: appears in the wire text.
                "answer": .string("always"),
            ])
        )
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""

        // FoundCount gate: only 1 hit reaches the packager after anchor exclusion.
        // If the packager received 2 hits → totalCount=2 → "found 2 candidate memories".
        // The answer block is prepended before found-N, so use contains().
        #expect(
            text.contains("found 1 candidate memory"),
            "near:+answer:always must report found 1 (anchor excluded from packager input); got: \(text.prefix(120))"
        )

        // Anchor UUID must not appear in response rows.
        #expect(
            !text.contains(anchorID),
            "near: anchor UUID must not appear in response rows; found in: \(text.prefix(300))"
        )

        // Signals gate: single-hit post-exclusion gives m1=1.0 after round2.
        // A 2-hit pre-exclusion input gives m1 = (anchorScore-nonAnchorScore)/anchorScore,
        // which is < 1.0 and fails this assertion.
        #expect(
            text.contains("margin=1.0"),
            "signals: must show margin=1.0 (single post-exclusion hit); proves packager received anchor-excluded ranked set. got: \(text.prefix(400))"
        )
    }
}
