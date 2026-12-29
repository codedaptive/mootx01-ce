// codechi:test zut
import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

struct PreferredDrawersCase: Sendable, CustomTestStringConvertible {
    enum Outcome: Equatable, Sendable {
        case content(String)
        case corrupt(LocusKitError)
        case missing
    }

    let testDescription: String
    let stored: [String: String]
    var corrupt: [String] = []
    let expected: [String: Outcome]

    static let badLineage = Outcome.corrupt(
        .corruptStoredValue(table: "drawers", column: "lineageID", storedText: "not-a-uuid"))

    static let all: [PreferredDrawersCase] = [
        .init(testDescription: "exact caller spelling wins over upper and lower copies",
              stored: [vectorLower: "lower", vectorUpper: "upper", vectorMixed: "mixed"],
              expected: [vectorMixed: .content("mixed"), vectorLower: .content("lower")]),
        .init(testDescription: "upper wins over lower for a third spelling",
              stored: [vectorLower: "lower", vectorUpper: "upper"],
              expected: [vectorMixed: .content("upper")]),
        .init(testDescription: "a missing id has no entry",
              stored: [vectorUpper: "upper"],
              expected: [vectorUpper: .content("upper"), secondUpper: .missing]),
        .init(testDescription: "a corrupt non-preferred copy does not fail the id",
              stored: [vectorLower: "lower", vectorUpper: "upper"], corrupt: [vectorLower],
              expected: [vectorUpper: .content("upper")]),
        .init(testDescription: "a corrupt preferred copy fails only its own id",
              stored: [vectorLower: "lower", vectorUpper: "upper", secondUpper: "second"], corrupt: [vectorUpper],
              expected: [vectorUpper: badLineage, secondUpper: .content("second")]),
    ]
}

@Suite struct DrawerStorePreferredDrawersTests {
    @Test(arguments: PreferredDrawersCase.all)
    func preferredDrawersPicksOneCopyPerID(_ row: PreferredDrawersCase) async throws {
        let h = try await lookupHarness("InMemory")
        for (id, content) in row.stored {
            try await plantLookupDrawer(h, id: id, content: content)
        }
        for id in row.corrupt {
            try await setLookupColumn(h.base, "drawers", idColumn: "id", id: id, "lineageID", .text("not-a-uuid"))
        }
        let drawers = try await h.store.preferredDrawers(ids: Array(row.expected.keys))
        for (id, expected) in row.expected {
            let actual: PreferredDrawersCase.Outcome
            switch drawers[Data(id.utf8)] {
            case .success(let drawer)?: actual = .content(drawer.content)
            case .failure(let error)?: actual = .corrupt(try #require(error as? LocusKitError))
            case nil: actual = .missing
            }
            #expect(actual == expected, "\(row.testDescription): \(id)")
        }
    }
}
