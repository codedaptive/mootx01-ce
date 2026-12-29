import Foundation

/// One checkpoint row.
public struct CorpusIndexState: Sendable, Equatable {
    public let contentID: CorpusContentID
    /// The content revision the derived rows currently reflect.
    public let revision: Int64
    /// The content digest the derived rows currently reflect.
    public let digest: String
    /// The engine/index layout version the rows were produced under.
    public let indexVersion: Int64
    /// The last applied source cursor, when the write came from draining a
    /// change feed; nil for direct (non-feed) indexing.
    public let appliedCursor: String?
    public let updatedAt: Date
    /// Per-row state cache bitmap (see CorpusIndexStateOperational.swift).
    /// Default 0 — no lifecycle bits, no coverage, no generation.
    /// The engine is responsible for setting all bits; the store only
    /// persists and retrieves the value the engine supplies.
    public let operationalBitmap: Int64

    public init(
        contentID: CorpusContentID, revision: Int64, digest: String,
        indexVersion: Int64, appliedCursor: String?, updatedAt: Date,
        operationalBitmap: Int64 = 0
    ) {
        self.contentID = contentID
        self.revision = revision
        self.digest = digest
        self.indexVersion = indexVersion
        self.appliedCursor = appliedCursor
        self.updatedAt = updatedAt
        self.operationalBitmap = operationalBitmap
    }
}
