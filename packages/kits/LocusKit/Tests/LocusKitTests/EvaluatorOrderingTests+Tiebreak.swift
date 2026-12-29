import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import LocusKit

extension EvaluatorOrderingTests {
    private func ordered(_ drawers: [Drawer], _ ordering: Ordering, store: DrawerStore,
                         nodeNames: [String: (wing: String, room: String)] = [:]) async throws -> [String] {
        try await BitmapEvaluator.evaluate(
            frame: RecallFrame(filterChain: [], ordering: ordering),
            drawers: drawers, store: store, nodeNames: nodeNames
        ).map(\.id)
    }

    @Test func orderByEventTimeDescTiebreakByContentThenId() async throws {
        let (store, _) = try await TestStorage.makeStore()
        let rows = [drawer("z-id", "alpha"), drawer("b-id", "beta"), drawer("a-id", "beta")]
        for input in [rows, Array(rows.reversed())] {
            let result = try await ordered(input, .byEventTimeDesc, store: store)
            #expect(result == ["b-id", "a-id", "z-id"])
        }
    }

    @Test func orderByEventTimeAscTiebreakByContentThenId() async throws {
        let (store, _) = try await TestStorage.makeStore()
        let rows = [drawer("z-id", "alpha"), drawer("b-id", "beta"), drawer("a-id", "beta")]
        for input in [rows, Array(rows.reversed())] {
            let result = try await ordered(input, .byEventTimeAsc, store: store)
            #expect(result == ["z-id", "a-id", "b-id"])
        }
    }

    @Test func eventTimeDescIsReverseOfAsc() async throws {
        let (store, _) = try await TestStorage.makeStore()
        let rows = [drawer("a-id", "beta"), drawer("z-id", "alpha"),
                    drawer("b-id", "beta"), drawer("c-id", "early", time: 1_699_999_999),
                    drawer("d-id", "late", time: 1_700_000_001)]
        let asc = try await ordered(rows, .byEventTimeAsc, store: store)
        let desc = try await ordered(rows, .byEventTimeDesc, store: store)
        #expect(asc == ["c-id", "z-id", "a-id", "b-id", "d-id"])
        #expect(desc == Array(asc.reversed()))
    }

    @Test func contentTiebreakComparesUTF8Bytes() async throws {
        let (store, _) = try await TestStorage.makeStore()
        let rows = [drawer("a-id", "\u{e9}"), drawer("b-id", "f"), drawer("z-id", "e\u{301}")]
        for input in [rows, Array(rows.reversed())] {
            let result = try await ordered(input, .byEventTimeAsc, store: store)
            #expect(result == ["z-id", "b-id", "a-id"])
        }
    }

    @Test func orderByEventTimeAscTiebreakById() async throws {
        let (store, _) = try await TestStorage.makeStore()
        let rows = [drawer("z-id", "same"), drawer("a-id", "same")]
        for input in [rows, Array(rows.reversed())] {
            let result = try await ordered(input, .byEventTimeAsc, store: store)
            #expect(result == ["a-id", "z-id"])
        }
    }

    @Test func orderByRoomAscTiebreakById() async throws {
        let (store, _) = try await TestStorage.makeStore()
        let rows = [drawer("z-id", "same"), drawer("a-id", "same")]
        let names = ["room": (wing: "wing", room: "same")]
        for input in [rows, Array(rows.reversed())] {
            let result = try await ordered(input, .byRoomAsc, store: store, nodeNames: names)
            #expect(result == ["a-id", "z-id"])
        }
    }

    @Test func roomOrderComparesUTF8Bytes() async throws {
        let (store, _) = try await TestStorage.makeStore()
        let rows = [drawer("a-id", "same", parent: "nfc"),
                    drawer("b-id", "same", parent: "f"),
                    drawer("z-id", "same", parent: "nfd")]
        let names = ["nfc": (wing: "wing", room: "\u{e9}"),
                     "f": (wing: "wing", room: "f"),
                     "nfd": (wing: "wing", room: "e\u{301}")]
        for input in [rows, Array(rows.reversed())] {
            let result = try await ordered(input, .byRoomAsc, store: store, nodeNames: names)
            #expect(result == ["z-id", "b-id", "a-id"])
        }
    }
}
