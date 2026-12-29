// SpanEncodeDutyTests.swift
//
// Three discriminating tests for SpanEncodeDuty per ENCODER_RERANK_CONTRACT
// (W4 brief §Tests, three-test suite):
//
//   1. pumpWithFakeEncoderSetsBitAndWritesSpans
//      Five drawers, fake encoder. After one pump: 5 drawers have bit 27 set
//      and spanVectors returns the expected span counts per Spanner.spans.
//      Failure mode: a drawer encoded twice or a bit set without rows.
//
//   2. encoderNilPumpCompletesNoRowsBitsClear
//      Encoder is nil. Pump completes, no rows written, one log line, bits
//      stay clear.
//      Failure mode: an error propagates to the governor.
//
//   3. contentWriteClearsBitAndNextPumpReencodes
//      Content write on an encoded drawer clears bit 27; next pump re-encodes.
//      Asserted via the store fake: the second pump writes rows for the
//      reset drawer.
//
// All tests work against the internal `SpanEncodeDuty._encodeBatch` entry
// point via fake `SpanEncodeEstateContext` and `SpanVectorWriter` injections.
// The test boundary is the `SpanDrawerItem` lightweight seam — no real Drawer,
// no real estate, no real encoder.
//
// The @Test cases live in SpanEncodeDutyTests+Batching.swift (test 1),
// SpanEncodeDutyTests+Invalidation.swift (tests 2 and 3) and
// SpanEncodeDutyTests+SpanVersion.swift; this file holds the fakes and helpers they share.

import Testing
import Foundation
import CorpusKit
import SynapseKit
@testable import GeniusLocusKit

@Suite("SpanEncodeDuty — span-encode drain duty (ENCODER_RERANK_CONTRACT §W4)")
struct SpanEncodeDutyTests {

    // MARK: - Fake encoder

    /// Fake SpanEncoder that returns deterministic float vectors.
    /// Float values are arbitrary — cross-port matching is not required
    /// per ENC-COMMON_BRIEF; span counts and bit-27 semantics must match.
    struct FakeEncoder: SpanEncoder {
        let spec: EncoderModelSpec

        init(windowWords: Int = 3, maxSpans: Int = 4) {
            spec = EncoderModelSpec(
                modelID: "fake-model",
                modelVersion: "v1",
                dim: 4,
                queryPrefix: "Q:",
                docPrefix: "D:",
                pooling: .mean,
                tokenizerHash: "abc123",
                windowWords: windowWords,
                overlapDivisor: 2,
                maxSpans: maxSpans,
                maxSequence: 512)
        }

        func encodeQuery(_ text: String) async throws -> [Float] {
            return [0.5, -0.5, 0.25, -0.25]
        }

        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            // One 4-dim unit vector per span — deterministic, non-zero.
            return spans.map { _ in [0.5, -0.5, 0.25, -0.25] }
        }
    }

    // MARK: - Fake writer (captures written rows)

    actor FakeWriter: SpanVectorWriter {
        private(set) var written: [(itemID: String, spans: [SpanVectorInput])] = []
        /// Every call in order: "begin", one "write" per drawer, "end".
        private(set) var events: [String] = []

        func writeSpanVectors(
            itemID: String,
            modelID: String,
            modelVersion: String,
            spans: [SpanVectorInput]
        ) async throws {
            written.append((itemID: itemID, spans: spans))
            events.append("write")
        }
        func beginBatch() async throws { events.append("begin") }
        func endBatch() async throws { events.append("end") }

        func callCount() -> Int { written.count }
        func spanCount(for id: String) -> Int {
            written.filter { $0.itemID == id }.map { $0.spans.count }.reduce(0, +)
        }
    }

    // MARK: - Fake estate context (protocol seam; no real estate)

    actor FakeContext: SpanEncodeEstateContext {
        // Each entry: (id, content, indexed)
        private(set) var entries: [(id: String, content: String, indexed: Bool)]

        init(items: [(id: String, content: String)]) {
            self.entries = items.map { (id: $0.id, content: $0.content, indexed: false) }
        }

        func pendingSpanEncodeBatch(limit: Int) async throws -> [SpanDrawerItem] {
            // Return up to `limit` items with bit 27 clear (indexed == false).
            return entries
                .filter { !$0.indexed }
                .prefix(limit)
                .map { SpanDrawerItem(id: $0.id, content: $0.content) }
        }

        func setSpanIndexed(drawerID: String, indexed: Bool, now: Date) async throws {
            guard let i = entries.firstIndex(where: { $0.id == drawerID }) else { return }
            entries[i] = (id: drawerID, content: entries[i].content, indexed: indexed)
        }

        func isIndexed(_ id: String) -> Bool {
            entries.first { $0.id == id }?.indexed ?? false
        }

        /// Simulate a content write: clears the indexed flag for one drawer.
        /// This mirrors the capture path — every content write clears bit 27
        /// in the same statement that bumps `content_hash` (contract §5).
        func clearBit27(for id: String) {
            guard let i = entries.firstIndex(where: { $0.id == id }) else { return }
            entries[i] = (id: id, content: entries[i].content, indexed: false)
        }

        // The drawer state the liveness recheck sees, when it differs from
        // the pending snapshot: `.some(nil)` = erased (missing or
        // tombstoned), `.some(text)` = rewritten. Drawers without an entry
        // read back their snapshot content. `pendingSpanEncodeBatch`
        // deliberately ignores this map: it models the snapshot taken
        // BEFORE the erase or rewrite landed.
        private var liveOverrides: [String: String?] = [:]

        /// Erase `id` after the pending snapshot: the recheck sees no drawer.
        func eraseAfterSnapshot(_ id: String) {
            liveOverrides[id] = .some(nil)
        }

        /// Rewrite `id` after the pending snapshot: the recheck sees `content`.
        func rewriteAfterSnapshot(_ id: String, content: String) {
            liveOverrides[id] = .some(content)
        }

        func liveSpanEncodeContent(drawerID: String) async throws -> String? {
            if let overridden = liveOverrides[drawerID] { return overridden }
            return entries.first { $0.id == drawerID }?.content
        }
    }

    // MARK: - Helpers

    let t0 = Date(timeIntervalSince1970: 1_000_000)

    func fiveItems() -> [(id: String, content: String)] {
        (0..<5).map { i in
            (id: "drawer-\(i)",
             content: "hello world foo bar baz qux quux corge grault \(i)")
        }
    }

    // MARK: - Counting encoder (ADR-028 E1)

    /// A fake encoder that counts its `encodeSpans` calls and throws when a
    /// span text carries the word `poison`, so a batch holding one bad
    /// drawer fails as a batch and only that drawer fails on its own.
    final class CountingEncoder: SpanEncoder, @unchecked Sendable {
        let spec: EncoderModelSpec
        private let lock = NSLock()
        private var _calls = 0
        var calls: Int { lock.withLock { _calls } }

        init() {
            spec = EncoderModelSpec(
                modelID: "counting-model", modelVersion: "v1", dim: 4,
                queryPrefix: "Q:", docPrefix: "D:", pooling: .mean,
                tokenizerHash: "abc123", windowWords: 3, overlapDivisor: 2,
                maxSpans: 4, maxSequence: 512)
        }

        struct Poisoned: Error {}

        func encodeQuery(_ text: String) async throws -> [Float] { [0.5, -0.5, 0.25, -0.25] }

        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            lock.withLock { _calls += 1 }
            if spans.contains(where: { $0.contains("poison") }) { throw Poisoned() }
            return spans.map { _ in [0.5, -0.5, 0.25, -0.25] }
        }
    }
}
