// Gate for the scope-first candidate load (LOCUSKIT_SPEC B-11a).
//
// 300 drawers in wing "beta" filed after one in wing "alpha": the estate-wide
// newest-first scan (256 candidates) never reaches the alpha drawer, so a
// wing-scoped recall must load the wing's own drawers instead.

import Testing
import Foundation
@testable import LocusKit

@Suite("Wing-scoped recall candidate load", .serialized, .scratchDirectory)
struct WingScopedRecallTests {
    private func makeEstate() async throws -> (Estate, URL) {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-wing-scope-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        let estate = try await Estate.create(
            storage: TestStorage.sqlite(path), owner: OwnerCredentials(ownerIdentifier: "owner"), now: TestInstant.now)
        return (estate, dir)
    }

    private func frame(_ content: String, wing: String, room: String, captureDate: Date? = nil) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: room,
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

    @Test("a wing scope loads the wing's drawers, not the newest scan")
    func wingScopeLoadsOwnDrawers() async throws {
        let (estate, dir) = try await makeEstate()
        defer { try? FileManager.default.removeItem(at: dir) }
        let alpha = try await estate.capture(frame("the one alpha drawer", wing: "alpha", room: "notes"), now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await estate.captureBatch((0..<300).map { i in
            frame("a beta drawer", wing: "beta", room: "notes",
                  captureDate: alpha.filedAt.addingTimeInterval(Double(i + 1)))
        }, now: alpha.filedAt.addingTimeInterval(300))
        let unscoped = await rows(estate, [.unconfirmed])
        #expect(!unscoped.contains { $0.id == alpha.id }, "the bounded unscoped scan does not reach alpha")
        let scoped = await rows(estate, [.unconfirmed, .inWing("alpha")])
        #expect(scoped.map(\.id) == [alpha.id])
        let scopedRoom = await rows(estate, [.all([.unconfirmed, .inWing("alpha"), .inRoom("notes")])])
        #expect(scopedRoom.count == 1)
        let beta = await rows(estate, [.unconfirmed, .inWing("beta")])
        #expect(beta.count == 300)
        #expect(!beta.contains { $0.id == alpha.id })
    }
}
