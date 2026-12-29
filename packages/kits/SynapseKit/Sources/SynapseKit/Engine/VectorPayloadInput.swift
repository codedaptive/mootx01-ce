import Foundation

/// One row of input for the bulk `VectorStore.addPayloads(_:)` path.
///
/// Bundles a `VectorPayload` with the index metadata (item id, vector
/// index, model id/version, filed-at) that a single `addPayload` call
/// would otherwise take as separate arguments. The import/migration path
/// builds an array of these and submits them in one batch so the resident
/// array, sidecar, and indexes are updated once for the whole batch rather
/// than once per row.
///
/// Thread-safety: value type, fully Sendable.
public struct VectorPayloadInput: Sendable, Equatable {
    /// The owning item (drawer/chunk) id. Joins to `vectors.item_id`.
    public let itemID: String
    /// Multi-vector index: 0 for single-vector models, token position for
    /// late-interaction models.
    public let vectorIndex: UInt32
    /// The typed vector payload (binary, float32, or int8).
    public let payload: VectorPayload
    /// The embedding model id.
    public let modelID: String
    /// The embedding model version.
    public let modelVersion: String
    /// Wall-clock filing time (determinism discipline: passed in, never
    /// read from `Date()` inside the engine).
    public let filedAt: Date

    public init(
        itemID: String,
        vectorIndex: UInt32,
        payload: VectorPayload,
        modelID: String,
        modelVersion: String,
        filedAt: Date
    ) {
        self.itemID = itemID
        self.vectorIndex = vectorIndex
        self.payload = payload
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.filedAt = filedAt
    }
}
