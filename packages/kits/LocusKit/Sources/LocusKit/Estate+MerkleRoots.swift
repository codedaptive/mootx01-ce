import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateLib
import SubstrateTypes
import SubstrateKernel

extension Estate {
    // MARK: - Room-level root

    /// The leaf hashes of the live, non-withdrawn drawers filed directly under one
    /// container node (a room or a chest). Reads the `content_hash` column; a row
    /// with no stored hash (NULL) is hashed on demand from its content.
    ///
    /// Tombstoned drawers (`tombstonedAt` set) and withdrawn drawers (state raw
    /// value 18 in bits 0-5 of `adjectiveBitmap`) are excluded. Including withdrawn
    /// drawers would let a snapshot retain content the user retracted.
    private func containerLeafHashes(containerNodeId: UUID) async throws -> [(UUID, ContentHash)] {
        let rows = try await store.storage.rowStore.query(
            table: "drawers",
            where: .and([
                .idEq(Column(table: "drawers", name: "parent_node_id"), containerNodeId),
                // Exclude tombstoned drawers (irreversible deletion).
                .isNull(Column(table: "drawers", name: "tombstonedAt")),
                // Exclude withdrawn drawers (state 18, bits 0-5 of adjectiveBitmap).
                // Withdrawn means the user retracted the drawer; it must not
                // appear in the live snapshot that commits hash to.
                .not(.bitwiseEq(Column(table: "drawers", name: "adjectiveBitmap"),
                                expected: 18, mask: 0x3F)),
            ]),
            orderBy: [],
            limit: nil,
            offset: nil
        )

        var childHashes: [(UUID, ContentHash)] = []
        for row in rows {
            guard let drawerIdStr = Self.textValue(row["id"]) else { continue }
            let drawerUUID = Self.deterministicUUID(from: drawerIdStr)
            let contentHash: ContentHash

            if case .blob(let data) = row["content_hash"], data.count == 32 {
                // Stored hash from the hash-on-write hook.
                contentHash = ContentHash(bytes: Array(data))
            } else {
                // No stored hash — compute on-demand from drawer content.
                let content = Self.textValue(row["content"]) ?? ""
                contentHash = MerkleHash.leaf(
                    drawerId: drawerUUID,
                    content: Array(content.utf8),
                    vectors: []
                )
            }
            childHashes.append((drawerUUID, contentHash))
        }
        return childHashes
    }

    /// ADR-027 D1: one chest's root, the interior hash over its live drawers.
    func computeChestMerkleRoot(chestNodeId: UUID) async throws -> MerkleRoot {
        MerkleHash.interior(childHashes: try await containerLeafHashes(containerNodeId: chestNodeId))
    }

    /// The room root. A room with no chests hashes its direct drawers alone, so the
    /// stored root of a room that has never been re-binned stays valid. A room with
    /// chests folds its chests' STORED roots (id order, the same fold the wing applies
    /// over rooms) plus, when drawers sit on the room directly, one entry under the
    /// room's own id for their interior hash. Only the touched chest is rehashed by a
    /// rollup; the others are read back.
    func computeRoomMerkleRoot(roomNodeId: UUID) async throws -> MerkleRoot {
        let direct = try await containerLeafHashes(containerNodeId: roomNodeId)
        let chests = try await nodeStore.activeChests(roomId: roomNodeId)
        if chests.isEmpty {
            return MerkleHash.interior(childHashes: direct)
        }
        var childRoots: [(UUID, MerkleRoot)] = chests.map { ($0.id, $0.merkleRoot ?? MerkleRoot.empty) }
        if !direct.isEmpty {
            childRoots.append((roomNodeId, MerkleHash.interior(childHashes: direct)))
        }
        return MerkleHash.interior(childRoots: childRoots)
    }

    // MARK: - Wing and estate root

    /// Compute the Merkle root for a wing by hashing its room nodes'
    /// merkle_roots, or for the estate by hashing its wings' roots.
    ///
    /// Uses the typed `interior(childRoots:)` overload so
    /// child MerkleRoots flow through without type punning.
    func computeEstateOrWingMerkleRoot(parentNodeId: UUID) async throws -> MerkleRoot {
        let children = try await nodeStore.childNodes(parentId: parentNodeId)
        var childRoots: [(UUID, MerkleRoot)] = []
        for child in children {
            let root = child.merkleRoot ?? MerkleRoot.empty
            childRoots.append((child.id, root))
        }
        return MerkleHash.interior(childRoots: childRoots)
    }

    /// Convenience for wing-level: computes from room children.
    func computeWingMerkleRoot(wingNodeId: UUID) async throws -> MerkleRoot {
        try await computeEstateOrWingMerkleRoot(parentNodeId: wingNodeId)
    }
}
