import Foundation

/// A record of one row returned by a recall operation.
///
/// RecallTraceItem is the persisted `recall_trace` row (NEURONKIT_SPEC
/// § 12.2): when a recall returns a drawer, the substrate records a trace
/// row, and the reward source reads its `used` flag (NEURONKIT_SPEC § 9
/// C-15) to tell rows the user acted on (used=true) from rows returned but
/// ignored (used=false). Bradley-Terry (cookbook §8.12) consumes this
/// distinction when computing tournament weights.
///
/// The `used` flag is carried as bit 0 of `operationalBitmap` so no
/// Bool stored property appears on the struct (schema invariant per
/// CLAUDE.md). The accessor computed property follows the canonical
/// bitmap-patterns pattern.
///
/// ## Bitmap reservation for RecallTraceItem.operationalBitmap
///
///   bit 0   used          ASSIGNED — true when the recalled row was
///                         marked used by `markRecallTraceUsed(id:now:)` or
///                         `markRecallTracesUsed(target:since:now:)`.
///   bits 1–63  FREE (63 bits headroom).
public struct RecallTraceItem: Equatable, Hashable, Codable, Sendable {

    // MARK: - Bitmap constants

    /// Bit 0 of operationalBitmap: the row was marked used; the reward source
    /// reads it (NEURONKIT_SPEC § 9 C-15: used → 1.0, unused → 0.0).
    public static let flagUsed: Int64 = 1 << 0   // bit 0

    // MARK: - Fields

    /// Stable identifier for this trace row. Defaults to a fresh UUID
    /// string, matching the DiaryEntry pattern.
    public let id: String

    /// The recalled drawer's identifier. This is the row the recall
    /// returned; the reward path looks up this id when it fires.
    public let target: String

    /// When the recall that produced this row was executed. TEXT ISO8601
    /// in SQLite (fleet date-storage rule).
    public let recalledAt: Date

    /// Similarity score assigned by the recall, if available. `nil`
    /// means the recall did not produce a score for this row (e.g.
    /// ordered-by-capture-time queries). Stored as REAL when non-nil.
    public let score: Double?

    /// Operational bitmap. Bit 0 = used. Bits 1–63 reserved.
    /// Defaults to 0 (unused).
    public let operationalBitmap: Int64

    // MARK: - Lane attribution
    //
    // The three columns that make trace rows attributable to the recall
    // machinery that produced them. All nullable TEXT: rows written before
    // the columns existed, and rows written by callers below the
    // RecallDirector (the plain LocusKit recall verb has no door identity),
    // carry NULL. No query text is ever stored (privacy ruling).

    /// Door identity — the tool or recipe that issued the recall
    /// (e.g. "memory_search", "recall_precise", "recall_temporal").
    /// `nil` when the writer has no door identity (rows that predate the
    /// columns, plain locus-verb traces).
    public let door: String?

    /// Composition identity — the lane composition active at trace time
    /// (e.g. "unionBest/matrixAware", a shaped preset name). `nil` when
    /// unknown.
    public let composition: String?

    /// Per-lane rank of `target` at trace time, packed as a JSON object
    /// in fixed lane order, e.g. `{"locus":3,"bm25":1,"hamming":7,"dense":2}`.
    /// 1-based rank within each lane's candidate list; an absent key means
    /// that lane did not surface the target. Built by
    /// `RecallTraceItem.packLaneRanks` so both ports emit byte-identical
    /// strings. `nil` when the writer had no lane candidate lists.
    public let laneRanks: String?

    // MARK: - Computed Bool accessor (bitmap-backed, never stored)

    /// True when this trace row has been marked used (bit 0 set).
    /// Backed by bit 0 of operationalBitmap; there is no stored Bool
    /// property on this struct.
    public var used: Bool {
        operationalBitmap & RecallTraceItem.flagUsed != 0
    }

    // MARK: - Initializer

    /// Designated initializer. The three attribution fields default to
    /// `nil`, so callers that omit them compile unchanged; the RecallDirector
    /// is the writer that fills them.
    public init(
        id: String = UUID().uuidString,
        target: String,
        recalledAt: Date,
        score: Double? = nil,
        operationalBitmap: Int64 = 0,
        door: String? = nil,
        composition: String? = nil,
        laneRanks: String? = nil
    ) {
        self.id = id
        self.target = target
        self.recalledAt = recalledAt
        self.score = score
        self.operationalBitmap = operationalBitmap
        self.door = door
        self.composition = composition
        self.laneRanks = laneRanks
    }

    // MARK: - Lane-rank packing

    /// The fixed lane-key emission order for `laneRanks`. Packing iterates
    /// this order (skipping absent lanes) so the JSON string is
    /// deterministic and byte-identical across ports. Order is the
    /// union-pipeline lane order: locus scan, BM25 lexical, binary Hamming,
    /// dense float.
    public static let laneRankOrder = ["locus", "bm25", "hamming", "dense"]

    /// Pack per-lane 1-based ranks into the canonical `laneRanks` JSON
    /// string. Keys are emitted in `laneRankOrder`; lanes absent from
    /// `ranks` are skipped; an empty map returns `nil` (no column value).
    ///
    /// Built by hand rather than JSONEncoder because the column is a
    /// cross-port conformance surface: both ports must emit byte-identical
    /// strings for the same ranks, and JSONEncoder's key order is not
    /// contractual. Keys are drawn from `laneRankOrder` only, so no
    /// escaping is required.
    public static func packLaneRanks(_ ranks: [String: Int]) -> String? {
        var parts: [String] = []
        for lane in laneRankOrder {
            if let rank = ranks[lane] {
                parts.append("\"\(lane)\":\(rank)")
            }
        }
        guard !parts.isEmpty else { return nil }
        return "{" + parts.joined(separator: ",") + "}"
    }
}
