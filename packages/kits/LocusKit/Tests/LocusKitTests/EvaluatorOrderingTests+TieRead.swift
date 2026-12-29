import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import LocusKit

extension EvaluatorOrderingTests {
    private func tieFixture() async throws -> (Estate, TieReadStorage, [Drawer]) {
        let storage = TieReadStorage(TestStorage.sqlite(TestStorage.tempURL()))
        let instant = Date(timeIntervalSince1970: 1_700_000_000)
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "tie-test"),
            now: instant)
        let specs: [(String, TimeInterval, AdjectiveSensitivity)] = [
            ("zeta", 0, .normal), ("alpha", 0, .normal),
            ("charlie", 1, .normal), ("delta", 1, .normal),
            ("echo", 2, .normal), ("secret", 0, .secret)
        ]
        var rows: [Drawer] = []
        for (body, offset, sensitivity) in specs {
            rows.append(try await estate.capture(CaptureFrame(
                content: body, channel: .typed, room: "tie-room",
                latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "tie-test",
                embeddingModelID: "test", sensitivity: sensitivity, eventTime: instant.addingTimeInterval(offset)
            ), now: instant))
        }
        return (estate, storage, rows)
    }

    @Test func tieReadReadsOnlyAdmittedTiedBodylessRows() async throws {
        let (estate, storage, stored) = try await tieFixture()
        let rows = [stored[0].contentCleared, stored[1].contentCleared, stored[2], stored[3],
                    stored[4].contentCleared, stored[5].contentCleared]
        storage.probe.start()
        let result = try await BitmapEvaluator.evaluateResult(
            frame: RecallFrame(filterChain: [], ordering: .byEventTimeAsc),
            drawers: rows, store: estate.store)
        #expect(storage.probe.reads == [Set([stored[0].id.lowercased(), stored[1].id.lowercased()])])
        #expect(result.rows.map(\.id) == [stored[1].id, stored[0].id, stored[2].id, stored[3].id, stored[4].id])
        #expect(result.rows.prefix(2).allSatisfy { $0.content.utf8.isEmpty })
        #expect(result.withheldBySensitivity == 1)

        storage.probe.start()
        let room = try await BitmapEvaluator.evaluateResult(
            frame: RecallFrame(filterChain: [], ordering: .byRoomAsc),
            drawers: rows, store: estate.store)
        #expect(storage.probe.reads.isEmpty)
        #expect(room.withheldBySensitivity == result.withheldBySensitivity)
    }

    @Test func tieReadErrorPropagates() async throws {
        let (estate, storage, stored) = try await tieFixture()
        storage.probe.start(fail: true)
        await #expect(throws: TieReadError.injected) {
            try await BitmapEvaluator.evaluateResult(
                frame: RecallFrame(filterChain: [], ordering: .byEventTimeAsc),
                drawers: [stored[0].contentCleared, stored[1].contentCleared], store: estate.store)
        }
        #expect(storage.probe.reads.count == 1)
        storage.probe.start(fail: true)
        let stream = await estate.recall(RecallFrame(filterChain: [], hydrationLevel: .structured,
                                                     ordering: .byEventTimeAsc), now: TestInstant.now)
        #expect(stream.degradedStages.contains("locus.bitmapEval.failed"))
        #expect(storage.probe.reads.count == 1)
    }

    @Test func absentTiedRowSortsOnHeldContent() async throws {
        let storage = TieReadStorage(TestStorage.sqlite(TestStorage.tempURL()))
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let rows = [drawer("z-id", ""), drawer("a-id", "")]
        for (ordering, expected) in [(Ordering.byEventTimeAsc, ["a-id", "z-id"]),
                                     (Ordering.byEventTimeDesc, ["z-id", "a-id"])] {
            storage.probe.start()
            let result = try await BitmapEvaluator.evaluateResult(
                frame: RecallFrame(filterChain: [], ordering: ordering), drawers: rows, store: store)
            #expect(result.rows.map(\.id) == expected)
            #expect(result.rows.allSatisfy { $0.content.utf8.isEmpty })
            #expect(storage.probe.reads == [Set(["a-id", "z-id"])])
        }
    }
}
