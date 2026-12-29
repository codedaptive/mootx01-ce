// HCDDiscriminatingTests+EndpointIdentity.swift
//
// Neighbours resolve to the right itemIDs after a tombstone at compact index 0.
// The suite: HCDDiscriminatingTests.swift. Shared fixtures: SynapseKitTestSupport+IndexHNSWCoherence.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HCDDiscriminatingTests {
    // ── Endpoint identity after tombstone at compact index 0 ─────

    /// After a node's float vector is deleted (missing from nodeBytes),
    /// every surviving node's neighbour compact index must resolve to the correct
    /// itemID — no self-loops and no dangling edges.
    ///
    /// This checks endpoint identity, not liveness.
    ///
    /// Fixture (graphRows() must resolve neighbours to the right itemIDs):
    ///   nodeBytes: {1: "live-b", 2: "live-c"} — nodeIdx=0 ("deleted-a") absent.
    ///   row topology: 0→[1,2], 1→[2], 2→[1].
    ///
    ///   Compact layout: nodes=[tombstone, live-b, live-c].
    ///     graphRows() emits: live-b at compact 1 (neighbour 2 → "live-c" ✓),
    ///                        live-c at compact 2 (neighbour 1 → "live-b" ✓).
    @Test("endpoint identity — neighbours resolve to correct itemIDs after tombstone at compact index 0")
    func endpointIdentityAfterTombstoneAtIndexZero() async throws {
        let idx     = HNSWIndex(seed: 42)
        let modelID = "hcd5-model"

        // nodeIdx=0 ("deleted-a") has NO nodeBytes entry — its float vector was
        // deleted from the vectors table before reload. loadFromGraphRows must
        // insert a tombstone placeholder at compact index 0 so that
        // subsequent compact indices are not shifted.
        let nodeBytes: [Int32: (itemID: String, bytes: [UInt8])] = [
            1: ("live-b", [0x00, 0x00, 0x80, 0x3f]),  // 1.0f LE, dim=1
            2: ("live-c", [0x00, 0x00, 0x00, 0x3f]),  // 0.5f LE, dim=1
        ]

        // Row topology: nodeIdx=1 names nodeIdx=2 as neighbour; nodeIdx=2 names
        // nodeIdx=1. These blobs encode old-nodeIdx-space values; loadFromGraphRows
        // remaps them through oldToNew to the new compact space.
        //
        // Compact numbering: tombstone=0, live-b=1, live-c=2.
        //   live-b blob [2] → old=2 → new=2 → "live-c"  ✓
        //   live-c blob [1] → old=1 → new=1 → "live-b"  ✓
        let rows = [
            HNSWIndex.GraphRow(
                nodeIdx:        0,
                nodeID:         "deleted-a",
                layer:          0,
                neighboursBlob: Data([0x01, 0x00, 0x00, 0x00,
                                      0x02, 0x00, 0x00, 0x00]),  // neighbours [1, 2]
                generation:     0
            ),
            HNSWIndex.GraphRow(
                nodeIdx:        1,
                nodeID:         "live-b",
                layer:          0,
                neighboursBlob: Data([0x02, 0x00, 0x00, 0x00]),  // neighbour [2]
                generation:     0
            ),
            HNSWIndex.GraphRow(
                nodeIdx:        2,
                nodeID:         "live-c",
                layer:          0,
                neighboursBlob: Data([0x01, 0x00, 0x00, 0x00]),  // neighbour [1]
                generation:     0
            ),
        ]

        await idx.loadFromGraphRows(rows, nodeBytes: nodeBytes, modelID: modelID,
                                    expectedGeneration: 0)

        // Observe the compact graph topology via graphRows(). Tombstoned nodes are
        // excluded from the output; only live nodes appear, with their post-load
        // compact indices and neighbour blobs.
        let emitted = await idx.graphRows()

        // Two live nodes must be emitted (the tombstone at compact 0 is excluded).
        #expect(emitted.count == 2,
            "graphRows() must emit exactly 2 live nodes; the tombstone placeholder must not appear in the output.")

        // Build compact-index → itemID map from emitted rows.
        let compactToItemID: [Int32: String] = Dictionary(
            uniqueKeysWithValues: emitted.map { ($0.nodeIdx, $0.nodeID) }
        )

        // Verify endpoint identity: every live node's neighbour must resolve to a
        // REAL other node — no self-loops, no dangling compact indices.
        //
        // Each neighbour must resolve to the other live node: no self-loops, no dangling indices.
        for row in emitted {
            let neighbours = row.decodeNeighbours()
            for neighbourIdx in neighbours {
                guard let resolvedID = compactToItemID[neighbourIdx] else {
                    #expect(Bool(false),
                        "\(row.nodeID)'s neighbour compact index \(neighbourIdx) is not present in the graphRows() map — dangling edge. Pre-fix 'continue' shifts compact numbering, leaving live-b's neighbour blob pointing past the 2-element array.")
                    continue
                }
                #expect(resolvedID != row.nodeID,
                    "\(row.nodeID)'s neighbour resolves to itself — self-loop. Pre-fix: live-c at compact 1 with neighbour blob [1] resolves to 'live-c'. Post-fix tombstone at compact 0 corrects numbering so neighbour [1] resolves to 'live-b'.")
            }
        }
    }
}
