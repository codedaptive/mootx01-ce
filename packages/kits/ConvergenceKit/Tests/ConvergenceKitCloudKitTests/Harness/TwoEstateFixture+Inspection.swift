// TwoEstateFixture+Inspection.swift
//
// Read-only views of a fixture's estates: outbox counts, _ck_sync_meta rows and
// user-table rows.

import Foundation
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKitCloudKit

extension TwoEstateFixture {

    // MARK: - outbox helpers

    /// Count estate A's next outbox batch (at most 256 entries, excluding parked entries).
    public func outboxCountA() async throws -> Int {
        try await OutboxStore.readBatch(from: storageA).count
    }

    /// Count estate B's next outbox batch (at most 256 entries, excluding parked entries).
    public func outboxCountB() async throws -> Int {
        try await OutboxStore.readBatch(from: storageB).count
    }

    // MARK: - _ck_sync_meta helpers

    /// Read _ck_sync_meta rows for `table` on estate A.
    /// Returns [StorageRow] — the native PersistenceKit row type.
    public func syncMetaA(table: String) async throws -> [StorageRow] {
        try await storageA.rowStore.query(
            table: "_ck_sync_meta",
            where: .eq(Column(table: "_ck_sync_meta", name: "table_name"), .text(table))
        )
    }

    /// Read _ck_sync_meta rows for `table` on estate B.
    public func syncMetaB(table: String) async throws -> [StorageRow] {
        try await storageB.rowStore.query(
            table: "_ck_sync_meta",
            where: .eq(Column(table: "_ck_sync_meta", name: "table_name"), .text(table))
        )
    }

    // MARK: - User-table helpers

    /// Query a specific row from estate A's user table by primary key.
    ///
    /// The id can be stored as `.text` or `.uuid`, so both are tried: `.text` first,
    /// then `.uuid`.
    public func queryA(table: String = "items", id: UUID) async throws -> StorageRow? {
        let textRows = try await storageA.rowStore.query(
            table: table,
            where: .eq(Column(table: table, name: "id"), .text(id.uuidString))
        )
        if !textRows.isEmpty { return textRows.first }
        return try await storageA.rowStore.query(
            table: table,
            where: .eq(Column(table: table, name: "id"), .uuid(id))
        ).first
    }

    /// Query a specific row from estate B's user table by primary key.
    /// See `queryA(table:id:)` for the lookup order.
    public func queryB(table: String = "items", id: UUID) async throws -> StorageRow? {
        let textRows = try await storageB.rowStore.query(
            table: table,
            where: .eq(Column(table: table, name: "id"), .text(id.uuidString))
        )
        if !textRows.isEmpty { return textRows.first }
        return try await storageB.rowStore.query(
            table: table,
            where: .eq(Column(table: table, name: "id"), .uuid(id))
        ).first
    }
}
