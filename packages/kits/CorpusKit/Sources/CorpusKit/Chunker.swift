// Chunker.swift
//
// Sentence-aware chunking for RAG ingestion. Sentence
// segmentation is delegated to EideticLib.sentences(_:).
// Defaults target 800 chars with 100 chars of overlap
// (see ChunkerConfiguration).

import Foundation
import EideticLib
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated primitives listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// CI catches drift four ways.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

public enum Chunker {

    /// Split text into chunks per the configuration. Each chunk
    /// carries the source identifier, the start offset (character
    /// index), and an HLC tag assigned in order.
    ///
    /// - Parameters:
    ///   - now: The caller's instant, converted to epoch milliseconds and clamped
    ///     at zero; this function never reads the clock.
    ///   - erasureFrontier: The maximum held erasure stamp for the source, used
    ///     only in identity derivation. Nil preserves the three-field chunk name.
    ///   - hlcGenerator: Caller-owned sequence in the packed domain: logical
    ///     counts stay within 0...65,535, and the stamp that would take the
    ///     count past 65,535 carries to (physical + 1, 0) instead.
    ///     Its stamps are not coordinated with the estate chunk sequence: do not
    ///     use it to fill `chunks.hlc` in an estate that a Corpus also writes.
    /// - Throws: `CorpusKitError.counterExhausted` when that carry would need
    ///   physical time past `Int64.max`. The stamps are allocated on a copy that
    ///   replaces `hlcGenerator` only when every chunk got one, so a refusal
    ///   leaves the caller's generator as it was and returns no chunk.
    public static func chunk(
        text: String,
        sourceID: String,
        configuration: ChunkerConfiguration = ChunkerConfiguration(),
        now: Date,
        hlcGenerator: inout HLCGenerator,
        erasureFrontier: HLC? = nil
    ) throws -> [Chunk] {
        let chunks = split(text: text, sourceID: sourceID, configuration: configuration,
                           erasureFrontier: erasureFrontier)
        let millis = max(0, EpochMillis.from(now))
        var next = hlcGenerator
        let stamps = try chunks.map { _ in try sendPackedHLC(&next, now: millis) }
        hlcGenerator = next
        return stamp(chunks, with: stamps)
    }

    /// Pure split with placeholder HLCs. Chunk IDs are content-addressed and
    /// independent of the stamps, as is tokenization, which is why the split
    /// can run outside the clock lock: import workers prepare chunks without
    /// taking it.
    static func split(text: String, sourceID: String,
                      configuration: ChunkerConfiguration = ChunkerConfiguration(),
                      erasureFrontier: HLC? = nil) -> [Chunk] {
        let segments = configuration.respectSentences
            ? EideticLib.sentences(text)
            : [text[text.startIndex..<text.endIndex]]
        var chunks: [Chunk] = []
        var buffer = ""
        var bufferStart = 0
        var currentOffset = 0

        func flush() {
            guard !buffer.isEmpty else { return }
            let hlc = HLC(physicalTime: 0, logicalCount: 0, nodeID: 1)
            chunks.append(Chunk(
                sourceID: sourceID,
                startOffset: bufferStart,
                length: buffer.count,
                text: buffer,
                hlc: hlc,
                erasureFrontier: erasureFrontier
            ))
            // Begin next buffer at (current end) minus overlap.
            let overlap = min(configuration.overlapChars, buffer.count)
            let nextStart = bufferStart + buffer.count - overlap
            if overlap > 0 {
                let dropCount = buffer.count - overlap
                let idx = buffer.index(buffer.startIndex, offsetBy: dropCount)
                buffer = String(buffer[idx...])
            } else {
                buffer = ""
            }
            bufferStart = nextStart
        }

        for segment in segments {
            let segmentText = String(segment)
            let segmentLen = segmentText.count
            if buffer.isEmpty {
                bufferStart = currentOffset
            }
            if buffer.count + segmentLen <= configuration.targetChars || buffer.isEmpty {
                buffer.append(segmentText)
            } else {
                flush()
                if buffer.isEmpty { bufferStart = currentOffset }
                buffer.append(segmentText)
            }
            currentOffset += segmentLen
            if buffer.count >= configuration.targetChars {
                flush()
            }
        }
        if !buffer.isEmpty {
            let hlc = HLC(physicalTime: 0, logicalCount: 0, nodeID: 1)
            chunks.append(Chunk(
                sourceID: sourceID,
                startOffset: bufferStart,
                length: buffer.count,
                text: buffer,
                hlc: hlc,
                erasureFrontier: erasureFrontier
            ))
        }
        return chunks
    }

    /// Attach already-allocated stamps outside the clock's leaf lock.
    static func stamp(_ chunks: [Chunk], with stamps: [HLC]) -> [Chunk] {
        precondition(chunks.count == stamps.count)
        return zip(chunks, stamps).map { chunk, hlc in
            Chunk(id: chunk.id, sourceID: chunk.sourceID, startOffset: chunk.startOffset,
                  length: chunk.length, text: chunk.text, hlc: hlc, metadata: chunk.metadata)
        }
    }
}
