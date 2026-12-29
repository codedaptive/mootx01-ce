// PostgreSQLScopedReadTests+ScopedReads.swift
// The two optional live cases of PostgreSQLScopedReadTests: the wing- and
// room-scoped reads, and the Rust-spelled node tree found by Swift lookups.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitPostgreSQL
import SubstrateTypes
@testable import LocusKit

extension PostgreSQLScopedReadTests {

    private func frame(_ content: String, wing: String, room: String) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: room,
                     latticeAnchor: LatticeAnchor(udcCode: "0"), addedBy: "test-agent",
                     embeddingModelID: "test-embed-v1", wing: wing)
    }

    private func ids(_ estate: Estate, _ chain: [Filter]) async -> [String] {
        var out: [String] = []
        for await page in await estate.recall(RecallFrame(filterChain: chain), now: TestInstant.now) {
            out.append(contentsOf: page.rows.map(\.id))
        }
        return out.sorted()
    }

    @Test func liveWingAndRoomScopedReadsReturnTheirRows() async throws {
        guard let cs = ProcessInfo.processInfo.environment["POSTGRES_TEST_URL"] else { return }
        // The storage is closed on every path (a connection dropped unclosed
        // traps in a debug build).
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 2)))
        do {
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    private func body(_ storage: PostgreSQLStorage) async throws {
        let estate = try await Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "owner"), now: TestInstant.now)
        let run = UUID().uuidString
        let alphaWing = "alpha-\(run)", betaWing = "beta-\(run)"
        let alphaNotes = try await estate.capture(frame("alpha notes drawer", wing: alphaWing, room: "notes"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let alphaDrafts = try await estate.capture(frame("alpha drafts drawer", wing: alphaWing, room: "drafts"), now: Date(timeIntervalSince1970: 1_700_000_000))
        for _ in 0..<3 {
            _ = try await estate.capture(frame("a beta drawer", wing: betaWing, room: "notes"), now: Date(timeIntervalSince1970: 1_700_000_000))
        }

        // This run's node rows, its two wings and their rooms, hold as TEXT
        // the uppercase form Swift SQLite writes. Other runs' rows are not
        // read.
        let wingRows = try await storage.rowStore.query(
            table: "nodes", where: .in(Column(table: "nodes", name: "display_name"), [.text(alphaWing), .text(betaWing)]),
            orderBy: [], limit: nil, offset: nil)
        let wingIDs = wingRows.compactMap { row -> TypedValue? in row["id"] }
        let roomRows = try await storage.rowStore.query(
            table: "nodes", where: .in(Column(table: "nodes", name: "parent_id"), wingIDs),
            orderBy: [], limit: nil, offset: nil)
        let nodeRows = wingRows + roomRows
        #expect(wingRows.count == 2 && roomRows.count == 3, "two wings, three rooms")
        for row in nodeRows {
            guard case .text(let id)? = row["id"], let parsed = UUID(uuidString: id) else {
                Issue.record("node id is not TEXT holding a UUID: \(String(describing: row["id"]))")
                continue
            }
            #expect(id == parsed.uuidString, "node id is the uppercase form")
            if case .text(let parent)? = row["parent_id"] {
                #expect(parent == UUID(uuidString: parent)?.uuidString, "parent_id is the uppercase form")
            }
        }
        #expect(nodeRows.contains { $0["id"] == .text(alphaNotes.parentNodeId) })

        // The drawer's node resolves to its wing and room.
        let names = try await estate.resolveNodeNames(parentNodeIds: [alphaNotes.parentNodeId])
        #expect(names[alphaNotes.parentNodeId]?.wing == alphaWing)
        #expect(names[alphaNotes.parentNodeId]?.room == "notes")

        // The drawers read back by id.
        let fetched = try await estate.getDrawers(ids: [alphaNotes.id, alphaDrafts.id])
        #expect(Set(fetched.map(\.id)) == [alphaNotes.id, alphaDrafts.id])

        let alphaIDs = [alphaNotes.id, alphaDrafts.id].sorted()
        let wing = await ids(estate, [.unconfirmed, .inWing(alphaWing)])
        let room = await ids(estate, [.all([.unconfirmed, .inWing(alphaWing), .inRoom("notes")])])
        let beta = await ids(estate, [.unconfirmed, .inWing(betaWing)])
        print("liveWingAndRoomScopedReadsReturnTheirRows: wing alpha \(wing.count) rows, room alpha/notes \(room.count) rows, wing beta \(beta.count) rows")
        #expect(wing == alphaIDs, "wing-scoped read")
        #expect(room == [alphaNotes.id], "room-scoped read")
        #expect(beta.count == 3, "the other wing's rows")

        // The store's own scoped reads, which the scope-first load uses.
        #expect(try await estate.drawersIn(wing: alphaWing).count == 2)
        #expect(try await estate.drawersIn(wing: alphaWing, room: "notes").count == 1)
    }

    @Test func liveRustSpelledNodeTreeIsFoundBySwiftLookups() async throws {
        guard let cs = ProcessInfo.processInfo.environment["POSTGRES_TEST_URL"] else { return }
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: cs, poolSize: 2)))
        do {
            try await RustSpelledTree.verify(storage)
        } catch {
            await storage.close()
            throw error
        }
        print("liveRustSpelledNodeTreeIsFoundBySwiftLookups: ran on PostgreSQL")
        await storage.close()
    }
}
