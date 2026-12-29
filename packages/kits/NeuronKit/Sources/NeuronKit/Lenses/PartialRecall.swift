import Foundation
import SubstrateML
import SubstrateTypes

// Partial-cue recall — per-block fingerprint matching (Lens 7,
// Associative): the NeuronKit reasoning surface over SubstrateML's
// `PartialStateRecall`. The 256-bit drawer fingerprint is FOUR independent
// 64-bit similarity blocks (GENIUSLOCUS_ENGINEERING_COOKBOOK §3.1): block 0
// Bitmap-LSH over the adjective, operational and provenance bitmaps (§3.2),
// block 1 Lattice-LSH over the UDC prefix and Q-ID (§3.3), block 2 lineage
// and temporal (§3.4), block 3 channel and source (§3.5). Querying one block
// instead of the whole fingerprint gives "memories whose bitmaps FEEL like
// this" vs "memories ABOUT this concept" vs "memories FROM this period" —
// three different recalls from one cue. The match/differ split scores
// "similar in X, different in Y": the score is the product of match
// similarity and differ distance (GENIUSLOCUS_ENGINEERING_COOKBOOK §8.8),
// as built in SUBSTRATEML_SPEC §5.12.
// Surfaces the gated block-Hamming math; owns no math (I-17). Pure and
// total (I-18, B-8). CognitionKit sequences it (compute the
// fingerprints, pick blocks).

/// One of the four 64-bit fingerprint families (layout in
/// GENIUSLOCUS_ENGINEERING_COOKBOOK §3.1). The raw value is the block index.
public enum FingerprintBlock: Int, Sendable, Equatable, Codable, CaseIterable {
    /// Block 0: Bitmap-LSH, SimHash over the 192-bit adjective, operational and
    /// provenance bitmap triple (§3.2). The code names this block `structure`.
    case structure = 0
    /// Block 1: Lattice-LSH, SimHash over the UDC code prefix, Q-ID hash and
    /// Q-ID subclass closure (§3.3).
    case concept = 1
    /// Block 2: lineage and temporal, SimHash over the lineage-UUID hash,
    /// capture-week bucket, defer-pattern hash, completion bucket and
    /// behavioral-recency vector (§3.4).
    case temporal = 2
    /// Block 3: channel and source, SimHash over the provenance channel,
    /// source type, capture channel, sensitivity, estate-UUID hash and
    /// stream-source bitset (§3.5).
    case channel = 3
}

/// One partial-cue match: the row and its match/differ score.
public struct PartialMatch: Sendable, Equatable, Codable {
    public let rowID: UUID
    public let score: Double
    public init(rowID: UUID, score: Double) {
        self.rowID = rowID
        self.score = score
    }
}

extension NeuronKit {
    /// Top-`k` rows by partial-match score: high similarity to `anchor`
    /// over `matchBlocks` AND high difference over `differBlocks`
    /// ("feels like X in these facets, but unlike it in those"). Thin
    /// surface over SubstrateML's `PartialStateRecall.topK`. The caller
    /// excludes the anchor row if present.
    public static func partialRecall(
        anchor: Fingerprint256,
        rows: [(rowID: UUID, fingerprint: Fingerprint256)],
        matchBlocks: Set<FingerprintBlock>,
        differBlocks: Set<FingerprintBlock>,
        k: Int
    ) -> [PartialMatch] {
        let ranked = PartialStateRecall.topK(
            anchor: anchor,
            rows: rows.map { (rowId: $0.rowID, fingerprint: $0.fingerprint) },
            matchBlocks: Set(matchBlocks.map(\.rawValue)),
            differBlocks: Set(differBlocks.map(\.rawValue)),
            k: k)
        return ranked.map { PartialMatch(rowID: $0.rowId, score: $0.score) }
    }
}
