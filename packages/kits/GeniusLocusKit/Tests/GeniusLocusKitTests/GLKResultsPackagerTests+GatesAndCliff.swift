// GLKResultsPackagerTests+GatesAndCliff.swift
// Golden pins C (INTERMEDIATE), D (WEAK), E (cliff cutoff) and the always-mode
// kMin floor; design notes in GLKResultsPackagerTests.swift.

import Testing
@testable import GeniusLocusKit

extension GLKResultsPackagerTests {
    // MARK: C — INTERMEDIATE gate (golden pin)

    /// Golden pin C: INTERMEDIATE fixture.
    ///
    /// Fixture:
    ///   hits[0].final = 0.70, hits[1].final = 0.40
    ///   -> m1 = (0.70-0.40)/0.70 approx 0.43 >= t1=0.25 (clears CONFIDENT m1 bar)
    ///   The encoder reverses the lexical head: bm25 ranks [3,2,1] vs span ranks
    ///   [1,2,3] -> footrule = 4, max = 4, m2 = 0.0 < t2=0.50 -> CONFIDENT fails
    ///   m3 = stddev(0.80, 0.50, 0.30) approx 0.205 >= t3'=0.10 (not WEAK on m3)
    ///   m1=0.43 >= t1'=0.05 (not WEAK on m1)
    ///   -> gate: INTERMEDIATE
    ///   mode=auto -> level=l1Full, confidence=intermediate.
    @Test("auto mode INTERMEDIATE gate returns l1Full (golden pin C)")
    func autoIntermediateGateL1() {
        let answer = "moderate recall result intermediate"
        // The encoder assigns high cosine to C1 but C1 has the highest bm25 rank
        // (rank 3, lowest lexical position): the span order is the reverse of the
        // lexical order -> footrule = maximum -> m2 = 0.0 < t2=0.50.
        let hits = [
            makePackagerHit(id: "h-C1", finalScore: 0.70, spanEvidence: (3, 0.80)),
            makePackagerHit(id: "h-C2", finalScore: 0.40, spanEvidence: (2, 0.50)),
            makePackagerHit(id: "h-C3", finalScore: 0.30, spanEvidence: (1, 0.30)),
        ]
        // m2 = 0.0 < t2=0.50 -> CONFIDENT gate fails.
        let result = makePackagerResult(hits: hits)
        let packaged = packager.package(
            result: result,
            mode: .auto,
            composedAnswer: answer,
            thresholds: thresholds
        )

        // Golden pins.
        #expect(packaged.level == .l1Full)
        #expect(packaged.answerBlock != nil)
        #expect(packaged.answerBlock?.confidence == .intermediate)
        // L1: rows included (cliff cutoff may trim, but kMin=3 so at least 3 rows).
        #expect(packaged.rows.count >= thresholds.kMin)
        #expect(packaged.totalCount == 3)
    }

    // MARK: D — WEAK gate (golden pin)

    /// Golden pin D: WEAK fixture.
    ///
    /// Fixture:
    ///   hits[0].final = 0.52, hits[1].final = 0.50
    ///   -> m1 = (0.52-0.50)/0.52 approx 0.038 < t1'=0.05 -> WEAK fires on m1
    ///   Span cosines all 0.5: m3 = stddev(0.5, 0.5, 0.5) = 0.0 < t3'=0.10
    ///   -> WEAK also fires on m3
    ///   -> gate: WEAK
    ///   mode=auto -> level=rowsOnly, no answer block.
    @Test("auto mode WEAK gate returns rowsOnly with no answer block (golden pin D)")
    func autoWeakGateRowsOnly() {
        // Flat span cosines produce m3=0 (in addition to m1 being below the floor).
        let hits = [
            makePackagerHit(id: "h-D1", finalScore: 0.520, spanEvidence: (1, 0.5)),
            makePackagerHit(id: "h-D2", finalScore: 0.500, spanEvidence: (2, 0.5)),
            makePackagerHit(id: "h-D3", finalScore: 0.480, spanEvidence: (3, 0.5)),
        ]
        let result = makePackagerResult(hits: hits)
        let packaged = packager.package(
            result: result,
            mode: .auto,
            composedAnswer: "some answer text",
            thresholds: thresholds
        )

        // Golden pins.
        #expect(packaged.level == .rowsOnly)
        #expect(packaged.answerBlock == nil)
        // totalCount reflects true hit count.
        #expect(packaged.totalCount == 3)
    }

