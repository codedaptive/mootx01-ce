// VectorRecordKey.swift
//
// The multi-vector key: uniquely identifies one stored vector within
// the `vectors` table.
//
// The key allows N vectors per item, enabling ColBERT token vectors where
// each token is a separate row. Single-vector items use vector_index=0;
// ColBERT items use 0..N-1.
//
// The key carries item_id, vector_index, model_id and model_version. The
// `vectors` table's UNIQUE constraint is (item_id, vector_index, model_id,
// generation): model_version is not part of it, and generation is not part
// of the key.
//
// Additive-only rule: a new field on this type requires a spec update;
// no index adds fields locally.

import Foundation

/// Uniquely identifies one stored vector record in the engine.
///
/// Each item may hold several vectors (ColBERT token vectors), so the key
/// is a four-field tuple: item, vector index, model and model version. The
/// model_version is carried alongside model_id per spec I-4: vectors
/// produced by different weight versions are not comparable.
///
/// Ordering: lexicographic on (item_id, vector_index, model_id,
/// model_version). This total order is used by the ResidentVectorArray
/// partition index and as the FINAL backstop of the search tie-break
/// (SPEC B-6: distance, then vecHash content hash, then this key —
/// item UUIDs are per-provisioning, so the key alone is never the first
/// tie discriminator).
///
/// Thread-safety: value type, fully Sendable.
public struct VectorRecordKey: Sendable, Equatable, Hashable, Comparable {

    // MARK: - Stored fields

    /// The owning item identifier.
    ///
    /// For LocusKit drawers this is the drawer UUID string. For
    /// CorpusKit chunks this is the chunk UUID string.
    public let itemID: String

    /// Position of this vector within the item's vector sequence.
    ///
    /// - 0: single-vector items (the common case).
    /// - 0…N-1: ColBERT token vectors. Each token gets its own row
    ///   with the same item_id but a unique vector_index.
    public let vectorIndex: UInt32

    /// Stable identifier of the embedding model that produced this
    /// vector (spec I-4: one model per vector).
    public let modelID: String

    /// Weights version of modelID. Cross-version comparisons are
    /// forbidden; vectors are indexed and retrieved within a fixed
    /// (modelID, modelVersion) pair.
    public let modelVersion: String

    // MARK: - Initialisers

    /// Designated initialiser.
    public init(itemID: String,
                vectorIndex: UInt32,
                modelID: String,
                modelVersion: String) {
        self.itemID = itemID
        self.vectorIndex = vectorIndex
        self.modelID = modelID
        self.modelVersion = modelVersion
    }

    /// Convenience: single-vector item (vectorIndex=0).
    public init(itemID: String, modelID: String, modelVersion: String) {
        self.init(itemID: itemID, vectorIndex: 0,
                  modelID: modelID, modelVersion: modelVersion)
    }

    // MARK: - Comparable

    /// Lexicographic order: (itemID, vectorIndex, modelID, modelVersion).
    ///
    /// This order drives the partition index in ResidentVectorArray and
    /// produces the canonical enumeration order for conformance tests.
    public static func < (lhs: VectorRecordKey, rhs: VectorRecordKey) -> Bool {
        if lhs.itemID != rhs.itemID { return lhs.itemID < rhs.itemID }
        if lhs.vectorIndex != rhs.vectorIndex { return lhs.vectorIndex < rhs.vectorIndex }
        if lhs.modelID != rhs.modelID { return lhs.modelID < rhs.modelID }
        return lhs.modelVersion < rhs.modelVersion
    }
}
