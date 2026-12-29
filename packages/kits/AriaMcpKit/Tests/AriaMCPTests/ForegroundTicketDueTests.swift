import ServingLib
import Testing
@testable import AriaMCP

@Suite struct ForegroundTicketDueTests {
    @Test(arguments: [
        ("tools/call", JSONValue.object(["name": .string("moot_memory_search")]), true),
        ("tools/call", JSONValue.object(["name": .string("moot_fact_search")]), true),
        ("tools/call", nil, true),
        ("tools/call", JSONValue.object([:]), true),
        ("initialize", nil, false),
        ("ping", nil, false),
        ("tools/list", nil, false),
    ] as [(String, JSONValue?, Bool)])
    func toolsCallHoldsGate(row: (String, JSONValue?, Bool)) {
        #expect(foregroundTicketDue(method: row.0, params: row.1) == row.2)
    }

    @Test(arguments: ["moot_dream", "moot_reindex"])
    func requestedDutyDoesNotHoldTicket(name: String) {
        #expect(!foregroundTicketDue(method: "tools/call", params: .object(["name": .string(name)])))
    }
}
