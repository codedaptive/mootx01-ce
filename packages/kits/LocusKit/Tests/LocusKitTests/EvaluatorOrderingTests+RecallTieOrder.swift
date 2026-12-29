import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import LocusKit

extension EvaluatorOrderingTests {
    private func estate(sqlite: Bool) async throws -> Estate {
        let owner = OwnerCredentials(ownerIdentifier: "ordering-owner")
        if sqlite {
            return try await Estate.create(storage: TestStorage.sqlite(TestStorage.tempURL()), owner: owner,
                now: TestInstant.now)
        }
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        return try await Estate.create(storage: storage, owner: owner, now: TestInstant.now)
    }

    @Test(arguments: [false, true])
    func recallTieOrderIsTheSameAtEveryLevel(sqlite: Bool) async throws {
        let estate = try await estate(sqlite: sqlite)
        let instant = Date(timeIntervalSince1970: 1_700_000_000)
        let bodies = ["zeta", "\u{e9}", "f", "e\u{301}", "alpha", "before", "after"]
        let captured = try await DrawerIDMint.withSequentialDrawerIDs {
            var rows: [Drawer] = []
            for (index, body) in bodies.enumerated() {
                let time = instant.addingTimeInterval(index == 5 ? -1 : index == 6 ? 1 : 0)
                rows.append(try await estate.capture(CaptureFrame(
                    content: body, channel: .typed, room: "ordering-room",
                    latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "ordering-test",
                    embeddingModelID: "minilm-v6", eventTime: time
                ), now: instant))
            }
            return rows
        }
        let ids = captured.map(\.id)
        for index in 0..<4 {
            #expect(ids[index].utf8.lexicographicallyPrecedes(ids[index + 1].utf8))
        }
        let asc = [ids[5], ids[4], ids[3], ids[2], ids[0], ids[1], ids[6]]
        let desc = [ids[6], ids[1], ids[0], ids[2], ids[3], ids[4], ids[5]]
        let expectedBodies = Dictionary(uniqueKeysWithValues: zip(ids, bodies.map { Array($0.utf8) }))

        for (ordering, expected, limited) in [
            (Ordering.byEventTimeAsc, asc, [ids[5], ids[4], ids[3]]),
            (Ordering.byEventTimeDesc, desc, [ids[6], ids[1], ids[0]])
        ] {
            for level in [HydrationLevel.structured, .bitmapOnly, .full] {
                let shortStream = await estate.recall(RecallFrame(
                    filterChain: [], hydrationLevel: level, limit: 3, ordering: ordering), now: TestInstant.now)
                #expect(shortStream.degradedStages.isEmpty)
                var iterator = shortStream.makeAsyncIterator()
                let firstPage = try #require(await iterator.next())
                #expect(firstPage.rows.map { Array($0.id.utf8) } == limited.map { Array($0.utf8) },
                        "first page: sqlite=\(sqlite), ordering=\(ordering), level=\(level)")

                let stream = await estate.recall(RecallFrame(
                    filterChain: [], hydrationLevel: level, limit: 100, ordering: ordering), now: TestInstant.now)
                #expect(stream.degradedStages.isEmpty)
                var rows: [Drawer] = []
                for await page in stream { rows.append(contentsOf: page.rows) }
                #expect(rows.map { Array($0.id.utf8) } == expected.map { Array($0.utf8) },
                        "all rows: sqlite=\(sqlite), ordering=\(ordering), level=\(level)")
                for row in firstPage.rows + rows {
                    let expectedContent: [UInt8]
                    if case .full = level {
                        expectedContent = try #require(expectedBodies[row.id])
                    } else {
                        expectedContent = []
                    }
                    #expect(Array(row.content.utf8) == expectedContent,
                            "content: sqlite=\(sqlite), ordering=\(ordering), level=\(level)")
                }
            }
        }
    }
}
