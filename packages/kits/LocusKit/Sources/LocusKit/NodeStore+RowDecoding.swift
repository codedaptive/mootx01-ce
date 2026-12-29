// NodeStore+RowDecoding.swift
//
// Decoding a nodes-table StorageRow into a Node.

import Foundation
import MootProductIdentity
import OSLog
import EngramLib
import PersistenceKit
import SubstrateML
import SubstrateTypes

extension NodeStore {

    // MARK: - Row decoding

    /// Decode a StorageRow into a Node.
    ///
    /// Handles the read-back primitive decode: .text (every backend's
    /// read of a TEXT id column) and .uuid (a row an in-memory store holds
    /// as written) for UUID columns, .hlc and .int for HLC columns,
    /// .timestamp and .text for date columns.
    func nodeFromRow(_ row: StorageRow) throws -> Node {
        let id = try Self.uuid(table: Self.table, column: "id", row["id"])
        let parentId = Self.optUuid(row["parent_id"])
        let depth = Self.int64(row["depth"])
        let lifecycle = Self.int64(row["lifecycle"])
        let createdHlc = try Self.hlcValue(
            table: Self.table, column: "created_hlc", row["created_hlc"])
        let tombstonedHlc = Self.optHlc(row["tombstoned_hlc"])
        let tombstonedAt = Self.optDate(row["tombstoned_at"])
        let createdAt = try Self.date(
            table: Self.table, column: "created_at", row["created_at"])
        let updatedAt = try Self.date(
            table: Self.table, column: "updated_at", row["updated_at"])

        return Node(
            id: id,
            parentId: parentId,
            displayName: Self.string(row["display_name"]),
            lookupName: Self.string(row["lookup_name"]),
            depth: Int(depth),
            lifecycle: Int(lifecycle),
            createdHlc: createdHlc,
            tombstonedHlc: tombstonedHlc,
            tombstonedAt: tombstonedAt,
            merkleRoot: Self.optMerkleRoot(row["merkle_root"]),
            createdAt: createdAt,
            updatedAt: updatedAt,
            ext: Self.optString(row["ext"])
        )
    }
}
