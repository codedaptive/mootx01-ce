// DrawerStore+ActiveEndpoint.swift
//
// Whether a proposal endpoint is an active drawer, and the node-row tests.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Resolve a drawer's room → wing → estate-root path from the same
    /// transaction that validates and files a contradiction proposal.  A stale
    /// or malformed topology must not be converted into caller-supplied edge
    /// coordinates.
    static func activeEndpoint(
        for drawer: Drawer,
        in transaction: any StorageTransaction
    ) async throws -> (wing: String, room: String)? {
        guard let parentID = UUID(uuidString: drawer.parentNodeId) else { return nil }
        let parentRows = try await transaction.rowStore.query(
            table: "nodes",
            where: .idEq(Column(table: "nodes", name: "id"), parentID),
            orderBy: [], limit: 1, offset: nil, columns: nil)
        guard let parent = parentRows.first else { return nil }
        // The parent is the room, or an active chest under it (ADR-026,
        // spec § 12); the endpoint is always the room.
        let room: StorageRow
        if activeNode(parent, depth: Int64(NodeStore.chestDepth)) {
            guard let roomID = nodeUUID(parent["parent_id"]) else { return nil }
            let roomRows = try await transaction.rowStore.query(
                table: "nodes",
                where: .idEq(Column(table: "nodes", name: "id"), roomID),
                orderBy: [], limit: 1, offset: nil, columns: nil)
            guard let r = roomRows.first else { return nil }
            room = r
        } else {
            room = parent
        }
        guard activeNode(room, depth: 2),
              let wingID = nodeUUID(room["parent_id"]),
              !Self.string(room["display_name"]).isEmpty else {
            return nil
        }

        let wingRows = try await transaction.rowStore.query(
            table: "nodes",
            where: .idEq(Column(table: "nodes", name: "id"), wingID),
            orderBy: [], limit: 1, offset: nil, columns: nil)
        guard let wing = wingRows.first,
              activeNode(wing, depth: 1),
              let rootID = nodeUUID(wing["parent_id"]),
              !Self.string(wing["display_name"]).isEmpty else {
            return nil
        }

        let rootRows = try await transaction.rowStore.query(
            table: "nodes",
            where: .idEq(Column(table: "nodes", name: "id"), rootID),
            orderBy: [], limit: 1, offset: nil, columns: nil)
        guard let root = rootRows.first,
              activeNode(root, depth: 0),
              nodeValueIsNull(root["parent_id"]) else {
            return nil
        }
        return (wing: Self.string(wing["display_name"]), room: Self.string(room["display_name"]))
    }

    private static func activeNode(_ row: StorageRow, depth: Int64) -> Bool {
        guard case .some(.int(let storedDepth)) = row["depth"],
              case .some(.int(let lifecycle)) = row["lifecycle"],
              storedDepth == depth, lifecycle == 0,
              nodeValueIsNull(row["tombstoned_hlc"]),
              nodeValueIsNull(row["tombstoned_at"]) else {
            return false
        }
        return true
    }

    private static func nodeUUID(_ value: TypedValue?) -> UUID? {
        switch value {
        case .uuid(let id): return id
        case .text(let id): return UUID(uuidString: id)
        default: return nil
        }
    }

    private static func nodeValueIsNull(_ value: TypedValue?) -> Bool {
        switch value {
        case .none, .some(.null): return true
        default: return false
        }
    }
}
