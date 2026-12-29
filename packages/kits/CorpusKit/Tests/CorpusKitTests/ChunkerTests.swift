import Foundation
import Testing
import SubstrateTypes
@testable import CorpusKit
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// SimHash, Hamming, OR-reduce, HammingNN top-K, HLC, AuditGate, NMF, FFT
// and every other substrate primitive live in SubstrateTypes,
// SubstrateKernel and SubstrateML. Swift and Rust implementations are
// byte-identical, gated by conformance vectors
// (docs/engineering/HARNESS_REFERENCE.md).
// ─────────────────────────────────────────────────────────────────

@Suite("Chunker")
struct ChunkerTests {
    @Test func callerInstantStampsChunks() throws {
        let now = Date(timeIntervalSince1970: 1000)
        var gen = HLCGenerator(nodeID: 1)
        let chunks = try Chunker.chunk(text: "Caller supplied time.", sourceID: "fixed", now: now, hlcGenerator: &gen)
        #expect(chunks.count == 1)
        #expect(chunks.allSatisfy { $0.hlc.physicalTime == EpochMillis.from(now) })
    }

    @Test func invalidAndNegativeDatesDoNotTrap() throws {
        for instant in [Double.nan, -Double.infinity, -1] {
            var gen = HLCGenerator(nodeID: 1)
            let chunks = try Chunker.chunk(text: "Bounded time.", sourceID: "bounded",
                                           now: Date(timeIntervalSince1970: instant), hlcGenerator: &gen)
            #expect(chunks.first?.hlc.physicalTime == 0)
        }
        // Discriminates the clamp: a generator behind a negative instant would
        // follow the raw -5 ms; clamped, the stamp is at 0.
        var behind = HLCGenerator(nodeID: 1, lastPhysical: -10)
        let clamped = try Chunker.chunk(text: "Bounded time.", sourceID: "bounded",
                                        now: Date(timeIntervalSince1970: -0.005), hlcGenerator: &behind)
        #expect(clamped.map(\.hlc) == [HLC(physicalTime: 0, logicalCount: 0, nodeID: 1)])
    }

    /// SPEC B-1; twin: chunker_tests.rs chunker_short_input_is_one_chunk.
    @Test func chunkerShortInputIsOneChunk() throws {
        var gen = HLCGenerator(nodeID: 1)
        let chunks = try Chunker.chunk(text: "Hello world.", sourceID: "src-1",
                                       now: Date(timeIntervalSince1970: 1), hlcGenerator: &gen)
        let chunk = try #require(chunks.first)
        #expect(chunks.count == 1)
        #expect(chunk.sourceID == "src-1")
        #expect(chunk.startOffset == 0)
        #expect(chunk.text == "Hello world.")
    }

    /// SPEC B-1; twin: chunker_tests.rs chunker_empty_input_emits_no_chunks.
    @Test func chunkerEmptyInputEmitsNoChunks() throws {
        var gen = HLCGenerator(nodeID: 1)
        let chunks = try Chunker.chunk(text: "", sourceID: "src-5",
                                       now: Date(timeIntervalSince1970: 1), hlcGenerator: &gen)
        #expect(chunks.isEmpty)
    }

    /// SPEC B-1; twin: chunker_tests.rs chunker_respects_sentence_disabled.
    @Test func chunkerRespectsSentenceDisabled() throws {
        var gen = HLCGenerator(nodeID: 1)
        let text = "no sentence boundaries here just one giant line"
        let chunks = try Chunker.chunk(text: text, sourceID: "src-3",
            configuration: ChunkerConfiguration(targetChars: 20, overlapChars: 0, respectSentences: false),
            now: Date(timeIntervalSince1970: 1), hlcGenerator: &gen)
        #expect(chunks.count == 1)
        #expect(chunks.first?.text == text)
    }

    @Test func chunkerProducesNonEmptyChunks() throws {
        let text = String(repeating: "This is a test sentence. ", count: 50)
        var gen = HLCGenerator(nodeID: 1)
        let chunks = try Chunker.chunk(
            text: text,
            sourceID: "doc-1",
            configuration: ChunkerConfiguration(targetChars: 200, overlapChars: 20),
            now: Date(timeIntervalSince1970: 1000),
            hlcGenerator: &gen
        )
        #expect(!chunks.isEmpty)
        for c in chunks {
            #expect(!c.text.isEmpty)
            #expect(c.sourceID == "doc-1")
        }
    }

    @Test func chunkerRespectsTargetSize() throws {
        let text = String(repeating: "Sentence. ", count: 200)  // ~2000 chars
        var gen = HLCGenerator(nodeID: 1)
        let chunks = try Chunker.chunk(
            text: text,
            sourceID: "doc-2",
            configuration: ChunkerConfiguration(targetChars: 300, overlapChars: 0),
            now: Date(timeIntervalSince1970: 1000),
            hlcGenerator: &gen
        )
        #expect(chunks.count > 1)
        // Allow some slack since chunker respects sentence boundaries.
        for c in chunks {
            #expect(c.text.count < 600, "chunk grossly oversized: \(c.text.count)")
        }
    }

    @Test func chunkerHLCMonotonic() throws {
        let text = String(repeating: "One. Two. Three. ", count: 30)
        var gen = HLCGenerator(nodeID: 1)
        let chunks = try Chunker.chunk(
            text: text,
            sourceID: "doc-3",
            configuration: ChunkerConfiguration(targetChars: 100, overlapChars: 10),
            now: Date(timeIntervalSince1970: 1000),
            hlcGenerator: &gen
        )
        for i in 0..<(chunks.count - 1) {
            #expect(chunks[i].hlc < chunks[i + 1].hlc,
                    "HLCs not monotonic at chunk \(i)")
        }
    }

    /// G6: a caller-owned generator at (Int64.max, Int32.max) has no representable
    /// successor. `Chunker.chunk` throws counterExhausted for that stamp, and the
    /// caller's generator keeps its state.
    @Test func chunkRefusesAtTheTopAndLeavesTheGeneratorUnchanged() throws {
        var generator = HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: Int32.max)
        let before = generator.currentTime()
        #expect(throws: CorpusKitError.counterExhausted) {
            _ = try Chunker.chunk(text: "Bounded time.", sourceID: "top",
                                  now: Date(timeIntervalSince1970: 1000), hlcGenerator: &generator)
        }
        #expect(generator.currentTime() == before)
    }

    /// G6, multi-chunk: the first chunk takes a stamp, the second has no successor. The
    /// refused call commits none of its own stamps, so the caller's generator is left
    /// at its state before the call.
    @Test func refusedChunkCallCommitsNoStampOfItsOwn() throws {
        var generator = HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: 65534)
        let configuration = ChunkerConfiguration(targetChars: 30, overlapChars: 0)
        let text = String(repeating: "Sentence. ", count: 20)
        #expect(Chunker.split(text: text, sourceID: "top", configuration: configuration).count >= 2)
        let before = generator.currentTime()
        #expect(throws: CorpusKitError.counterExhausted) {
            _ = try Chunker.chunk(text: text, sourceID: "top", configuration: configuration,
                                  now: Date(timeIntervalSince1970: 1000), hlcGenerator: &generator)
        }
        #expect(generator.currentTime() == before)
    }
}
