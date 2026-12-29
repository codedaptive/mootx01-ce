// ## Why chunked storage
//
//   SQLite's SQLITE_LIMIT_LENGTH caps a single bound value at ~1 GB. A
//   large-vocabulary (≥122 k term) corpus produces a basis blob that
//   approaches or exceeds this cap. Binding one giant blob to
//   sqlite3_bind_blob therefore fails with SQLITE_TOOBIG, which surfaces
//   as `backendError("bind blob")`. Chunking splits the blob into parts
//   of at most `chunkSizeLimit` bytes before storage and reassembles them
//   on load. Part identity is carried by `part_index` (0-based), which is
//   also the third component of the composite primary key.

import Foundation
import PersistenceKit

extension BasisStore {

    /// Insert or replace the basis for a provider key.
    ///
    /// The blob is split into chunks of at most `chunkByteLimit` bytes. All
    /// existing parts for (modelID, modelVersion) are deleted, then the metadata
    /// row and fresh parts are written, within a single serializable transaction.
    ///
    /// - Parameter row: the basis row to persist.
    public func upsert(_ row: PersistedBasis) async throws {
        let limit = chunkByteLimit
        try await storage.transaction(isolation: .serializable) { txn in
            try await BasisStore.writeBasisInto(txn.rowStore, row: row, chunkByteLimit: limit)
        }
    }

    /// Transaction-scoped variant: write through the CALLER'S row store so the
    /// basis parts and metadata row commit atomically with sibling writes (e.g.
    /// basis and counts committed together). The caller is responsible for
    /// transaction scoping.
    public func upsert(_ row: PersistedBasis, into rowStore: any RowStore) async throws {
        try await BasisStore.writeBasisInto(rowStore, row: row, chunkByteLimit: chunkByteLimit)
    }

    private static func writeBasisInto(
        _ rowStore: any RowStore,
        row: PersistedBasis,
        chunkByteLimit: Int
    ) async throws {
        let keyPredicate = StoragePredicate.and([
            .eq(Column(table: "corpus_provider_basis", name: "model_id"), .text(row.modelID)),
            .eq(Column(table: "corpus_provider_basis", name: "model_version"), .text(row.modelVersion))
        ])

        _ = try await rowStore.delete(table: "corpus_provider_basis", where: keyPredicate)

        let metadata: [String: TypedValue] = [
            "model_id": .text(row.modelID),
            "model_version": .text(row.modelVersion),
            "trained_at": .timestamp(row.trainedAt),
            "trained_chunk_count": .int(Int64(row.trainedChunkCount))
        ]
        _ = try await rowStore.upsert(
            table: "corpus_provider_basis_meta", values: metadata,
            conflictColumns: ["model_id", "model_version"])

        for (index, chunk) in row.basis.chunks(ofSize: chunkByteLimit).enumerated() {
            var part = metadata
            part["part_index"] = .int(Int64(index))
            part["basis"] = .blob(chunk)
            _ = try await rowStore.insert(table: "corpus_provider_basis", values: part)
        }
    }
}
