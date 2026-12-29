import Foundation
import GeniusLocusKit
import ServingLib
import Testing
@testable import AriaMCP

private struct BodyFailure: Error {}

private let leftAt = Date(timeIntervalSince1970: 1_700_000_000.123)

@Suite struct HoldingForegroundGateTests {
    enum Outcome: Equatable, Sendable { case returns, fails, cancels }

    @Test(arguments: [
        ("tools/call", JSONValue.object(["name": .string("moot_fact_search")]), true, .returns, true, leftAt),
        ("tools/call", JSONValue.object(["name": .string("moot_dream")]), true, .returns, false, nil),
        ("ping", nil, true, .returns, false, nil),
        ("tools/call", JSONValue.object(["name": .string("moot_fact_search")]), false, .returns, false, nil),
        ("tools/call", JSONValue.object(["name": .string("moot_fact_search")]), true, .fails, true, leftAt),
        ("tools/call", JSONValue.object(["name": .string("moot_fact_search")]), true, .cancels, true, leftAt),
    ] as [(String, JSONValue?, Bool, Outcome, Bool, Date?)])
    func holdingForegroundGateRows(row: (String, JSONValue?, Bool, Outcome, Bool, Date?)) async throws {
        let (method, params, passesGate, outcome, busyInBody, expectedLeftAt) = row
        let gate = ForegroundGate()
        var observed: Bool?
        do {
            let value = try await holdingForegroundGate(
                passesGate ? gate : nil, method: method, params: params,
                now: { Date(timeIntervalSince1970: 1_700_000_000.123) }
            ) {
                observed = gate.isBusy
                if outcome == .fails { throw BodyFailure() }
                if outcome == .cancels {
                    withUnsafeCurrentTask { $0?.cancel() }
                    try Task.checkCancellation()
                }
                return 7
            }
            #expect(outcome == .returns)
            #expect(value == 7)
        } catch is BodyFailure {
            #expect(outcome == .fails)
        } catch is CancellationError {
            #expect(outcome == .cancels)
        }
        #expect(observed == busyInBody)
        #expect(gate.isBusy == false)
        #expect(gate.lastLeftAt == expectedLeftAt)
    }
}
