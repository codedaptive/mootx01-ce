// VectorStore+FetchFloatRecords.swift
// Fetching float records and packing them into an array.

import Foundation
import PersistenceKit

extension VectorStore {

    /// Fetch the float32 rows for ONE modelID and the caller's selected
    /// generation from the `vectors` table, sorted by VectorRecordKey natural
    /// order, so the cross-language scan order matches. Scoping the fetch to
    /// one modelID keeps one model's rows in one resident array and the
    /// FloatBruteForceIndex built from it. A float32 row whose byte count is
    /// not `dim × 4` fails `decodePayload(from:)` and is skipped here; the array
    /// relies on the writers' one-dimension-per-model contract for the rest.
    func _fetchFloatRecords(
        modelID: String, generation: Int64
    ) async throws -> [(key: VectorRecordKey, payload: VectorPayload)] {
        let rows = try await storage.rowStore.query(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "kind"),
                    .int(Int64(VectorKind.float32.rawValue))),
                .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                .eq(Column(table: "vectors", name: "generation"), .int(generation))
            ]),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        // modelID is the same for every row (single-modelID partition fetch).
        // Intern to avoid N identical String heap allocations.
        var internCache: [String: String] = [:]
        func intern(_ s: String) -> String {
            if let existing = internCache[s] { return existing }
            internCache[s] = s
            return s
        }
        var records: [(key: VectorRecordKey, payload: VectorPayload)] = []
        records.reserveCapacity(rows.count)
        for row in rows {
            guard case let .text(itemID) = row["item_id"] ?? .null,
                  case let .int(vectorIndex) = row["vector_index"] ?? .null,
                  vectorIndex >= 0, vectorIndex <= Int64(UInt32.max),
                  case let .text(rawModelID) = row["model_id"] ?? .null,
                  case let .text(rawModelVersion) = row["model_version"] ?? .null,
                  let payload = Self.decodePayload(from: row),
                  payload.kind == .float32 else { continue }
            let key = VectorRecordKey(
                itemID: itemID,
                vectorIndex: UInt32(vectorIndex),
                modelID: intern(rawModelID),
                modelVersion: intern(rawModelVersion)
            )
            records.append((key: key, payload: payload))
        }
        records.sort { $0.key < $1.key }
        return records
    }

    /// Build a float32 ResidentVectorArray from (key, payload) records.
    ///
    /// Returns nil when there are no records (the index stays empty and
    /// every search returns no matches). The stride is taken from the
    /// first record's byte count; all float rows for a given model share
    /// one dimension, so the stride is uniform within a partition.
    static func buildFloatArray(
        from records: [(key: VectorRecordKey, payload: VectorPayload)]
    ) -> ResidentVectorArray? {
        guard let first = records.first else { return nil }
        let stride = UInt32(first.payload.bytes.count)
        var storageBytes = Data()
        storageBytes.reserveCapacity(records.count * Int(stride))
        var keys = [VectorRecordKey]()
        keys.reserveCapacity(records.count)
        for r in records {
            storageBytes.append(contentsOf: r.payload.bytes)
            keys.append(r.key)
        }
        let tombstones = [UInt64](repeating: 0, count: (records.count + 63) / 64)
        let partitions = ResidentVectorArray.buildPartitions(keys: keys)
        return ResidentVectorArray(
            kind: .float32,
            stride: stride,
            count: UInt32(records.count),
            storage: storageBytes,
            keys: keys,
            modelPartitions: partitions,
            tombstones: tombstones
        )
    }
}
