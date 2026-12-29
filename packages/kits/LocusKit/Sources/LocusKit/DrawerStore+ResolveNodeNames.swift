// DrawerStore+ResolveNodeNames.swift
//
// Node-name resolution and the node-row reads behind it.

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
    /// Resolve parentNodeId UUIDs to display names (wing, room) from the
    /// node tree. Higher kits call this to obtain display names after
    /// node-tree integrity removed them from the Drawer struct. Used by all
    /// drawer fetch paths to populate the wing/room names.
    ///
    /// Each id is looked up in every stored spelling (LOCUSKIT_SPEC § ID
    /// binding), and the result is keyed by the spelling the caller supplied:
    /// a drawer Rust filed under a Swift room reads its names back under its
    /// own `parentNodeId`. A parent at depth 3 is a chest and resolves to its
    /// room's names. A string that is not a UUID is looked up as given.
    public func resolveNodeNames(
        parentNodeIds: [String]
    ) async throws -> [String: (wing: String, room: String)] {
        try await resolveNodeNames(parentNodeIds: parentNodeIds, rows: storage.rowStore)
    }

    /// `resolveNodeNames` over a chosen row store: the shared store, or an
    /// open transaction's own rows (`supersedesTunnel` reads inside the
    /// capture transaction, for both single and batch capture).
    func resolveNodeNames(
        parentNodeIds: [String],
        rows: any RowStore
    ) async throws -> [String: (wing: String, room: String)] {
        guard !parentNodeIds.isEmpty else { return [:] }
        let unique = Array(Set(parentNodeIds))
        // Every map below is keyed by `LocusID.key`, so a reference stored in
        // one spelling meets the node row stored in the other.
        let roomRows = try await nodeRows(ids: unique, rows: rows)
        var roomMap: [String: (displayName: String, parentKey: String)] = [:]
        var wingIds = Set<String>()
        // A parent at depth 3 is a chest (ADR-026): its room is one hop up. The
        // chest resolves to its room's names, so every reader keyed by a
        // drawer's parent still gets (wing, room).
        var chestRoomKeys: [String: String] = [:]
        var chestRoomIds = Set<String>()
        for row in roomRows {
            let key = LocusID.key(Self.string(row["id"]))
            let parentId = Self.string(row["parent_id"])
            if Self.int64(row["depth"]) == 3 {
                chestRoomKeys[key] = LocusID.key(parentId)
                chestRoomIds.insert(parentId)
                continue
            }
            roomMap[key] = (Self.string(row["display_name"]), LocusID.key(parentId))
            wingIds.insert(parentId)
        }
        if !chestRoomIds.isEmpty {
            let chestRoomRows = try await nodeRows(ids: Array(chestRoomIds), rows: rows)
            for row in chestRoomRows {
                let parentId = Self.string(row["parent_id"])
                roomMap[LocusID.key(Self.string(row["id"]))] = (Self.string(row["display_name"]), LocusID.key(parentId))
                wingIds.insert(parentId)
            }
        }
        var wingNames: [String: String] = [:]
        if !wingIds.isEmpty {
            let wingRows = try await nodeRows(ids: Array(wingIds), rows: rows)
            for row in wingRows {
                wingNames[LocusID.key(Self.string(row["id"]))] = Self.string(row["display_name"])
            }
        }
        var result: [String: (wing: String, room: String)] = [:]
        for supplied in unique {
            let key = LocusID.key(supplied)
            guard let room = roomMap[chestRoomKeys[key] ?? key] else { continue }
            result[supplied] = (wing: wingNames[room.parentKey] ?? "", room: room.displayName)
        }
        return result
    }

    /// The node rows whose id is any stored spelling of one of `ids`, read
    /// `nodeIdChunk` ids per query. Name resolution can name every room and
    /// wing of a large estate at once, and each UUID id binds two parameters
    /// (both spellings); 450 ids is at most 900 parameters per query, well
    /// under SQLite's bound-parameter limit.
    private func nodeRows(ids: [String], rows: any RowStore) async throws -> [StorageRow] {
        var out: [StorageRow] = []
        var start = 0
        while start < ids.count {
            let end = min(start + Self.nodeIdChunk, ids.count)
            out += try await rows.query(
                table: "nodes", where: .idIn(Column(table: "nodes", name: "id"), Array(ids[start..<end])))
            start = end
        }
        return out
    }

    /// Ids per node-id query in `nodeRows`.
    static let nodeIdChunk = 450
}
