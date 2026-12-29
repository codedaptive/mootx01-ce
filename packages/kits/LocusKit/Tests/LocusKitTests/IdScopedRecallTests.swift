// Gate for the scope-first candidate load by identity (LOCUSKIT_SPEC B-11b).
//
// 300 drawers filed after one drawer: the estate-wide newest-first scan (256
// candidates) never reaches the first drawer, so a recall whose chain names
// that drawer's id must load it as the candidate set. The id set composes
// with the rest of the chain and matches either UUID spelling.

import Testing
import Foundation
import PersistenceKit
@testable import LocusKit

@Suite("Id-scoped recall candidate load", .serialized, .scratchDirectory)
struct IdScopedRecallTests {
    private func makeEstate() async throws -> (Estate, URL) {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-id-scope-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        let estate = try await Estate.create(
            storage: TestStorage.sqlite(path), owner: OwnerCredentials(ownerIdentifier: "owner"), now: TestInstant.now)
        return (estate, dir)
    }

    private func frame(_ content: String, wing: String, captureDate: Date? = nil) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: "notes",
                     latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
                     embeddingModelID: "test-embed-v1", wing: wing, captureDate: captureDate)
    }

    private func rows(_ estate: Estate, _ chain: [Filter]) async -> [Drawer] {
        var out: [Drawer] = []
        for await page in await estate.recall(RecallFrame(filterChain: chain), now: TestInstant.now) {
            out.append(contentsOf: page.rows)
        }
        return out
    }

    @Test("an id scope loads exactly those drawers, not the newest scan")
    func idScopeLoadsNamedDrawers() async throws {
        let (estate, dir) = try await makeEstate()
        defer { try? FileManager.default.removeItem(at: dir) }
        let first = try await estate.capture(frame("the first drawer", wing: "alpha"), now: Date(timeIntervalSince1970: 1_700_000_000))
        let later = try await estate.captureBatch((0..<300).map { i in
            frame("a later drawer \(i)", wing: i % 2 == 0 ? "alpha" : "beta",
                  captureDate: Date(timeIntervalSince1970: 1_700_000_001 + Double(i)))
        }, now: first.filedAt.addingTimeInterval(300))
        let unscoped = await rows(estate, [.unconfirmed])
        #expect(!unscoped.contains { $0.id == first.id }, "the bounded unscoped scan does not reach the first drawer")
        // One id, given in the other UUID spelling than the store holds.
        let scoped = await rows(estate, [.unconfirmed, .idIn([first.id.lowercased()])])
        #expect(scoped.map(\.id) == [first.id])
        // Two ids inside an .all, composed with a wing: only the alpha one survives.
        let pair: Set<String> = [first.id, later[1].id]
        let alphaOnly = await rows(estate, [.all([.unconfirmed, .idIn(pair), .inWing("alpha")])])
        #expect(alphaOnly.map(\.id) == [first.id])
        let both = await rows(estate, [.unconfirmed, .idIn(pair)])
        #expect(Set(both.map(\.id)) == pair)
        // An empty scope admits nothing.
        let none = await rows(estate, [.unconfirmed, .idIn([])])
        #expect(none.isEmpty)
        // A drawer id that is not a UUID and carries uppercase letters still
        // loads: the scope is lowercased, so the load also asks for the
        // uppercased text.
        _ = try await estate.store.storage.rowStore.update(
            table: "drawers", values: ["id": .text("DR-FIRST-1")],
            where: .eq(Column(table: "drawers", name: "id"), .text(first.id)))
        let named = await rows(estate, [.unconfirmed, .idIn(["DR-FIRST-1"])])
        #expect(named.map(\.id) == ["DR-FIRST-1"])
    }
}
