// VectorStore+RowDecode.swift
// Decoding vectors rows.

import Foundation
import PersistenceKit

extension VectorStore {

    // MARK: - Row decode helpers

    /// Decode a VectorPayload from a storage row.
    ///
    /// Returns nil when a required column is missing or malformed. A float32
    /// row is malformed when its payload is not exactly `dim` × 4 bytes. An
    /// int8 row (SYNAPSEKIT_SPEC §I-4a) is malformed when its `scale` is NULL
    /// or its byte count differs from `dim`: the ratified policy stores exactly
    /// `dim` bytes and a per-vector scale, and a row without them cannot be
    /// dequantised. Either is skipped like any other undecodable row.
    static func decodePayload(from row: StorageRow) -> VectorPayload? {
        guard case let .int(kindRaw) = row["kind"] ?? .null,
              // Guard the narrowing conversion UInt8(kindRaw): SQLite columns are
              // Int64, so a hand-crafted row can carry any Int64 value. Converting
              // a negative or > 255 value to UInt8 traps in Swift. Reject the row
              // rather than crash.
              kindRaw >= 0, kindRaw <= 255,
              let kind = VectorKind(rawValue: UInt8(kindRaw)),
              case let .int(dim) = row["dim"] ?? .null,
              // Guard the narrowing conversion UInt32(dim): a negative dim from a
              // malformed row traps. Reject rather than crash.
              dim >= 0, dim <= Int64(UInt32.max),
              case let .blob(bytes) = row["payload"] ?? .null else {
            return nil
        }
        let scale: Float?
        switch row["scale"] ?? .null {
        case .float(let d): scale = Float(d)
        default:            scale = nil
        }
        if kind == .float32, bytes.count != Int(dim) * 4 { return nil }
        // Int8 rows carry exactly `dim` bytes and a non-null scale (§I-4a);
        // anything else cannot be dequantised and is skipped like a missing row.
        if kind == .int8, scale == nil || bytes.count != Int(dim) { return nil }
        if kind == .container, dim == 0 || bytes.count != Int(dim) * 4 || scale != nil { return nil }
        return VectorPayload(
            kind: kind,
            dim: UInt32(dim),
            bytes: Array(bytes),
            scale: scale
        )
    }

    /// Decode a StoredVector (binary convenience type) from a storage row.
    ///
    /// Returns nil if the row is malformed or the payload is not binary.
    static func storedVector(from row: StorageRow) -> StoredVector? {
        guard case let .uuid(id) = row["id"] ?? .null,
              case let .text(itemID) = row["item_id"] ?? .null,
              case let .int(vectorIndex) = row["vector_index"] ?? .null,
              vectorIndex >= 0, vectorIndex <= Int64(UInt32.max),
              case let .text(modelID) = row["model_id"] ?? .null,
              case let .text(modelVersion) = row["model_version"] ?? .null,
              case let .timestamp(filedAt) = row["filed_at"] ?? .null else {
            return nil
        }
        guard let payload = decodePayload(from: row),
              let engram = try? payload.asEngram() else {
            return nil
        }
        // Decode generation (v6+). Absent column or NULL decodes to 0 so
        // pre-migration rows (v5 estates) are treated as serving generation 0.
        let generation: Int64
        switch row["generation"] ?? .null {
        case let .int(g): generation = g
        default:          generation = 0
        }
        return StoredVector(
            id: id.uuidString,
            itemID: itemID,
            vectorIndex: UInt32(vectorIndex),
            modelID: modelID,
            modelVersion: modelVersion,
            engram: engram,
            filedAt: filedAt,
            generation: generation
        )
    }
}
