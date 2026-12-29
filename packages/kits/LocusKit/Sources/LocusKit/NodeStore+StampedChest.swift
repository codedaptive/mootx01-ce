// NodeStore+StampedChest.swift
//
// Chest creation with a creation stamp the caller drew beforehand, so a
// caller that writes several chests can draw every stamp it needs before
// its first write (rebinRoom, R-295).

import Foundation
import PersistenceKit
import SubstrateTypes

extension NodeStore {

    /// The chest named `name` under `roomId`, created with `createdHlc` as
    /// its creation stamp if absent; the semantics are those of
    /// `createChest(roomId:name:now:)`. The room check and the existing or
    /// tombstoned lookup run before the insert. An active chest is returned
    /// as it is and a tombstoned one is revived; neither uses `createdHlc`.
    func createChest(roomId: UUID, name: String, now: Date, createdHlc: HLC) async throws -> Node {
        guard let room = try await getNode(id: roomId), room.depth == 2 else {
            throw LocusKitError.invalidContent(
                "NodeStore: chest parent \(roomId) is not a room (spec § 12)")
        }
        let id = Self.chestId(roomId: roomId, name: name)
        if let existing = try await getNode(id: id) {
            if existing.isActive { return existing }
            _ = try await storage.rowStore.update(
                table: Self.table,
                values: [
                    "lifecycle": .int(0),
                    "tombstoned_hlc": .null,
                    "tombstoned_at": .null,
                    "updated_at": .timestamp(now),
                ],
                where: .idEq(Self.col("id"), id)
            )
            guard let revived = try await getNode(id: id) else {
                throw LocusKitError.databaseUnavailable("NodeStore: chest \(id) vanished after revival")
            }
            return revived
        }
        _ = try await storage.rowStore.insert(
            table: Self.table,
            values: [
                "id": .idText(id),
                "parent_id": .idText(roomId),
                "display_name": .text(name),
                "lookup_name": .text(Node.normalizeLookupName(name)),
                "depth": .int(Int64(Self.chestDepth)),
                "lifecycle": .int(0),
                "created_hlc": .hlc(createdHlc),
                "created_at": .timestamp(now),
                "updated_at": .timestamp(now),
            ]
        )
        guard let created = try await getNode(id: id) else {
            throw LocusKitError.databaseUnavailable("NodeStore: chest create failed after insert")
        }
        return created
    }
}
