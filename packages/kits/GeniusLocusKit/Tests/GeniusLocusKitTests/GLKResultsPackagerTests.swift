// GLKResultsPackagerTests.swift
//
// Golden-pin conformance tests for GLKResultsPackager.
//
// Coverage:
//   A. never mode — fast path: rowsOnly, all hits returned, no cliff cutoff.
//   B. CONFIDENT gate — golden fixture: high margin + span cosines in lexical
//      order (m2=1.0) + answer containment → level=l0AnswerOnly, confidence=confident.
//   C. INTERMEDIATE gate — golden fixture: encoder reverses the lexical head
//      (m2=0.0 < t2) → level=l1Full, confidence=intermediate.
//   D. WEAK gate — golden fixture: very low margin (m1 < t1') and flat cosines
//      (m3=0 < t3') → level=rowsOnly, no answer block.
//   E. Cliff cutoff — verifies rows stop at the score cliff (cutoff at 4 rows
//      when the spec c=0.20 threshold is exceeded).
//   F. PackagerThresholds — decode from RecallTuningManifest JSON, partial JSON
//      fills spec defaults, and packagerThresholds projection matches manually
//      constructed PackagerThresholds.
//
// A, B and the citation tests are below; C to E are in
// GLKResultsPackagerTests+GatesAndCliff.swift; F is in
// PackagerThresholdsDecodeTests.swift. The shared fixtures are
// makePackagerHit.swift and makePackagerResult.swift.
//
// These tests form the Swift half of the dual-port conformance gate. The Rust
// twin (packager.rs) must produce the same gate branch for the same fixture
// inputs — verified in AriaMcpKit Rust tests against the same numeric seeds.
//
// No estate or async machinery required — GLKResultsPackager is a pure function.

import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit

// MARK: - Fixture helpers

/// Build a minimal Drawer suitable for containment signal tests.
private func makeDrawer(id: String = UUID().uuidString, content: String) -> LocusKit.Drawer {
    Drawer(
        id: id,
        content: content,
        parentNodeId: "test-wing-id",
        addedBy: "packager-test",
        filedAt: Date(timeIntervalSince1970: 0),
        embeddingModelID: "test-model-v1"
    )
}

// MARK: - Test suite

@Suite("GLKResultsPackager — gate branches and modes")
struct GLKResultsPackagerTests {

    let packager = GLKResultsPackager()
    let thresholds = PackagerThresholds.default // t1=0.25, t2=0.50, t1'=0.05, t3'=0.10, c=0.20, kMin=3, kMax=20

    // MARK: A — never mode fast path

    /// Golden pin A: answer:never → rowsOnly, all hits, no cliff cutoff.
    ///
    /// The never path is the byte-identical-to-today fast path; the packager
    /// must return ALL hits from the result unchanged, with level=rowsOnly and
    /// no answer block. The cliff cutoff is explicitly NOT applied.
    @Test("never mode returns rowsOnly with all hits (golden pin A)")
    func neverModeReturnsAllHits() {
        // No span evidence: never mode bypasses all gate computation, so the
        // encoder signal (m2, m3) is irrelevant here.
        let hits = [
            makePackagerHit(id: "h1", finalScore: 0.9),
            makePackagerHit(id: "h2", finalScore: 0.7),
            makePackagerHit(id: "h3", finalScore: 0.5),
            makePackagerHit(id: "h4", finalScore: 0.3),
            makePackagerHit(id: "h5", finalScore: 0.1),
        ]
        let result = makePackagerResult(hits: hits)
        let packaged = packager.package(result: result, mode: .never, composedAnswer: nil)

        // Golden pins: level=rowsOnly, no block, all 5 hits, totalCount=5.
        #expect(packaged.level == .rowsOnly)
        #expect(packaged.answerBlock == nil)
        #expect(packaged.rows.count == 5)
        #expect(packaged.totalCount == 5)
        // The first and last row IDs must match (order preserved).
        #expect(packaged.rows.first?.id == "h1")
        #expect(packaged.rows.last?.id == "h5")
    }

    // MARK: B — CONFIDENT gate (golden pin)

