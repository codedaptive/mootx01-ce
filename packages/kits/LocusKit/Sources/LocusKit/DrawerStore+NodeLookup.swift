// DrawerStore+NodeLookup.swift
//
// Node-tree lookups: room and chest node ids.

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
    /// Find the wing node by lookup_name, then return IDs of all active
    /// room nodes (depth=2) under it. Uses NFC + casefold normalization
    /// matching Node.normalizeLookupName.
    func roomNodeIdsInWing(wingName: String) async throws -> [String] {
        let wingLookup = Node.normalizeLookupName(wingName)
        let wingRows = try await storage.rowStore.query(
            table: "nodes",
            where: .and([
                .eq(Column(table: "nodes", name: "lookup_name"), .text(wingLookup)),
                .eq(Column(table: "nodes", name: "depth"), .int(1)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ])
        )
        guard let wingRow = wingRows.first else { return [] }
        // The wing's stored id, matched in either spelling: a room Rust filed
        // under a Swift wing holds the lowercase form (LOCUSKIT_SPEC § ID binding).
        let wingId = Self.string(wingRow["id"])
        let roomRows = try await storage.rowStore.query(
            table: "nodes",
            where: .and([
                .idEq(Column(table: "nodes", name: "parent_id"), wingId),
                .eq(Column(table: "nodes", name: "depth"), .int(2)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ])
        )
        return roomRows.map { Self.string($0["id"]) }
    }

    /// Find a specific room node by wing name + room name. Returns the
    /// room node ID, or nil if the wing/room pair doesn't exist.
    func roomNodeId(wingName: String, roomName: String) async throws -> String? {
        let wingLookup = Node.normalizeLookupName(wingName)
        let wingRows = try await storage.rowStore.query(
            table: "nodes",
            where: .and([
                .eq(Column(table: "nodes", name: "lookup_name"), .text(wingLookup)),
                .eq(Column(table: "nodes", name: "depth"), .int(1)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ])
        )
        guard let wingRow = wingRows.first else { return nil }
        // The wing's stored id, matched in either spelling: a room Rust filed
        // under a Swift wing holds the lowercase form (LOCUSKIT_SPEC § ID binding).
        let wingId = Self.string(wingRow["id"])
        let roomLookup = Node.normalizeLookupName(roomName)
        let roomRows = try await storage.rowStore.query(
            table: "nodes",
            where: .and([
                .idEq(Column(table: "nodes", name: "parent_id"), wingId),
                .eq(Column(table: "nodes", name: "lookup_name"), .text(roomLookup)),
                .eq(Column(table: "nodes", name: "depth"), .int(2)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ])
        )
        return roomRows.first.map { Self.string($0["id"]) }
    }

    /// The active chest nodes (depth 3) under any of `roomNodeIds`, in id
    /// order, in one query per `InList.chunkSize` rooms. A room's subtree is
    /// the room plus these; every room-set read joins drawers on both
    /// (ADR-026, spec § 12).
    func chestNodeIds(roomNodeIds: [String]) async throws -> [String] {
        guard !roomNodeIds.isEmpty else { return [] }
        // Each room id in both stored spellings (LOCUSKIT_SPEC § ID binding),
        // `InList.chunkSize` values per statement.
        let rows = try await storage.rowStore.queryIn(
            table: "nodes",
            column: Column(table: "nodes", name: "parent_id"),
            values: LocusID.spellings(roomNodeIds).map { TypedValue.text($0) },
            extra: .and([
                .eq(Column(table: "nodes", name: "depth"), .int(3)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ]))
        return rows.map { Self.string($0["id"]) }.sorted()
    }

    /// The active chest nodes (depth 3) under a room, in id order. Empty for a
    /// room that has never been re-binned (ADR-026, spec § 12).
    func chestNodeIds(roomNodeId: String) async throws -> [String] {
        let rows = try await storage.rowStore.query(
            table: "nodes",
            where: .and([
                .idEq(Column(table: "nodes", name: "parent_id"), roomNodeId),
                .eq(Column(table: "nodes", name: "depth"), .int(3)),
                .isNull(Column(table: "nodes", name: "tombstoned_hlc"))
            ])
        )
        return rows.map { Self.string($0["id"]) }.sorted()
    }
}
