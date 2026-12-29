// NodeStore+Read.swift
//
// Node reads: one node by id, the estate root, and a node's active children.

import Foundation
import MootProductIdentity
import OSLog
import EngramLib
import PersistenceKit
import SubstrateML
import SubstrateTypes

extension NodeStore {

    // MARK: - Read

    /// Fetch a node by its UUID.
    public func getNode(id: UUID) async throws -> Node? {
        let rows = try await storage.rowStore.query(
            table: Self.table,
            where: .idEq(Self.col("id"), id),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first else { return nil }
        return try nodeFromRow(row)
    }

    /// The estate root node (depth 0, parent_id IS NULL, active).
    public func rootNode() async throws -> Node? {
        let rows = try await storage.rowStore.query(
            table: Self.table,
            where: .and([
                .isNull(Self.col("parent_id")),
                .eq(Self.col("depth"), .int(0)),
                .eq(Self.col("lifecycle"), .int(0)),
            ]),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first else { return nil }
        return try nodeFromRow(row)
    }

    /// Active children of a node, ordered by lookup_name.
    public func childNodes(parentId: UUID) async throws -> [Node] {
        let rows = try await storage.rowStore.query(
            table: Self.table,
            where: .and([
                .idEq(Self.col("parent_id"), parentId),
                .eq(Self.col("lifecycle"), .int(0)),
            ]),
            orderBy: [OrderClause(column: Self.col("lookup_name"))],
            limit: nil,
            offset: nil
        )
        return try rows.map { try nodeFromRow($0) }
    }
}
