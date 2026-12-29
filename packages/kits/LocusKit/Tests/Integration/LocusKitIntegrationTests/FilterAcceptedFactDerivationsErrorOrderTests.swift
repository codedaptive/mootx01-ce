import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

private enum ErrorOrderCase: String, CaseIterable {
    case sourceThrowsFirst
    case corruptFirst
    case sourceAnswersFirst
    case noSource
}

private enum ObservedFailure: Equatable {
    case acceptance(AcceptanceFailure)
    case corrupt(table: String, column: String, text: String)
    case unexpected(String)
    case noError
}

@Suite("FilterAcceptedFactDerivationsErrorOrder", .scratchDirectory)
struct FilterAcceptedFactDerivationsErrorOrderTests {
    @Test("errors follow fact order", arguments: ErrorOrderCase.allCases)
    fileprivate func errorOrder(testCase: ErrorOrderCase) async throws {
        let fixture = try await BatchFixture.make()
        let healthy = try await fixture.drawer("healthy source")
        let corrupt = try await fixture.drawer("corrupt source")
        let firstIsCorrupt = testCase == .corruptFirst || testCase == .noSource
        let first = try await fixture.fact("first", source: firstIsCorrupt ? corrupt : healthy, work: "work-1")
        var facts = [first]
        if testCase != .noSource {
            facts.append(try await fixture.fact("second", source: firstIsCorrupt ? healthy : corrupt, work: "work-2"))
        }
        try await fixture.update("drawers", id: corrupt.id, values: ["lineageID": .text("not-a-uuid")])
        let source = ThrowingAcceptanceSource(failingDigest: testCase == .sourceThrowsFirst ? "work-1" : "work-2")
        if testCase != .noSource { _ = await fixture.store.installFactDerivationAcceptanceSource(source) }

        func failure(_ operation: () async throws -> [KGFact]) async -> ObservedFailure {
            do {
                _ = try await operation()
                return .noError
            } catch let error as AcceptanceFailure {
                return .acceptance(error)
            } catch LocusKitError.corruptStoredValue(let table, let column, let text) {
                return .corrupt(table: table, column: column, text: text)
            } catch {
                return .unexpected(String(reflecting: error))
            }
        }

        let expected: ObservedFailure = testCase == .sourceThrowsFirst
            ? .acceptance(.rejected("work-1"))
            : .corrupt(table: "drawers", column: "lineageID", text: "not-a-uuid")
        let oracle = await failure {
            try await fixture.store.perFactOracle(facts, acceptanceSource: testCase == .noSource ? nil : source)
        }
        let actual = await failure { try await fixture.store.filterAcceptedFactDerivations(facts) }
        #expect(oracle == expected)
        #expect(actual == expected)
        #expect(actual == oracle)
    }
}
