// Gate for LOCUSKIT_SPEC B-11: the scan bound counts admissible rows.
//
// One drawer in room "solo" filed before 300 drawers in room "crowd": the
// newest-256 window holds no solo row, so a room-scoped recall must widen its
// window until the match is found.

import Testing
import Foundation
@testable import LocusKit

@Suite("Bounded scan widening", .serialized, .scratchDirectory)
struct BoundedScanWideningTests {
    private func frame(_ content: String, room: String, captureDate: Date? = nil) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: room,
                     latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
                     embeddingModelID: "test-embed-v1", captureDate: captureDate)
    }

    private func rows(_ estate: Estate, _ chain: [Filter]) async -> [Drawer] {
        var out: [Drawer] = []
        for await page in await estate.recall(RecallFrame(filterChain: chain), now: TestInstant.now) {
            out.append(contentsOf: page.rows)
        }
        return out
    }

    @Test("a filtered recall widens past the newest window")
    func filteredRecallWidens() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-widening-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let estate = try await Estate.create(
            storage: TestStorage.sqlite(dir.appendingPathComponent("estate.sqlite3")),
            owner: OwnerCredentials(ownerIdentifier: "owner"), now: TestInstant.now)
        let solo = try await estate.capture(frame("the one solo drawer", room: "solo"), now: Date(timeIntervalSince1970: 1_700_000_000))
        _ = try await estate.captureBatch((0..<300).map { i in
            frame("a crowd drawer", room: "crowd",
                  captureDate: solo.filedAt.addingTimeInterval(Double(i + 1)))
        }, now: solo.filedAt.addingTimeInterval(300))
        let hits = await rows(estate, [.unconfirmed, .inRoom("solo")])
        #expect(hits.map(\.id) == [solo.id], "the room's only drawer lies past the newest-256 window and must still be found")
        let all = await rows(estate, [.unconfirmed])
        #expect(all.count == 256)
    }
}
