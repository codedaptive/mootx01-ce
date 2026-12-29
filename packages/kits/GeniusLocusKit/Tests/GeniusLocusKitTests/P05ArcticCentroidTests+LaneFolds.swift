// P05ArcticCentroidTests+LaneFolds.swift
// P05ArcticCentroidTests: lane folds, the keyed fold, fold cost, rebuild equality and earlier-format lane rows (suite declared in P05ArcticCentroidTests.swift).

import CorpusKit
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import QueueKit
import SubstrateTypes
@testable import SynapseKit
import Testing
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension P05ArcticCentroidTests {
    @Test("stored binary, float and scoped LSA lanes fold separately and update without a whole-estate rebuild")
    func allServingLanesFoldIncrementally() async throws {
        let env = try await p05Environment()
        let rows = env.captured.values.filter { $0.room == env.fixture.rooms[0].key && $0.source.eligible }.sorted { $0.drawer.id < $1.drawer.id }
        #expect(rows.count == 3)
        for row in rows {
            try await env.vectorStore.addPayload(itemID: row.drawer.id, vectorIndex: 0,
                payload: VectorPayload(kind: .binary, dim: 256, bytes: [1] + Array(repeating: UInt8(0), count: 31)), modelID: "ri-centroid-test", modelVersion: "1", filedAt: env.now)
            try await env.vectorStore.addPayload(itemID: row.drawer.id, vectorIndex: 1,
                payload: VectorPayload(floats: [1, 2]), modelID: "ri-centroid-test", modelVersion: "1", filedAt: env.now)
            try await env.vectorStore.addPayload(itemID: row.drawer.id, vectorIndex: 1,
                payload: VectorPayload(floats: [9, 9]), modelID: "lsa-v1/alien-wing", modelVersion: "1", filedAt: env.now)
        }
        _ = try await env.kit.rebuildAllContainerCentroidLanes(env.handle, now: env.now)
        let checkpoints = try await env.kit.factCheckpoints(env.handle)
        func laneRows() async throws -> [[String: Any]] {
            try await checkpoints.payloads(stream: .init(rawValue: "p05-container-centroids")).compactMap {
                (try? JSONSerialization.jsonObject(with: $0)) as? [String: Any]
            }.filter { $0["accumulator"] != nil }
        }
        let before = try await laneRows()
        #expect(!before.contains { ($0["modelId"] as? String) == "lsa-v1/alien-wing" })
        let lanes = before.filter { ($0["modelId"] as? String) == "ri-centroid-test" && ($0["nodeId"] as? String) == rows[0].drawer.parentNodeId.lowercased() }
        #expect(lanes.count == 2)
        let spaces = lanes.compactMap { ($0["accumulator"] as? [String: Any])?["spaceId"] as? String }
        #expect(Set(spaces).count == 2)
        let changed = rows[0].drawer.id
        try await env.kit.removeContainerCentroidSources(env.handle, sourceIDs: [changed], now: env.now)
        try await env.vectorStore.addPayload(itemID: changed, vectorIndex: 1,
            payload: VectorPayload(floats: [4, 2]), modelID: "ri-centroid-test", modelVersion: "1", filedAt: env.now)
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: [changed], now: env.now)
        let updated = try await laneRows().filter { ($0["modelId"] as? String) == "ri-centroid-test" }
        #expect(updated.contains { row in
            guard let accumulator = row["accumulator"] as? [String: Any], let sum = accumulator["sum"] as? [Double] else { return false }
            return sum == [6, 6] && (accumulator["count"] as? Int) == 3
        })
        // Both slots must disappear: deleteVector removes only the binary slot 0,
        // leaving float slot 1 known and correctly subtractable without a rebuild.
        try await env.vectorStore.deleteAllVectors(itemID: changed, modelID: "ri-centroid-test")
        let remaining = try await env.vectorStore.centroidContributions(itemIDs: [changed])
        #expect(!remaining.contains { $0.modelID == "ri-centroid-test" })
        try await env.kit.removeContainerCentroidSources(env.handle, sourceIDs: [changed], now: env.now)
        let removed = try await laneRows().filter { ($0["modelId"] as? String) == "ri-centroid-test" }
        #expect(removed.allSatisfy { (($0["accumulator"] as? [String: Any])?["count"] as? Int) == 2 })
        #expect(removed.allSatisfy { (($0["accumulator"] as? [String: Any])?["needsRebuild"] as? Bool) == true })
        #expect(try await env.kit.containerCentroidsOwed(env.handle))
    }

    @Test("a fold of freshly encoded sources reads only the containers it touches, keyed or by membership, and both agree")
    func keyedFoldReadsOnlyTouchedContainersAndMatchesFullFold() async throws {
        let env = try await p05Environment()
        var base: [String] = []
        for room in 0..<12 { base += try await addEncodedDrawers(env, room: "bulk-\(room)", count: 3, tag: "b\(room)") }
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: base, now: env.now)
        let beforeLanes = try await laneCheckpoints(env), beforeMembers = try await memberRows(env)
        #expect(beforeLanes.count >= 13, "twelve rooms and the wing each hold a lane checkpoint")
        #expect(beforeMembers.count >= base.count * 2, "each drawer is a member of its room and its wing")

        // A batch of three: one drawer in an existing room, two in a room that has no checkpoint yet.
        let batch = try await addEncodedDrawers(env, room: "bulk-0", count: 1, tag: "n0")
            + (try await addEncodedDrawers(env, room: "fresh-room", count: 2, tag: "n1"))
        let rowsBeforeKeyed = await env.kit.centroidCheckpointRowsRead
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: batch, freshlyEncoded: true, now: env.now)
        let keyedRows = await env.kit.centroidCheckpointRowsRead - rowsBeforeKeyed
        #expect(keyedRows <= 2, "only the existing room and the wing hold a checkpoint the batch can touch; read \(keyedRows)")
        let afterKeyedLanes = try await laneCheckpoints(env), afterKeyedMembers = try await memberRows(env)

        // Rewind to the pre-batch checkpoints, then fold the same batch by membership.
        try await rewind(env, lanes: beforeLanes, members: beforeMembers)
        let rowsBeforeFull = await env.kit.centroidCheckpointRowsRead
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: batch, now: env.now)
        let fullRows = await env.kit.centroidCheckpointRowsRead - rowsBeforeFull
        #expect(fullRows <= 2, "a fresh source has no member rows, so the membership fold reads the same containers; read \(fullRows)")
        let afterFullLanes = try await laneCheckpoints(env), afterFullMembers = try await memberRows(env)
        #expect(Set(afterFullLanes.keys) == Set(afterKeyedLanes.keys))
        for (key, bytes) in afterKeyedLanes {
            #expect(json(bytes).isEqual(to: json(afterFullLanes[key] ?? Data())), "lane \(key) differs between keyed and membership fold")
        }
        #expect(Set(afterFullMembers.keys) == Set(afterKeyedMembers.keys))
        for (id, bytes) in afterKeyedMembers {
            #expect(json(bytes).isEqual(to: json(afterFullMembers[id] ?? Data())), "member \(id) differs between keyed and membership fold")
        }
    }

    @Test("a fold's checkpoint reads and writes do not grow with the size of the containers it touches")
    func foldCostIsIndependentOfContainerSize() async throws {
        let env = try await p05Environment()
        // Five extra UUIDs exceed the 64-byte allowance if a checkpoint carries its
        // members, so three versus eight drawers still detects size-dependent I/O.
        let small = try await addEncodedDrawers(env, room: "cost-small", count: 3, tag: "s")
        let large = try await addEncodedDrawers(env, room: "cost-large", count: 8, tag: "l")
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: small + large, freshlyEncoded: true, now: env.now)
        func cost(room: String, tag: String, keyed: Bool) async throws -> (rows: Int, read: Int, written: Int) {
            let batch = try await addEncodedDrawers(env, room: room, count: 1, tag: tag)
            let rows = await env.kit.centroidCheckpointRowsRead
            let read = await env.kit.centroidCheckpointBytesRead, written = await env.kit.centroidCheckpointBytesWritten
            try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: batch, freshlyEncoded: keyed, now: env.now)
            return (await env.kit.centroidCheckpointRowsRead - rows,
                    await env.kit.centroidCheckpointBytesRead - read, await env.kit.centroidCheckpointBytesWritten - written)
        }
        for keyed in [true, false] {
            let intoSmall = try await cost(room: "cost-small", tag: "xs\(keyed)", keyed: keyed)
            let intoLarge = try await cost(room: "cost-large", tag: "xl\(keyed)", keyed: keyed)
            // The same rows each way (the room and the wing); only the digits of
            // a sum and a count can differ in size.
            #expect(intoSmall.rows == intoLarge.rows && intoSmall.rows == 2, "rows \(intoSmall.rows) vs \(intoLarge.rows)")
            #expect(abs(intoLarge.read - intoSmall.read) < 64, "bytes read \(intoSmall.read) vs \(intoLarge.read)")
            #expect(abs(intoLarge.written - intoSmall.written) < 64, "bytes written \(intoSmall.written) vs \(intoLarge.written)")
        }
    }

    @Test("incremental folds, a removal and a move leave the same room lanes a rebuild builds")
    func incrementalLanesMatchRebuild() async throws {
        let env = try await p05Environment()
        var base: [String] = []
        for room in 0..<3 { base += try await addEncodedDrawers(env, room: "eq-\(room)", count: 4, tag: "e\(room)") }
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: base, freshlyEncoded: true, now: env.now)
        // Remove one drawer's vectors, move another, and re-fold the mover by membership.
        let removed = base[1], mover = base[0]
        try await env.kit.removeContainerCentroidSources(env.handle, sourceIDs: [removed], now: env.now)
        try await env.vectorStore.deleteAllVectors(itemID: removed, modelID: "arctic-test-w60")
        try await env.kit.reanchor(env.handle, ReanchorFrame(rowID: mover, toRoom: "eq-2", toWing: "engineering"), now: env.now)
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: [mover], now: env.now)
        let rooms = Set(try await env.locus.getDrawers(ids: base).map { $0.parentNodeId.lowercased() })
        // Per room: (count, member digest, Arctic digest) exactly, and the sum,
        // which a subtraction can leave a rounding step away from a fresh add.
        func roomLanes() async throws -> [String: (exact: [String: AnyHashable], sum: [Double])] {
            var out: [String: (exact: [String: AnyHashable], sum: [Double])] = [:]
            for (_, bytes) in try await laneCheckpoints(env) {
                let row = json(bytes)
                guard let node = row["nodeId"] as? String, rooms.contains(node),
                      let acc = row["accumulator"] as? [String: Any] else { continue }
                out[node] = (["count": acc["count"] as? Int, "members": acc["members"] as? [String: AnyHashable],
                              "arctic": row["arctic"] as? [String: AnyHashable]], acc["sum"] as? [Double] ?? [])
            }
            return out
        }
        let incremental = try await roomLanes()
        #expect(incremental.count == 3)
        #expect(try await membership(env, of: base).values.filter { $0.contains(removed) }.isEmpty, "the removed drawer is in no lane")
        _ = try await env.kit.rebuildAllContainerCentroidLanes(env.handle, now: env.now)
        let rebuilt = try await roomLanes()
        #expect(Set(rebuilt.keys) == Set(incremental.keys))
        for (node, lane) in incremental {
            let other = try #require(rebuilt[node])
            #expect(other.exact == lane.exact, "count, member digest and Arctic digest equal a from-scratch rebuild")
            #expect(other.sum.count == lane.sum.count && zip(other.sum, lane.sum).allSatisfy { abs($0 - $1) < 1e-4 })
        }
    }

    @Test("a lane row of the earlier format is overwritten by the next fold and the estate is owed a rebuild")
    func earlierFormatLaneRowIsReplacedAndOwesRebuild() async throws {
        let env = try await p05Environment()
        let base = try await addEncodedDrawers(env, room: "legacy-room", count: 3, tag: "g")
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: base, freshlyEncoded: true, now: env.now)
        _ = try await env.kit.settleContainerCentroids(env.handle, now: env.now)
        #expect(!(try await env.kit.containerCentroidsOwed(env.handle)))
        // Rewrite the room's lane row in the earlier format: members listed
        // inside the row, no incarnation or digests.
        let room = try #require(try await env.locus.getDrawers(ids: [base[0]]).first).parentNodeId.lowercased()
        let lanes = try await laneCheckpoints(env)
        let (key, bytes) = try #require(lanes.first { json($0.value)["nodeId"] as? String == room })
        let current = json(bytes)
        let accumulator = try #require(current["accumulator"] as? [String: Any])
        let legacy: [String: Any] = [
            "nodeId": room, "modelId": current["modelId"] as Any, "modelVersion": current["modelVersion"] as Any,
            "generation": current["generation"] as Any, "arcticTokens": [base[0]: "t"],
            "accumulator": ["spaceId": accumulator["spaceId"] as Any, "sum": accumulator["sum"] as Any,
                            "count": accumulator["count"] as Any, "needsRebuild": false,
                            "sources": Dictionary(uniqueKeysWithValues: base.map { ($0, ["revision": "r", "count": 1]) })],
        ]
        let checkpoints = try await env.kit.factCheckpoints(env.handle)
        #expect(try await checkpoints.compareAndSwap(id: JobID(rawValue: key), stream: StreamID(rawValue: "p05-container-centroids"),
            expected: bytes, payload: try JSONSerialization.data(withJSONObject: legacy), stamp: HLC(physicalTime: 1, logicalCount: 0, nodeID: 0)))
        let fresh = try await addEncodedDrawers(env, room: "legacy-room", count: 1, tag: "h")
        try await env.kit.foldContainerCentroidSources(env.handle, sourceIDs: fresh, freshlyEncoded: true, now: env.now)
        let replaced = json(try #require(try await laneCheckpoints(env)[key]))
        #expect(replaced["incarnation"] as? Int == 0 && (replaced["accumulator"] as? [String: Any])?["sources"] == nil,
                "the fold writes the current format over the earlier row")
        #expect(try await env.kit.containerCentroidsOwed(env.handle), "an earlier-format row leaves the estate owed a rebuild")
        _ = try await env.kit.settleContainerCentroids(env.handle, now: env.now)
        #expect(try await membership(env, of: base + fresh)[key] == Set(base + fresh), "the rebuild restores every member")
    }
}
