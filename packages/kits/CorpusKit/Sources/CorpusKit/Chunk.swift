// Chunk.swift
//
// A unit of text retrievable from a RAG bundle. One Chunk maps
// to one BundleRow in storage; VectorStore entries use
// chunk.id.uuidString as itemID and include modelID. More than
// one vector row per chunk is possible via vectorIndex (binary
// lane 0 plus optional float lane 1).
//
// The chunk identifier is content-addressed: it is a deterministic
// RFC 4122 v5 UUID derived from (sourceID, startOffset, text), plus the
// held erasure frontier when present. Identical inputs within an incarnation
// produce identical ids; a deliberate re-add after an erasure has a new key.
// The derivation is identical on every platform and in every port.

import Foundation
import Crypto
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

public struct Chunk: Sendable, Equatable, Codable {
    /// Deterministic v5 key over source, offset, text and the optional held
    /// erasure frontier. `Chunk.deriveID` computes it directly; the
    /// content-addressed initializer assigns it.
    public let id: UUID

    /// Identifier of the source document this chunk belongs to.
    /// Free-form string; callers typically use a file path, a
    /// drawer ID, a URL, or any other stable handle.
    public let sourceID: String

    /// Character offset of this chunk in the source.
    public let startOffset: Int

    /// Character length of this chunk's text.
    public let length: Int

    /// Verbatim chunk text. Stored as is; the kit does not
    /// normalize or lowercase.
    public let text: String

    /// HLC for ordering across replicas. Caller-supplied and
    /// immutable; BundleStore.insert stores chunk.hlc as-is and
    /// does not fill or replace it.
    public let hlc: HLC

    /// Free-form per-chunk metadata. Encoded as JSON in storage.
    public let metadata: [String: String]

    /// Content-addressed initializer. The id is derived from
    /// (sourceID, startOffset, text, optional erasure frontier). Identical
    /// inputs within an incarnation yield an identical id; nil preserves the
    /// three-field identity. The chunker uses this for normal ingestion.
    public init(
        sourceID: String,
        startOffset: Int,
        length: Int,
        text: String,
        hlc: HLC,
        metadata: [String: String] = [:],
        erasureFrontier: HLC? = nil
    ) {
        self.id = Self.deriveID(
            sourceID: sourceID, startOffset: startOffset, text: text, erasureFrontier: erasureFrontier)
        self.sourceID = sourceID
        self.startOffset = startOffset
        self.length = length
        self.text = text
        self.hlc = hlc
        self.metadata = metadata
    }

    /// Explicit-id initializer. Used when reconstructing a chunk
    /// whose id is already known (decoding a stored row, or a test
    /// that needs a specific id). Normal ingestion uses the
    /// content-addressed initializer above instead.
    public init(
        id: UUID,
        sourceID: String,
        startOffset: Int,
        length: Int,
        text: String,
        hlc: HLC,
        metadata: [String: String] = [:]
    ) {
        self.id = id
        self.sourceID = sourceID
        self.startOffset = startOffset
        self.length = length
        self.text = text
        self.hlc = hlc
        self.metadata = metadata
    }

    // MARK: - Content-addressed id

    /// Fixed namespace for CorpusKit chunk ids, as raw bytes. This value
    /// MUST NOT change: changing it re-keys every chunk fleet-wide and
    /// breaks the join to existing vectors and the idempotency of
    /// existing stores. It is the UUID d6f3a1b2-7c84-4e5f-9a0b-1c2d3e4f5061.
    private static let namespaceBytes: [UInt8] = [
        0xd6, 0xf3, 0xa1, 0xb2, 0x7c, 0x84, 0x4e, 0x5f,
        0x9a, 0x0b, 0x1c, 0x2d, 0x3e, 0x4f, 0x50, 0x61
    ]

    /// Wire-format field separator for the content-address name. Source ids and
    /// text are appended verbatim; this derivation does not escape or reject U+001F.
    private static let fieldSeparator = "\u{1F}"

    /// Derive the RFC 4122 v5 chunk UUID. Without a held erasure frontier the
    /// name is exactly `sourceID + US + startOffset + US + text`. A held frontier
    /// appends `US + erasure:physical.logical.node` in base-10 ASCII, so a deliberate
    /// re-add has a new key without overwriting a scrubbed incarnation.
    public static func deriveID(
        sourceID: String,
        startOffset: Int,
        text: String,
        erasureFrontier: HLC? = nil
    ) -> UUID {
        var name = "\(sourceID)\(fieldSeparator)\(startOffset)\(fieldSeparator)\(text)"
        if let frontier = erasureFrontier {
            name += "\(fieldSeparator)erasure:\(frontier.physicalTime).\(frontier.logicalCount).\(frontier.nodeID)"
        }
        var input = Data(namespaceBytes)
        input.append(contentsOf: Array(name.utf8))
        var b = Array(Insecure.SHA1.hash(data: input))   // 20 bytes
        b[6] = (b[6] & 0x0F) | 0x50                       // version 5
        b[8] = (b[8] & 0x3F) | 0x80                       // RFC 4122 variant
        return UUID(uuid: (
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
            b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
        ))
    }
}
