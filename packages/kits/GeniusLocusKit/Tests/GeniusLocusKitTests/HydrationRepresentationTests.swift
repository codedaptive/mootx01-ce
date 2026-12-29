// HydrationRepresentationTests.swift
//
// Coverage for the recall-hydration representation selector and the distilled
// renderer it calls (RecallDirector/HydrationRepresentation.swift and
// RecallDirector/GeniusLocusKit+distilledRendering.swift). The distilled
// arms take the caller's ReferenceExpansionLimits; TV2 is the test that proves
// those limits reach the reducer: tiny limits refuse the expansion and the
// distiller returns the source, while generous limits compact it.
//
// Twinned with rust/src/hydration_representation.rs: both ports test the same
// vectors (the transcript, the repeated review, generous (8_388_608, 64) and
// tiny (1, 1) limits). Test names and the per-port test set differ.

import ContextDistillLib
import Foundation
import LocusKit
import SubstrateML
import Testing
@testable import GeniusLocusKit

@Suite("HydrationRepresentation")
struct HydrationRepresentationTests {

    /// Generous limits: the expansion fits, so the distiller compacts.
    static let generous = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)

    /// Tiny limits: the expansion is refused, so the distiller falls back to the source.
    static let tiny = ReferenceExpansionLimits(maxBytes: 1, maxRatio: 1)

    /// Transcript source that ContextDistillLib compacts under generous limits
    /// (the same source as ContextDistillLib rust/tests/determinism.rs `reducer_with_supplied_limits_is_deterministic`).
    /// The timestamps are Arabic-Indic digits, written as escapes so the bytes
    /// match the Rust port exactly.
    static let transcript: String =
        "## Transcript\n"
        + String(
            repeating: "[\u{0660}\u{0660}:\u{0660}\u{0661}] The spoken phrase.\n",
            count: 80)

    /// Repeated-line source for the refusal vector (twin of Rust `repeated_review`).
    /// Lines of 100+ characters that repeat become REPEAT references, and only that
    /// expansion is bounded by the limits: under tiny limits the reducer refuses and
    /// the output is the source. The timestamp transcript above is NOT such a vector:
    /// its rewrite is not limit-gated.
    static let repeatedReview: String =
        "## Review\n"
        + String(
            repeating: "The quarterly review covered the reactor schedule, the uptime figures, "
                + "and the staffing plan in detail for the whole group.\n",
            count: 30)

    static func drawer(_ content: String) -> Drawer {
        Drawer(
            content: content,
            parentNodeId: "parent",
            addedBy: "tester",
            filedAt: Date(timeIntervalSince1970: 0),
            embeddingModelID: "m1")
    }

    // TV1: generous limits compact the transcript.
    @Test func generousLimitsCompactTheTranscript() {
        let rendered = GeniusLocusKit.distilledRendering(of: Self.transcript, limits: Self.generous)
        #expect(rendered != Self.transcript)
    }

    @Test func generousLimitsCompactTheRepeatedReview() {
        let rendered = GeniusLocusKit.distilledRendering(of: Self.repeatedReview, limits: Self.generous)
        #expect(rendered != Self.repeatedReview)
    }

    // TV2: tiny limits refuse the expansion; the distiller falls back to the source.
    // This is the gate test: it fails if distilledRendering ignores its limits.
    @Test func tinyLimitsRefuseTheExpansionAndReturnTheSource() {
        let rendered = GeniusLocusKit.distilledRendering(of: Self.repeatedReview, limits: Self.tiny)
        #expect(rendered == Self.repeatedReview)
    }

    // TV3: the selector passes the caller's limits to both distilled arms.
    @Test func resolveDistilledHonoursTheCallersLimits() {
        let d = Self.drawer(Self.repeatedReview)
        #expect(
            HydrationRepresentation.distilled.resolve(for: d, limits: Self.tiny)
                == Self.repeatedReview)
        #expect(
            HydrationRepresentation.distilled.resolve(for: d, limits: Self.generous)
                == GeniusLocusKit.distilledRendering(of: Self.repeatedReview, limits: Self.generous))
    }

    @Test func distilledTokenizedIsCompactOfTheDistilledRendering() {
        let d = Self.drawer(Self.transcript)
        let distilled = GeniusLocusKit.distilledRendering(of: Self.transcript, limits: Self.generous)
        #expect(
            HydrationRepresentation.distilledTokenized.resolve(for: d, limits: Self.generous)
                == TokenCompaction.compact(distilled))
    }

    @Test func contentVariantsReadTheColumn() {
        let d = Self.drawer("The original body.")
        #expect(HydrationRepresentation.content.resolve(for: d, limits: Self.tiny) == "The original body.")
        #expect(
            HydrationRepresentation.contentTokenized.resolve(for: d, limits: Self.tiny)
                == TokenCompaction.compact("The original body."))
    }

}
