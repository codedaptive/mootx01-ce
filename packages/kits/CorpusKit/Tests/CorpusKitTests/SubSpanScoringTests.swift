// SubSpanScoringTests.swift
//
// Tests for SubSpanScoring. This file holds §1; the other sections are one suite per file:
// §2 CosineSimilarityTests.swift, §3 ScoreEmptyInputTests.swift, §4 ScoreNoFloatLaneTests.swift,
// §5 SubSpanRescueTests.swift, §6a ContentEngineScoreSubSpansTests.swift, §6b
// CustomSourceScoreTests.swift, §7 SubSpanBudgetTests.swift. The helper providers and source
// below are in SubSpanRangesTests+Fixtures.swift.
//
// Coverage:
//   §1  subSpanRanges — deterministic segmentation unit tests.
//         Verifies UTF-8 byte-offset calculation, window/stride arithmetic,
// and overlap stitching. The ranges are bit-identical across both ports for the same inputs.
//   §2  cosineSimilarity — inline L2-normalized dot product unit tests.
//         Covers identical, orthogonal, opposite, and zero vectors.
//   §3  score() — empty-input fast-path guard.
//         Empty query or empty candidateIDs → empty dict without hitting the
//         source or provider.
//   §4  score() — provider without a float lane (embedFloat throws).
//         Verifies silent degradation: empty dict returned, no crash.
//   §5  Sub-span rescue fixture (the 1.0.x scenario).
//         A saturated corpus where whole-doc cosine fails to separate but
//         sub-span max-cosine ranks the true answer first. Uses a
//         text-routing mock provider and a MapContentSource.
//   §6a CorpusDocumentStore integration — CorpusContentEngine.scoreSubSpans.
//         Verifies the engine delegates correctly and returns scored results.
//   §6b Custom CorpusContentSource integration — SubSpanScoring.score() direct.
// §7  SubSpanBudget — the work bound. The aggregate window budget stops the
//       walk in the caller's order and names the unscored candidates; the
//       per-record byte cap cuts on a scalar boundary; the defaults are the
//       documented bound.
//         Exercises the source-protocol path (the GLK LocusKit-backed adapter
//         profile) without a real SQL store.
//
// Model / provider helpers:
//   FirstTokenRoutingProvider  — routes embedFloat by text prefix; "target…"
//                                returns vec_A = [1.0, 0.0], others vec_B.
//   ThrowingFloatProvider      — embedFloat always throws; used in §4.
//   MapContentSource           — in-memory CorpusContentSource (dict-backed).
//
// Ingest tests (§6a) hold GlobalTestLock.shared for telemetry isolation.

import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - §1: subSpanRanges — deterministic segmentation

@Suite("§1 SubSpanRanges — deterministic segmentation", .serialized, .scratchDirectory)
struct SubSpanRangesTests {

    // §1a — empty text produces no ranges.
    @Test("empty text → empty ranges") func emptyText() {
        let ranges = SubSpanScoring.subSpanRanges(text: "", windowTokens: 32, overlapTokens: 8)
        #expect(ranges.isEmpty, "empty text must produce no ranges")
    }

    // §1b — text with no alphanumeric scalars produces no ranges.
    @Test("punctuation-only text → empty ranges") func punctuationOnly() {
        let ranges = SubSpanScoring.subSpanRanges(
            text: "   .,!?---   ", windowTokens: 4, overlapTokens: 0)
        #expect(ranges.isEmpty, "text with no alphanumeric tokens must produce no ranges")
    }

    // §1c — single token produces one range.
    @Test("single token → one range covering it") func singleToken() {
        let text = "hello"
        let ranges = SubSpanScoring.subSpanRanges(text: text, windowTokens: 4, overlapTokens: 0)
        #expect(ranges.count == 1, "single token must produce exactly one range")
        #expect(ranges[0].utf8Start == 0)
        // "hello" = 5 ASCII bytes
        #expect(ranges[0].utf8Length == 5)
        // Verify extraction round-trips.
        let utf8 = text.utf8
        let lo = utf8.index(utf8.startIndex, offsetBy: 0)
        let hi = utf8.index(lo, offsetBy: 5)
        let extracted = String(bytes: Array(utf8[lo..<hi]), encoding: .utf8)
        #expect(extracted == "hello")
    }

