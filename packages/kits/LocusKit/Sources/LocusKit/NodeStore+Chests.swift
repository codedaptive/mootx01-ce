// NodeStore+Chests.swift
//
// Chests (ADR-026, spec § 12): the internal containers below a room, their
// names, derived ids, and where a drawer is filed among them.

import Foundation
import MootProductIdentity
import OSLog
import EngramLib
import PersistenceKit
import SubstrateML
import SubstrateTypes

extension NodeStore {

    // MARK: - Chests (ADR-026, spec § 12)

    /// The depth of a chest: the internal container below a room. Chests
    /// never nest, so this is also the tree's maximum depth (I-NT-2).
    public static let chestDepth = 3

    /// The active chests under a room, sorted by name. A chest's name is
    /// its low placement key as 128 lowercase hex characters, so name order
    /// is key order and each chest runs from its own name up to the next.
    /// Empty for a room that has never been re-binned.
    public func activeChests(roomId: UUID) async throws -> [Node] {
        let rows = try await storage.rowStore.query(
            table: Self.table,
            where: .and([
                .idEq(Self.col("parent_id"), roomId),
                .eq(Self.col("depth"), .int(Int64(Self.chestDepth))),
                .eq(Self.col("lifecycle"), .int(0)),
            ]),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        return try rows.map { try nodeFromRow($0) }.sorted { $0.lookupName < $1.lookupName }
    }

    /// The room a drawer's parent denotes: the node itself when the parent
    /// is a room, its parent when the parent is a chest. Every reader that
    /// needs "the room" from `Drawer.parentNodeId` goes through here, so
    /// chests stay invisible above LocusKit (spec § 12). Nil for an unknown
    /// id or a node that is neither a room nor a chest.
    public func roomNode(forParent parentId: UUID) async throws -> Node? {
        guard let node = try await getNode(id: parentId) else { return nil }
        if node.depth == 2 { return node }
        guard node.depth == Self.chestDepth, let roomId = node.parentId else { return nil }
        return try await getNode(id: roomId)
    }

    /// Where a drawer with this content is filed under this room: the room
    /// itself when the room has no chests, otherwise the chest whose low
    /// key is the greatest not above the drawer's placement key, or the
    /// first chest when the key falls below every low key (spec § 12). The
    /// key is over the content fingerprint, never the stored structural
    /// one (ADR-026 D2). One node query and a binary search over names.
    /// `hidden` selects the class of chest a drawer may join: a restricted
    /// or secret drawer joins only hidden chests, every other drawer only
    /// visible ones, so a hidden drawer never moves a visible drawer's
    /// chest boundary (see `chestName`). With no chest of the drawer's
    /// class the drawer sits on the room until the next re-bin deals it.
    public func placementParent(roomId: UUID, content: String, hidden: Bool) async throws -> UUID {
        let chests = try await activeChests(roomId: roomId).filter { Self.chestIsHidden(name: $0.lookupName) == hidden }
        guard let first = chests.first else { return roomId }
        let hex = ChestPlacement.key(ContentFingerprint.fingerprint(of: content)).hex
        // The last chest whose low key <= hex. Chests come sorted by name,
        // and within one low key the ordinal suffixes sort after the bare
        // name, so the last match is the newest range at that key.
        var lo = 0, hi = chests.count - 1, found = -1
        while lo <= hi {
            let mid = (lo + hi) / 2
            if Self.chestLowKeyHex(name: chests[mid].lookupName) <= hex { found = mid; lo = mid + 1 } else { hi = mid - 1 }
        }
        return found >= 0 ? chests[found].id : first.id
    }

    /// A chest's name: the 128-hex low key of its range, `-hidden` appended
    /// for a chest of restricted or secret drawers, and `-<n>` appended for
    /// the n-th further range at the same low key within one deal.
    ///
    /// Two reasons the bare key is not enough:
    /// identical content gives identical keys, so a deal of 500 identical
    /// captures holds two 250-row ranges at one key and each must be its
    /// own chest, or one chest silently holds 500; and hidden drawers are
    /// dealt apart from visible ones so a caller without a sensitivity
    /// grant cannot read hidden content's placement off the boundaries of
    /// the visible chests it can probe. The hex prefix keeps name order
    /// equal to key order within a class.
    public static func chestName(lowKeyHex: String, hidden: Bool, ordinal: Int) -> String {
        var name = lowKeyHex
        if hidden { name += "-hidden" }
        if ordinal > 0 { name += "-\(ordinal)" }
        return name
    }

    /// The low key hex a chest name starts with (everything before the
    /// first `-`).
    public static func chestLowKeyHex(name: String) -> String {
        name.split(separator: "-", maxSplits: 1, omittingEmptySubsequences: false).first.map(String.init) ?? name
    }

    /// True when the name marks a chest of restricted or secret drawers.
    public static func chestIsHidden(name: String) -> Bool {
        name.contains("-hidden")
    }

    /// The id of the chest named `name` under `roomId`, derived rather
    /// than random so two devices re-binning the same room name the same
    /// chest with the same id and their rows converge under sync (ADR-026
    /// D7). SHA-256 over a fixed prefix, the room id and the name, folded
    /// to a version-5-shaped UUID the same way `Estate.deterministicUUID`
    /// folds drawer ids.
    public static func chestId(roomId: UUID, name: String) -> UUID {
        Estate.deterministicUUID(from: "chest:\(roomId.uuidString.lowercased()):\(name)")
    }

    /// The chest named `name` (see `chestName`) under `roomId`, created if
    /// absent. A tombstoned chest with this derived id is brought back rather
    /// than re-inserted: the id is a function of the name, so a later re-bin
    /// that produces the same low key must land on the same row, and a
    /// chest carries nothing but its name, so bringing it back loses no
    /// history. (Rooms and wings keep the no-resurrection guard; chests
    /// are the one node kind whose identity is derived.)
    ///
    /// The creation stamp is drawn before any read or write, so an exhausted
    /// clock (`LocusKitError.hlcCounterExhausted`) refuses with nothing
    /// written; an existing or revived chest leaves the drawn stamp unused.
    public func createChest(roomId: UUID, name: String, now: Date) async throws -> Node {
        try await createChest(roomId: roomId, name: name, now: now,
                              createdHlc: hlc.stamp(now: EpochMillis.from(now)))
    }
}