    // MARK: E — cliff cutoff

    /// Cliff cutoff: scores cliff steeply after the fourth row.
    ///
    /// Fixture (7 hits, scores: 0.90, 0.85, 0.80, 0.75, 0.20, 0.18, 0.16):
    ///   n=7, kMin=3, kMax=7
    ///   spread = score[0] - score[6] = 0.90 - 0.16 = 0.74
    ///   threshold = 0.20 × 0.74 = 0.148
    ///   Loop starts at i=kMin=3:
    ///     i=3: gap = hits[3]-hits[4] = 0.75-0.20 = 0.55 ≥ 0.148 → cliff fires, cutoff=4.
    ///   Returns 4 rows (c1..c4). The algorithm always includes at least kMin=3 rows,
    ///   then checks for cliffs beyond kMin.
    @Test("cliff cutoff stops at score cliff between rows 4 and 5 (golden pin E)")
    func cliffCutoffStopsAtCliff() {
        // Span cosines mirror the final-score order: m2=1.0. m1 approx 0.056 < t1=0.25
        // so CONFIDENT does not fire; m3 is non-trivial and m1 clears the WEAK floor
        // so INTERMEDIATE gate fires and rows are included for the cliff test.
        let hits = [
            makePackagerHit(id: "c1", finalScore: 0.90, spanEvidence: (1, 0.90)),
            makePackagerHit(id: "c2", finalScore: 0.85, spanEvidence: (2, 0.80)),
            makePackagerHit(id: "c3", finalScore: 0.80, spanEvidence: (3, 0.70)),
            makePackagerHit(id: "c4", finalScore: 0.75, spanEvidence: (4, 0.65)),
            makePackagerHit(id: "c5", finalScore: 0.20, spanEvidence: (5, 0.20)),
            makePackagerHit(id: "c6", finalScore: 0.18, spanEvidence: (6, 0.15)),
            makePackagerHit(id: "c7", finalScore: 0.16, spanEvidence: (7, 0.10)),
        ]
        let result = makePackagerResult(hits: hits)
        let packaged = packager.package(
            result: result,
            mode: .auto,
            composedAnswer: "answer text here",
            thresholds: thresholds
        )

        // The cliff at index 3→4 (0-indexed) fires: cutoff=4. The row at index 4
        // (c5, score 0.20) is excluded.
        #expect(packaged.rows.count == 4)
        #expect(packaged.rows.last?.id == "c4")
    }

    // MARK: E2 — always mode, kMin floor holds when no cliff fires

    /// With only 3 hits total (n=3, kMax=3), the loop is empty (i in 3..<3)
    /// and cutoff = kMin = 3. All 3 rows are returned.
    ///
    /// Span cosines spread wide (0.90, 0.50, 0.10) to keep m3 above the WEAK
    /// t3' floor of 0.10: stddev([0.90,0.50,0.10]) approx 0.327 >= 0.10.
    /// m1 = (0.90-0.85)/0.90 approx 0.056 < t1=0.25 so CONFIDENT does not fire;
    /// m4=false (no drawer) also prevents CONFIDENT -> INTERMEDIATE.
    @Test("always mode returns l1Full with all hits when no cliff fires")
    func alwaysModeAllHitsWhenNoCliff() {
        let hits = [
            makePackagerHit(id: "a1", finalScore: 0.90, spanEvidence: (1, 0.90)),
            makePackagerHit(id: "a2", finalScore: 0.85, spanEvidence: (2, 0.50)),
            makePackagerHit(id: "a3", finalScore: 0.80, spanEvidence: (3, 0.10)),
        ]
        let result = makePackagerResult(hits: hits)
        let packaged = packager.package(
            result: result,
            mode: .always,
            composedAnswer: "answer text",
            thresholds: thresholds
        )

        // always mode: l1Full + answer block + all rows (no cliff, n=kMin).
        #expect(packaged.level == .l1Full)
        #expect(packaged.answerBlock != nil)
        // n=3 = kMin; loop is empty; all 3 rows returned.
        #expect(packaged.rows.count == 3)
    }
}
