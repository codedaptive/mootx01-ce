// FactVectorLifecycleTests+Filing.swift
//
// FactVectorLifecycleTests: filing with an encoder, deferred filing paid per page, the filing-rate
// benchmark and bit 14 on filing (suite declared in FactVectorLifecycleTests.swift).

import Testing
import Foundation
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import GeniusLocusKitTestSupport
@testable import LocusKit
@testable import GeniusLocusKit

extension FactVectorLifecycleTests {

    /// The stub encoder, counting its `encodeSpans` calls.
    private final class CountingEncoder: SpanEncoder, @unchecked Sendable {
        let spec = StubEncoder().spec
        private let lock = NSLock()
        private var count = 0
        var calls: Int { lock.withLock { count } }
        func reset() { lock.withLock { count = 0 } }
        func encodeQuery(_ text: String) async throws -> [Float] { StubEncoder.vector(text) }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            lock.withLock { count += 1 }
            return spans.map(StubEncoder.vector)
        }
    }

    @Test("facts filed inside a deferral are paid in one encoder call per page, as inline filing leaves them")
    func deferredFactsArePaidInBatchesLikeInlineFiling() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        let encoder = CountingEncoder()
        await kit.registerSpanEncoder(encoder, for: handle)
        let pairs = [("alpha project", "the beta team"), ("gamma desk", "the alpha crew"), ("delta lab", "the epsilon group")]
        for (i, pair) in pairs.enumerated() { try await file(kit, handle, "inline-\(i)", subject: pair.0, object: pair.1) }
        #expect(encoder.calls == 3, "inline filing: one encoder call per fact")

        encoder.reset()
        try await kit.beginDeferredFactVectors(handle)
        try await kit.beginDeferredFactVectors(handle)
        for (i, pair) in pairs.enumerated() { try await file(kit, handle, "deferred-\(i)", subject: pair.0, object: pair.1) }
        #expect(encoder.calls == 0, "no fact is encoded inside the deferral")
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countFactVectorDebt() == 3)
        #expect(try await kit.endDeferredFactVectors(handle, now: Self.now) == 0, "an inner end pays nothing")
        #expect(try await kit.endDeferredFactVectors(handle, now: Self.now) == 3)
        #expect(encoder.calls == 1, "the three facts are paid in one encoder call")
        #expect(try await estate.countFactVectorDebt() == 0)
        for i in pairs.indices {
            let fact = try #require(try await kit.ensureKGStore(for: handle, now: Self.now).getKGFact(id: "deferred-\(i)"))
            #expect(fact.isFactVectorsIndexed)
            func strip(_ rows: [SpanVectorRow]) -> [String] { rows.map { "\($0.index) \($0.startWord) \($0.endWord) \($0.int8)" } }
            #expect(strip(try await rows(store, "deferred-\(i)")) == strip(try await rows(store, "inline-\(i)")), "fact \(i)")
        }
        // After the deferral, filing is inline again.
        try await file(kit, handle, "after")
        #expect(try #require(try await kit.ensureKGStore(for: handle, now: Self.now).getKGFact(id: "after")).isFactVectorsIndexed)
    }

    /// The stub encoder plus a fixed cost per `encodeSpans` call, standing in
    /// for an accelerator's per-dispatch latency.
    private struct SlowEncoder: SpanEncoder {
        let spec = StubEncoder().spec
        let callMillis: Int
        func encodeQuery(_ text: String) async throws -> [Float] { StubEncoder.vector(text) }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            try await Task.sleep(for: .milliseconds(callMillis))
            return spans.map(StubEncoder.vector)
        }
    }

    /// Fact filing rate, inline against deferred (skipped unless
    /// MOOT_FACT_BENCH_N is a positive integer): N facts filed one by one with an encoder
    /// that costs MOOT_FACT_BENCH_CALL_MS (default 20) per call. Twin of Rust
    /// `fact_filing_rate`.
    @Test(.enabled(if: (Int(ProcessInfo.processInfo.environment["MOOT_FACT_BENCH_N"] ?? "") ?? 0) > 0,
                   "set MOOT_FACT_BENCH_N to a positive integer to run the fact filing benchmark"))
    func factFilingRate() async throws {
        let env = ProcessInfo.processInfo.environment
        let count = try #require(Int(env["MOOT_FACT_BENCH_N"] ?? ""))
        try #require(count > 0)
        let callMillis = Int(env["MOOT_FACT_BENCH_CALL_MS"] ?? "") ?? 20
        for deferred in [false, true] {
            let (kit, handle, _) = try await provision()
            await kit.registerSpanEncoder(SlowEncoder(callMillis: callMillis), for: handle)
            let clock = ContinuousClock()
            let started = clock.now
            if deferred { try await kit.beginDeferredFactVectors(handle) }
            for i in 0..<count { try await file(kit, handle, "fact-\(i)", subject: "subject \(i)", object: "object \(i)") }
            if deferred { try await kit.endDeferredFactVectors(handle, now: Self.now) }
            let elapsed = started.duration(to: clock.now)
            let seconds = Double(elapsed.components.seconds) + Double(elapsed.components.attoseconds) / 1e18
            #expect(try await kit.estate(for: handle).countFactVectorDebt() == 0)
            print("BENCH facts N=\(count) call=\(callMillis)ms \(deferred ? "deferred" : "inline"): \(String(format: "%.1f", seconds)) s, \(Int(Double(count) / seconds * 60)) facts/min")
            try await kit.close(handle)
        }
    }

    @Test("a fact filed with an active encoder has its two rows immediately")
    func filedWithEncoderIsPaidInline() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-inline")

        #expect(try await rows(store, "fact-inline").map(\.index) == [0, 1])
        let fact = try #require(try await kit.ensureKGStore(for: handle, now: Self.now).getKGFact(id: "fact-inline"))
        #expect(fact.isFactVectorsIndexed)
        let lane = try await factLane(kit, handle)
        #expect(lane.pending == 0)
        #expect(lane.detail == "model: \(Self.modelID)")
    }

    @Test("filing drops a caller-supplied bit 14 from the returned value and the stored row")
    func filingReturnsTheRowAsInsertedWithBit14Clear() async throws {
        let (kit, handle, _) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        let extraction = KGFactExtractionMetadata(
            evidenceQuote: "", evidenceStart: -1, evidenceEnd: -1,
            evidenceStartUTF8Byte: -1, evidenceEndUTF8Byte: -1, sourceDigest: "",
            extractorProviderID: "", extractorModelID: "", extractorModelVersion: "",
            extractionSchemaVersion: "", searchProjection: "", searchProjectionVersion: "",
            operationalBitmap: KGFact.factVectorsIndexedFlag | (1 << 13))
        let kgStore = try await kit.ensureKGStore(for: handle, now: Self.now)

        // No encoder: the caller's bit 14 reaches neither the returned value
        // nor the stored row.
        let owed = try await kit.captureKGFact(handle, id: "fact-owed-bits", subject: "alpha",
                                               predicate: "is", object: "one",
                                               extraction: extraction, now: Self.now)
        #expect(owed.operationalBitmap == 1 << 13, "caller input never sets bit 14")
        #expect(try #require(try await kgStore.getKGFact(id: "fact-owed-bits")).operationalBitmap == 1 << 13,
                "the stored row owes its vectors")

        // With an encoder: the returned value is still the row as inserted;
        // the store says the vectors exist.
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        let paid = try await kit.captureKGFact(handle, id: "fact-bits", subject: "alpha",
                                               predicate: "is", object: "one",
                                               extraction: extraction, now: Self.now)
        #expect(paid.operationalBitmap == 1 << 13, "caller input never sets bit 14")
        #expect(try #require(try await kgStore.getKGFact(id: "fact-bits")).isFactVectorsIndexed,
                "the store says the vectors exist")
    }
}
