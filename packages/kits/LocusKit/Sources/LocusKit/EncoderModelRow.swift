import Foundation
import PersistenceKit
import SubstrateTypes

/// One `encoder_models` row (ENCODER_RERANK_CONTRACT §2, §7).
///
/// The registry row IS the encoder contract: everything the factory needs
/// to load the model and everything the spanner needs to cut spans lives
/// here, so the recall stage, the duty and the upgrade read one row and
/// agree. `modelID` is `<model>-w<window_words>`; the span window is part
/// of the identity because a different window is a different index.
public struct EncoderModelRow: Sendable, Equatable, Codable {
    /// `<model>-w<window_words>`, e.g. `minilm-l6-v2-w60`. Primary key.
    public let modelID: String
    /// The weights revision (HF revision short hash or the Apple asset
    /// version string). A weights change is a new version and a re-index.
    public let modelVersion: String
    /// Embedding dimension (384 for all-MiniLM-L6-v2).
    public let dim: Int
    /// Prefix applied to queries before encoding; "" when the card has none.
    public let queryPrefix: String
    /// Prefix applied to documents (spans) before encoding; "" when none.
    public let docPrefix: String
    /// Pooling over token states.
    public let pooling: Pooling
    /// sha256 hex of the vendored vocab file; the factory refuses a model
    /// whose vocab does not hash to this.
    public let tokenizerHash: String
    /// Span window in words.
    public let windowWords: Int
    /// Overlap divisor: 2 = half overlap (step = window / 2).
    public let overlapDivisor: Int
    /// Cap on spans per drawer (32); the spanner widens the step to fit.
    public let maxSpans: Int
    /// The model's maximum sequence length in tokens.
    public let maxSequence: Int
    /// The Int64 bitmap read from and written to the `is_active` column.
    /// Assigned bits: bit 0 = active (`activeFlag`, this row is the
    /// configured model on this device). Every other bit is reserved; bit 63
    /// is never assigned. This list is the ledger block for the column; the
    /// bit-ledger table in LocusKit's AGENTS.md points here.
    public let stateBitmap: Int64

    /// A row whose `stateBitmap` holds `activeFlag` alone when `isActive`.
    public init(modelID: String, modelVersion: String, dim: Int,
                queryPrefix: String, docPrefix: String, pooling: Pooling,
                tokenizerHash: String, windowWords: Int, overlapDivisor: Int,
                maxSpans: Int, maxSequence: Int, isActive: Bool = false) {
        self.init(modelID: modelID, modelVersion: modelVersion, dim: dim,
                  queryPrefix: queryPrefix, docPrefix: docPrefix, pooling: pooling,
                  tokenizerHash: tokenizerHash, windowWords: windowWords,
                  overlapDivisor: overlapDivisor, maxSpans: maxSpans, maxSequence: maxSequence,
                  stateBitmap: isActive ? Self.activeFlag : 0)
    }
}
