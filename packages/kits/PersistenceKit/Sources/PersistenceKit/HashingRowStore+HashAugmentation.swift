// HashingRowStore+HashAugmentation.swift
//
// HashingRowStore helpers: compute a row's content hash, merge it into the
// values, and emit the dirty-chain event.

import Foundation
import MootProductIdentity
import OSLog
import SubstrateTypes

private let hashLogger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKit.HashingRowStore")

extension HashingRowStore {
    // MARK: - Internal

    /// Pre-write result: augmented values and optional hash for event emission.
    struct AugmentResult {
        let values: [String: TypedValue]
        let hashResult: HashResult?
    }

    /// Hash computation result carried from augment to emit.
    struct HashResult {
        let contentHash: ContentHash
        let parentChain: (parentNodeId: UUID, grandparentNodeId: UUID)
    }

    /// Computes a content hash for a hashable table row where the row key is
    /// already known (from a predicate or conflict-column lookup). Used by
    /// `update` and `upsert` on the update path, where `mergedValues` is the
    /// full committed row state after applying SET / incoming values.
    ///
    /// Unlike `augmentWithHash`, this variant does not extract the row key from
    /// the values dict — the caller supplies it directly, allowing correct hash
    /// computation even when the incoming values dict omits the "id" column
    /// (e.g. a partial SET dict in an UPDATE statement).
    func augmentWithHashForKnownKey(
        table: String,
        rowKey: RowKey,
        mergedValues: [String: TypedValue]
    ) -> AugmentResult {
        guard config.hashableTables.contains(table) else {
            return AugmentResult(values: mergedValues, hashResult: nil)
        }
        // Strip the existing `content_hash` from the input before computing the
        // new hash. The INSERT path (`augmentWithHash`) calls hashProvider with
        // values that do NOT yet include `content_hash` (it is added afterwards).
        // Stripping here ensures the hash function always receives the same
        // column set — the row's data columns — regardless of whether this is an
        // insert or an update/upsert. Without this strip, the UPDATE path would
        // hash the old `content_hash` column value along with the data columns,
        // producing a result that diverges from what the INSERT path would
        // compute for identical data.
        var hashInput = mergedValues
        hashInput.removeValue(forKey: "content_hash")
        let contentHash = config.hashProvider(table, rowKey, hashInput)
        var augmented = mergedValues
        augmented["content_hash"] = .blob(Data(contentHash.bytes))
        guard let chain = config.parentChainProvider(table, rowKey) else {
            hashLogger.debug("Hash-on-write: no parent chain for \(table)/\(rowKey)")
            return AugmentResult(values: augmented, hashResult: nil)
        }
        return AugmentResult(
            values: augmented,
            hashResult: HashResult(contentHash: contentHash, parentChain: chain)
        )
    }

    /// Computes the content hash for hashable tables and merges the
    /// `content_hash` column into the values dict. Non-hashable tables
    /// return the original values unchanged.
    func augmentWithHash(
        table: String,
        values: [String: TypedValue]
    ) -> AugmentResult {
        guard config.hashableTables.contains(table) else {
            return AugmentResult(values: values, hashResult: nil)
        }

        // Extract the row key from the values dict — the "id" column
        // by convention, which is always a UUID primary key.
        let rowKey: RowKey
        if let idValue = values["id"], case .uuid(let uuid) = idValue {
            rowKey = uuid
        } else {
            hashLogger.warning("Hash-on-write: hashable table \(table) row missing UUID 'id' column")
            return AugmentResult(values: values, hashResult: nil)
        }

        let contentHash = config.hashProvider(table, rowKey, values)

        // Merge the content_hash column into the row values.
        var augmented = values
        augmented["content_hash"] = .blob(Data(contentHash.bytes))

        guard let chain = config.parentChainProvider(table, rowKey) else {
            hashLogger.debug("Hash-on-write: no parent chain for \(table)/\(rowKey)")
            return AugmentResult(
                values: augmented,
                hashResult: nil
            )
        }

        return AugmentResult(
            values: augmented,
            hashResult: HashResult(contentHash: contentHash, parentChain: chain)
        )
    }

    /// Emits a dirty-chain event to registered observers.
    func emitDirtyChain(
        table: String,
        rowKey: RowKey,
        hashResult: HashResult
    ) async {
        let event = DirtyChainEvent(
            changedRowId: rowKey,
            parentNodeId: hashResult.parentChain.parentNodeId,
            grandparentNodeId: hashResult.parentChain.grandparentNodeId,
            contentHash: hashResult.contentHash,
            table: table
        )
        await observerRegistry?(event)
    }

    /// Extracts a single UUID row key from an equality predicate.
    /// Returns nil for compound/range predicates (batch updates skip
    /// the hash-on-write hook).
    func extractSingleRowKey(from predicate: StoragePredicate) -> RowKey? {
        if case .eq(_, let value) = predicate,
           case .uuid(let uuid) = value {
            return uuid
        }
        return nil
    }
}
