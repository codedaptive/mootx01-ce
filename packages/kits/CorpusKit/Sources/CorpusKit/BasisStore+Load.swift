// ## Read path
//
//   `load` queries all rows for (model_id, model_version) ordered by
//   part_index ascending and concatenates the `basis` columns. Metadata
//   (trained_at, trained_chunk_count) is read from the first part row.

import Foundation
import PersistenceKit

extension BasisStore {

    /// Load the persisted basis for a provider key, or nil if none is stored.
    ///
    /// Queries all part rows in part_index order and concatenates their `basis`
    /// columns. Metadata (trained_at, trained_chunk_count) is taken from the
    /// first part row — all parts carry identical metadata.
    ///
    /// - Parameters:
    ///   - modelID: the provider modelID.
    ///   - modelVersion: the provider modelVersion.
    /// - Returns: the reassembled basis, or nil when no rows exist or returned rows
    ///   lack usable first-part metadata or any basis blob. Storage query errors
    ///   propagate, including a physical timestamp decoding error before row delivery.
    public func load(modelID: String, modelVersion: String) async throws -> PersistedBasis? {
        try await storage.transaction(isolation: .readCommitted) { txn in
            try await self.load(modelID: modelID, modelVersion: modelVersion, from: txn.rowStore)
        }
    }

    /// Read all parts through the caller's handle, including its uncommitted writes.
    func load(
        modelID: String, modelVersion: String, from rowStore: any RowStore
    ) async throws -> PersistedBasis? {
        let rows = try await rowStore.query(
            table: "corpus_provider_basis",
            where: .and([
                .eq(Column(table: "corpus_provider_basis", name: "model_id"), .text(modelID)),
                .eq(Column(table: "corpus_provider_basis", name: "model_version"), .text(modelVersion))
            ]),
            orderBy: [OrderClause(column: Column(table: "corpus_provider_basis", name: "part_index"), direction: .ascending)],
            limit: nil,
            offset: nil
        )
        guard let firstRow = rows.first else { return nil }

        // Read metadata from the first part row (all parts carry the same values).
        guard case let .text(storedModelID) = firstRow["model_id"] ?? .null,
              case let .text(storedModelVersion) = firstRow["model_version"] ?? .null,
              let trainedAt = Self.decodeDate(firstRow["trained_at"]),
              case let .int(chunkCount) = firstRow["trained_chunk_count"] ?? .null else {
            // A row that fails any required field is a data-integrity failure —
            // return nil rather than fabricating a basis.
            return nil
        }

        // Concatenate all part blobs in ascending part_index order.
        var assembled = Data()
        for row in rows {
            guard case let .blob(partData) = row["basis"] ?? .null else {
                // A missing or malformed basis column on any part is a
                // data-integrity failure — the basis would be truncated.
                return nil
            }
            assembled.append(partData)
        }

        return PersistedBasis(
            modelID: storedModelID,
            modelVersion: storedModelVersion,
            basis: assembled,
            trainedAt: trainedAt,
            trainedChunkCount: Int(chunkCount)
        )
    }

    /// Decode the trained_at column to a Date, tolerant of `.timestamp` (the
    /// InMemory backend) and `.text` (the SQLite backend, where a TIMESTAMP
    /// column is physically TEXT ISO8601 and round-trips as a string). The
    /// SQLite backend writes the fractional-second form ("...:SS.sssZ"), so the
    /// fractional-seconds parser is tried first, then the plain whole-second
    /// form. Typed timestamps return directly. Local formatter instances avoid
    /// shared non-Sendable formatter state under Swift 6 strict concurrency.
    private static func decodeDate(_ value: TypedValue?) -> Date? {
        switch value ?? .null {
        case let .timestamp(d):
            return d
        case let .text(s):
            let fractional = ISO8601DateFormatter()
            fractional.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
            if let d = fractional.date(from: s) { return d }
            let plain = ISO8601DateFormatter()
            plain.formatOptions = [.withInternetDateTime]
            return plain.date(from: s)
        default:
            return nil
        }
    }
}
