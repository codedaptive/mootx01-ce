// SpanEncodeDutyTests+Invalidation.swift
// SpanEncodeDutyTests: nil encoder, content-write re-encode and in-flight erase or rewrite (suite declared in SpanEncodeDutyTests.swift).

import Testing
import Foundation
import CorpusKit
import SynapseKit
@testable import GeniusLocusKit

extension SpanEncodeDutyTests {
    // MARK: - Test 2: encoder nil — pump completes, no rows, bits stay clear

    @Test("encoder nil: pump completes silently, no rows written, bits stay clear")
    func encoderNilPumpCompletesNoRowsBitsClear() async throws {
        let context = FakeContext(items: fiveItems())
        let writer = FakeWriter()

        // Encoder is nil: duty must skip without error (failure mode: throws).
        let result = try await SpanEncodeDuty._encodeBatch(
            context: context,
            encoder: nil,   // nil encoder
            writer: writer,
            limit: 64,
            now: t0)

        #expect(result.encodedSourceIDs.isEmpty)
        #expect(result.encoded == 0, "nil encoder → zero encoded")
        #expect(result.skipped == 0, "nil encoder → zero skipped (early return)")
        #expect(result.failed == 0, "nil encoder → zero failed (early return)")

        let callCount = await writer.callCount()
        #expect(callCount == 0, "nil encoder → no rows written")

        // Bits must stay clear (retry on next pump when encoder becomes available).
        for i in 0..<5 {
            let id = "drawer-\(i)"
            let indexed = await context.isIndexed(id)
            #expect(!indexed, "drawer \(id) must not have bit 27 set when encoder is nil")
        }
    }

    // MARK: - Test 3: content write clears bit 27 and next pump re-encodes

    @Test("content write clears bit 27 and next pump re-encodes the drawer")
    func contentWriteClearsBitAndNextPumpReencodes() async throws {
        let context = FakeContext(items: fiveItems())
        let writer = FakeWriter()
        let encoder = FakeEncoder(windowWords: 3, maxSpans: 4)

        // First pump: encode all five drawers.
        _ = try await SpanEncodeDuty._encodeBatch(
            context: context, encoder: encoder, writer: writer, limit: 64, now: t0)

        // All five must be indexed after the first pump.
        for i in 0..<5 {
            let indexed = await context.isIndexed("drawer-\(i)")
            #expect(indexed, "drawer-\(i) must be indexed after first pump")
        }

        let callsAfterFirstPump = await writer.callCount()
        #expect(callsAfterFirstPump == 5)

        // Simulate a content write on drawer-2: clears bit 27.
        // This mirrors what the capture path does when new content arrives.
        await context.clearBit27(for: "drawer-2")

        let bit27AfterClear = await context.isIndexed("drawer-2")
        #expect(!bit27AfterClear, "bit 27 must be clear after simulated content write")

        // Second pump: only drawer-2 is pending.
        let result2 = try await SpanEncodeDuty._encodeBatch(
            context: context, encoder: encoder, writer: writer, limit: 64, now: t0)

        #expect(result2.encoded == 1, "second pump must re-encode the 1 cleared drawer")
        #expect(result2.skipped == 0)
        #expect(result2.failed == 0)

        let callsAfterSecondPump = await writer.callCount()
        #expect(callsAfterSecondPump == 6,
            "6 total write calls: 5 from first pump + 1 re-encode from second pump")

        // Bit 27 must be re-set on drawer-2.
        let bit27AfterReencode = await context.isIndexed("drawer-2")
        #expect(bit27AfterReencode, "bit 27 must be set again after re-encode")
    }

    // MARK: - Test 4: in-flight erase — no span write, bit 27 stays clear

    /// Liveness recheck: a drawer erased between the pending read and the
    /// span write gets NO span rows and keeps bit 27 clear; its four
    /// untouched siblings are encoded. Pre-fix the duty wrote rows for all
    /// five (an erased drawer's content-derived spans recreated after the
    /// erase). Twin of Rust `in_flight_erase_skips_span_write_and_keeps_bit_clear`.
    @Test("in-flight erase: the erased drawer gets no span write and bit 27 stays clear")
    func inFlightEraseSkipsSpanWrite() async throws {
        let context = FakeContext(items: fiveItems())
        await context.eraseAfterSnapshot("drawer-2")
        let writer = FakeWriter()
        let encoder = FakeEncoder(windowWords: 3, maxSpans: 4)

        let result = try await SpanEncodeDuty._encodeBatch(
            context: context, encoder: encoder, writer: writer, limit: 64, now: t0)

        #expect(result.encoded == 4, "the four live drawers are encoded")
        #expect(result.skipped == 1, "the erased drawer is skipped, not failed")
        #expect(result.failed == 0)
        let callCount = await writer.callCount()
        #expect(callCount == 4, "no span write for the erased drawer")
        let erasedSpans = await writer.spanCount(for: "drawer-2")
        #expect(erasedSpans == 0, "drawer-2 must have no span rows written")
        let indexed = await context.isIndexed("drawer-2")
        #expect(!indexed, "bit 27 stays clear on drawer-2")
    }

    // MARK: - Test 5: in-flight rewrite — stale spans are not written

    /// Liveness recheck: a drawer rewritten between the pending read and the
    /// span write gets no rows from the STALE text and keeps bit 27 clear
    /// (the next pump encodes the current text). Pre-fix the duty wrote the
    /// old text's spans and set bit 27, freezing a stale span set under a
    /// content version the drawer no longer has. Twin of Rust
    /// `in_flight_rewrite_skips_stale_span_write`.
    @Test("in-flight rewrite: the stale span set is not written and bit 27 stays clear")
    func inFlightRewriteSkipsSpanWrite() async throws {
        let context = FakeContext(items: [
            (id: "drawer-1", content: "alpha beta gamma delta epsilon zeta"),
            (id: "drawer-2", content: "one two three four five six seven"),
        ])
        await context.rewriteAfterSnapshot("drawer-2", content: "entirely different words now here")
        let writer = FakeWriter()
        let encoder = FakeEncoder(windowWords: 3, maxSpans: 4)

        let result = try await SpanEncodeDuty._encodeBatch(
            context: context, encoder: encoder, writer: writer, limit: 64, now: t0)

        #expect(result.encoded == 1)
        #expect(result.encodedSourceIDs == ["drawer-1"])
        #expect(result.skipped == 1, "the rewritten drawer is skipped this pump")
        #expect(result.failed == 0)
        let callCount = await writer.callCount()
        #expect(callCount == 1)
        let staleSpans = await writer.spanCount(for: "drawer-2")
        #expect(staleSpans == 0, "drawer-2 must not receive the stale span set")
        let indexed = await context.isIndexed("drawer-2")
        #expect(!indexed, "bit 27 stays clear on drawer-2")
    }
}