    /// Golden pin B: CONFIDENT fixture.
    ///
    /// Fixture:
    ///   hits[0].final = 0.90, hits[1].final = 0.30
    ///   → m1 = (0.90−0.30)/0.90 = 0.667 (rounded: 0.67) ≥ t1=0.25 ✓
    ///   span cosines [0.90, 0.50] in lexical rank order [1, 2]: footrule = 0
    ///   → m2 = 1.0 ≥ t2=0.50 ✓
    ///   m3 = stddev(0.90, 0.50) = 0.20 ≥ t3'=0.10 ✓ (not WEAK)
    ///   m4: answer "fruit banana information" appears in drawer content ✓
    ///   → gate: CONFIDENT
    ///   mode=auto → level=l0AnswerOnly, confidence=confident.
    @Test("auto mode CONFIDENT gate returns l0AnswerOnly (golden pin B)")
    func autoConfidentGateL0() {
        // The drawer content for the top hit — the answer text must have ≥60%
        // of its distinctive words present here (length > 3, not stopword).
        let topDrawer = makeDrawer(
            id: "drawer-B",
            content: "fruit banana mango recall content test paragraph information"
        )
        // Answer text: distinctive words "fruit", "banana", "information" -> all in content.
        let answer = "fruit banana information"

        // Both hits carry span evidence in rank order so the span order matches
        // the lexical order (footrule = 0, m2 = 1.0 >= t2=0.50).
        let hits = [
            makePackagerHit(id: "h-B1", finalScore: 0.90, spanEvidence: (1, 0.90), drawer: topDrawer),
            makePackagerHit(id: "h-B2", finalScore: 0.30, spanEvidence: (2, 0.50)),
        ]
        let result = makePackagerResult(hits: hits)
        let packaged = packager.package(
            result: result,
            mode: .auto,
            composedAnswer: answer,
            thresholds: thresholds
        )

        // Golden pins.
        #expect(packaged.level == .l0AnswerOnly)
        #expect(packaged.answerBlock != nil)
        #expect(packaged.answerBlock?.confidence == .confident)
        // L0: no rows sent to the client (answer only).
        #expect(packaged.rows.isEmpty)
        // totalCount carries the real hit count.
        #expect(packaged.totalCount == 2)
    }

    // MARK: Citations and the empty-answer containment rule
    // (Rust twin: packager_parity/citations.rs `citations_are_the_first_five_hydrated_hits`
    // and `auto_with_no_answer_text_never_reaches_confident`)

    /// Seven hits, two of them unhydrated (a tombstoned row the lane still
    /// scored). The block's citation ids are the first five hits filtered to
    /// the hydrated ones: `hits.prefix(5).compactMap { $0.drawer?.id }`.
    @Test("citations are the first five hydrated hits")
    func citationsAreTheFirstFiveHydratedHits() {
        let content = "fruit banana mango recall content test paragraph information"
        // Top margin (0.90 -> 0.30) clears t1; the tail steps down by 0.05.
        // Span cosines decrease in rank order so the span order matches the
        // lexical order: footrule = 0, m2 = 1.0 >= t2=0.50 -> CONFIDENT.
        let hits: [RecallHit] = (0..<7).map { i in
            let score: Float = i == 0 ? 0.90 : 0.30 - 0.05 * Float(i - 1)
            let drawer = (i == 1 || i == 3) ? nil : makeDrawer(id: "h-\(i)", content: content)
            let cosine: Float = 0.90 - 0.10 * Float(i)
            return makePackagerHit(id: "h-\(i)", finalScore: score, spanEvidence: (i + 1, cosine), drawer: drawer)
        }
        let packaged = packager.package(
            result: makePackagerResult(hits: hits),
            mode: .auto,
            composedAnswer: "fruit banana information",
            thresholds: thresholds
        )
        #expect(packaged.answerBlock?.confidence == .confident)
        #expect(packaged.answerBlock?.citationIDs == ["h-0", "h-2", "h-4"])
    }

    /// With no composed answer the containment signal is undefined and reads
    /// false, so the gate never reaches CONFIDENT and, with no text to show,
    /// no block is emitted: auto degrades to rowsOnly whatever the margins say.
    @Test("auto with no answer text never reaches CONFIDENT")
    func autoWithNoAnswerTextNeverReachesConfident() {
        let content = "fruit banana mango recall content test paragraph information"
        // Span evidence in rank order: m2=1.0 >= t2=0.50; m3=0.20 >= t3'=0.10.
        // With answer, m4=true -> CONFIDENT. Without answer, m4=false -> not CONFIDENT.
        let hits = [
            makePackagerHit(id: "h-0", finalScore: 0.90, spanEvidence: (1, 0.90), drawer: makeDrawer(id: "h-0", content: content)),
            makePackagerHit(id: "h-1", finalScore: 0.30, spanEvidence: (2, 0.50), drawer: makeDrawer(id: "h-1", content: content)),
        ]
        let result = makePackagerResult(hits: hits)
        let withAnswer = packager.package(
            result: result, mode: .auto, composedAnswer: "fruit banana information", thresholds: thresholds)
        #expect(withAnswer.answerBlock?.confidence == .confident, "control: the same hits reach CONFIDENT with a contained answer")
        let without = packager.package(result: result, mode: .auto, composedAnswer: nil, thresholds: thresholds)
        #expect(without.answerBlock == nil)
        #expect(without.level == .rowsOnly)
    }
}