    // §1d — two tokens inside one window: single span covering both.
    @Test("two tokens inside one window → single span") func twoTokensSingleWindow() {
        // "hello world" — 2 tokens, window=4, no overlap → fits in one window.
        let text = "hello world"
        let ranges = SubSpanScoring.subSpanRanges(text: text, windowTokens: 4, overlapTokens: 0)
        #expect(ranges.count == 1, "two tokens within a 4-token window must produce one range")
        #expect(ranges[0].utf8Start == 0)
        // "hello world" = 11 bytes; span covers from byte 0 through end of "world" = 11.
        #expect(ranges[0].utf8Length == 11)
    }

    // §1e — eight tokens, window=4, overlap=0: two non-overlapping ranges.
    //        This is the exact fixture used in §5 (rescue test).
    @Test("eight tokens, window=4, overlap=0 → two non-overlapping spans") func eightTokensTwoWindows() {
        // Text: "n1 n2 n3 n4 t1 t2 t3 t4"
        //  byte layout (all ASCII):
        //    "n1"(0-1) " "(2) "n2"(3-4) " "(5) "n3"(6-7) " "(8) "n4"(9-10) " "(11)
        //    "t1"(12-13) " "(14) "t2"(15-16) " "(17) "t3"(18-19) " "(20) "t4"(21-22)
        //  8 tokens; window=4, stride=4 → 2 windows.
        let text = "n1 n2 n3 n4 t1 t2 t3 t4"
        let ranges = SubSpanScoring.subSpanRanges(text: text, windowTokens: 4, overlapTokens: 0)
        #expect(ranges.count == 2, "8 tokens with window=4 overlap=0 must produce 2 ranges")
        let utf8 = text.utf8
        // Window 0: "n1 n2 n3 n4" — bytes [0, 11)
        #expect(ranges[0].utf8Start == 0)
        #expect(ranges[0].utf8Length == 11)
        let span0 = extractSpan(utf8, ranges[0])
        #expect(span0 == "n1 n2 n3 n4",
            "window 0 must extract 'n1 n2 n3 n4'; got '\(span0 ?? "nil")'")
        // Window 1: "t1 t2 t3 t4" — bytes [12, 23)
        #expect(ranges[1].utf8Start == 12)
        #expect(ranges[1].utf8Length == 11)
        let span1 = extractSpan(utf8, ranges[1])
        #expect(span1 == "t1 t2 t3 t4",
            "window 1 must extract 't1 t2 t3 t4'; got '\(span1 ?? "nil")'")
    }

    // §1f — overlap stitches adjacent windows (tokens 2–3 appear in both).
    @Test("overlap=2 creates overlapping windows") func overlapStitches() {
        // "a b c d e f" — 6 tokens, window=4, overlap=2, stride=2.
        //   Window 0: tokens[0..3] = "a b c d"
        //   Window 1: tokens[2..5] = "c d e f"
        let text = "a b c d e f"
        let ranges = SubSpanScoring.subSpanRanges(text: text, windowTokens: 4, overlapTokens: 2)
        #expect(ranges.count == 2, "6 tokens with window=4 overlap=2 must produce 2 ranges")
        // Window 0 covers "a b c d".
        let utf8 = text.utf8
        let span0 = extractSpan(utf8, ranges[0])
        #expect(span0 == "a b c d", "window 0 must cover 'a b c d'; got '\(span0 ?? "nil")'")
        // Window 1 covers "c d e f".
        let span1 = extractSpan(utf8, ranges[1])
        #expect(span1 == "c d e f", "window 1 must cover 'c d e f'; got '\(span1 ?? "nil")'")
    }

    // §1g — window larger than total tokens: one span covering all tokens.
    @Test("window > token count → single span covering all tokens") func windowLargerThanTokenCount() {
        let text = "alpha beta gamma"  // 3 tokens
        let ranges = SubSpanScoring.subSpanRanges(text: text, windowTokens: 32, overlapTokens: 8)
        #expect(ranges.count == 1, "3 tokens in a 32-token window must produce 1 range")
        let utf8 = text.utf8
        let span = extractSpan(utf8, ranges[0])
        #expect(span == "alpha beta gamma")
    }

    // §1h — ASCII digits are token characters.
    @Test("ASCII digits are token characters") func asciiDigitsAreTokens() {
        // "h2o co2" — two tokens: "h2o" and "co2" (digits are in-token).
        let text = "h2o co2"
        let ranges = SubSpanScoring.subSpanRanges(text: text, windowTokens: 4, overlapTokens: 0)
        #expect(ranges.count == 1, "h2o and co2 are single tokens; both fit in window=4")
        let utf8 = text.utf8
        let span = extractSpan(utf8, ranges[0])
        #expect(span == "h2o co2")
    }
}
