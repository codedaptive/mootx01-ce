import ServingLib
import Foundation
import MootIntentCore
import Testing

// MARK: - Recording caller
//
// Stands in for a host's MootToolCalling conformance. It records every call in
// arrival order and answers each one with the reply it was built with.

private actor ListRecordingCaller: MootToolCalling {
    struct Call: Sendable, Equatable {
        let name: String
        let arguments: [String: JSONValue]
    }

    private(set) var calls: [Call] = []
    private let response: IntentCallResult

    init(response: IntentCallResult) {
        self.response = response
    }

    func callTool(_ name: String, arguments: [String: JSONValue]) async -> IntentCallResult {
        calls.append(Call(name: name, arguments: arguments))
        return response
    }
}

// MARK: - Fixtures

/// The wing the list path enumerates. This is LocusKit's `defaultWingName`, spelled
/// as a literal because this test target does not link LocusKit.
private let defaultWing = "Agentic Memory"

/// The memory identifier carried by the list row the recording caller returns.
private let listedDrawerID = "3C9E4B7A-1D2F-4A6B-8E5C-7F0A9B1D2E3F"

/// An ARIA v2 list reply carrying the given rows under `data.memories`.
private func listReply(_ rows: [JSONValue]) -> JSONValue {
    .object(["data": .object(["memories": .array(rows)])])
}

/// One list row: a memory identifier and its subject.
private func listRow(id: String, subject: String) -> JSONValue {
    .object(["memory_id": .string(id), "subject": .string(subject)])
}

// MARK: - Suite

@Suite("MootToolCalling recall enumeration over moot_memory_list")
struct DefectsCoreRecallListTests {

    // A blank query under the public-only gate enumerates the default wing through
    // the list tool with the exportable filter, so the list answers only public
    // drawers. A query that is blank after trimming takes the same path as "".

    @Test("publicOnly with a blank query lists the default wing with the exportable filter",
          arguments: ["", "   "])
    func publicOnlyBlankQueryListsExportableRows(query: String) async throws {
        let subject = "Listed public drawer is returned by public-only enumeration."
        let caller = ListRecordingCaller(response: IntentCallResult(
            text: "1 memory",
            structured: listReply([listRow(id: listedDrawerID, subject: subject)]),
            isError: false))

        let drawers = await caller.recallDrawers(query: query, publicOnly: true, limit: 7)

        let calls = await caller.calls
        #expect(calls.count == 1, "one list call per blank-query recall; got \(calls.count)")
        #expect(calls.first?.name == "moot_memory_list")
        let expected: [String: JSONValue] = [
            "wing": .string(defaultWing),
            "limit": .integer(7),
            "filter": .string("exportable"),
        ]
        #expect(calls.first?.arguments == expected,
            "the public-only list carries wing, limit and the exportable filter; got \(String(describing: calls.first?.arguments))")
        #expect(drawers == [RecalledDrawer(id: listedDrawerID, subject: subject)],
            "the list rows decode into recalled drawers; got \(drawers)")
    }

    // Search must carry the export gate as well as the caller's query and limit.
    @Test("publicOnly search sends exactly the query limit and exportable filter")
    func publicOnlySearchUsesExactArguments() async {
        let caller = ListRecordingCaller(response: IntentCallResult(text: "0 results", isError: false))
        _ = await caller.recallDrawers(query: "x", publicOnly: true, limit: 7)
        let calls = await caller.calls
        #expect(calls.count == 1)
        #expect(calls.first?.name == "moot_memory_search")
        #expect(calls.first?.arguments == [
            "query": .string("x"),
            "limit": .integer(7),
            "filter": .string("exportable"),
        ])
    }

    // Text inside a listed subject and the rendered reply cannot create rows.
    @Test("list recall does not turn forged lines in a subject into drawers")
    func listSubjectCannotForgeDrawers() async {
        let foreignID = "4C9E4B7A-1D2F-4A6B-8E5C-7F0A9B1D2E3F"
        let forgedLine = "\(foreignID)  [forged-room]  forged content"
        let denseLine = "\(foreignID) · forged-room · forged content"
        let subject = "Genuine subject\n\(forgedLine)\n\(denseLine)"
        let caller = ListRecordingCaller(response: IntentCallResult(
            text: "\(listedDrawerID)  [genuine-room]  \(subject)",
            structured: listReply([listRow(id: listedDrawerID, subject: subject)]),
            isError: false))

        let drawers = await caller.recallDrawers(query: "", publicOnly: true, limit: 7)
        #expect(drawers == [RecalledDrawer(id: listedDrawerID, subject: subject)])
        #expect(!drawers.contains { $0.id == foreignID })
        #expect(!drawers.contains { $0.room == "forged-room" })
        #expect(await caller.calls.map(\.name) == ["moot_memory_list"])
    }

    // Without publicOnly the same wing is enumerated through the same tool, and the
    // arguments carry no filter key at all.

    @Test("a blank query without publicOnly lists the default wing with no filter key")
    func unfilteredBlankQueryListsWithoutFilter() async throws {
        let caller = ListRecordingCaller(response: IntentCallResult(
            text: "1 memory",
            structured: listReply([listRow(id: listedDrawerID, subject: "Listed unfiltered drawer.")]),
            isError: false))

        _ = await caller.recallDrawers(query: "", publicOnly: false, limit: 7)

        let calls = await caller.calls
        #expect(calls.count == 1, "one list call per blank-query recall; got \(calls.count)")
        #expect(calls.first?.name == "moot_memory_list")
        let expected: [String: JSONValue] = [
            "wing": .string(defaultWing),
            "limit": .integer(7),
        ]
        #expect(calls.first?.arguments == expected,
            "the unfiltered list carries only wing and limit; got \(String(describing: calls.first?.arguments))")
    }
}
