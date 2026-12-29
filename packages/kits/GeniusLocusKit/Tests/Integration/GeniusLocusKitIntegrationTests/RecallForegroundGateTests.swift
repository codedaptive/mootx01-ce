import GeniusLocusKitTestSupport
import os
import Testing
@testable import GeniusLocusKit

@Suite("Recall foreground gate")
struct RecallForegroundGateTests {
    @Test("recall holds the foreground gate only in the client form")
    func recallHoldsTheForegroundGateOnlyInTheClientForm() async throws {
        let (kit, handle) = try await openBareEstate()
        let observed = OSAllocatedUnfairLock<[Bool]>(initialState: [])
        try await ForegroundGate.$kgFactReadProbe.withValue({ busy in observed.withLock { $0.append(busy) } }) {
            _ = try await kit.recallKGFacts(handle)
            _ = try await kit.recallKGFactsBackground(handle)
        }
        let reads = observed.withLock { $0 }
        let rows: [(String, Bool?, Bool?)] = [
            ("the client form reads with the gate busy", reads.first, true),
            ("the background form reads with the gate idle", reads.dropFirst().first, false),
            ("the client form releases the gate when it returns", kit.foregroundGate.isBusy, false),
        ]
        #expect(reads.count == 2)
        for (row, busy, expected) in rows {
            #expect(busy == expected, Comment(rawValue: row))
        }
    }
}
