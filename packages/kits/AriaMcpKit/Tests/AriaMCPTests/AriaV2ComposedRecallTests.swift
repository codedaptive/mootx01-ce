import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// `moot_recall_composed` on the selected v2 dispatcher: the argument grammar
/// over the shared vectors (`Tests/Conformance/aria_v2_composed_recall_arguments.json`,
/// every decode and every refusal path the Rust port reads too), and one
/// estate driven end to end: a profile memory with three sessions a month
/// apart answering it (`responds_to`), walked from the profile, split by time
/// gap, picked `trace` and `latest`, bounded by `end_date`. The recipe's
/// operator behaviour is gated in CognitionKit (`ComposedRecallTests`).
@Suite("ARIA v2 composed recall", .serialized)
struct AriaV2ComposedRecallTests {
    private static let vectors: JSONValue = {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/aria_v2_composed_recall_arguments.json")
        return try! JSONValue.parse(Data(contentsOf: url))
    }()

    private func makeDispatcher() async throws -> (ToolDispatcher, GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-composed-recall")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (ToolDispatcher(kit: kit, handle: handle), kit, handle)
    }

    @Test("every shared decode case reaches the configuration the recipe's own decoder reads")
    func sharedDecodes() throws {
        let cases = try #require(Self.vectors.objectValue?["decodes"]?.arrayValue)
        #expect(cases.count == 4)
        for item in cases {
            let object = try #require(item.objectValue)
            let name = object["name"]?.stringValue ?? "?"
            let request = try AriaV2RecallLensRequest(tool: "moot_recall_composed", arguments: try #require(object["arguments"]))
            let decoded = try AriaV2ComposedRecallArguments.config(request.arguments)
            let expected = try JSONDecoder().decode(
                ComposedRecallConfig.self, from: try #require(object["config"]).encoded())
            #expect(decoded == expected, "\(name)")
        }
    }

    @Test("every shared refusal is an invalid-params fault naming its path")
    func sharedRefusals() throws {
        let cases = try #require(Self.vectors.objectValue?["refusals"]?.arrayValue)
        #expect(cases.count == 37)
        for item in cases {
            let object = try #require(item.objectValue)
            let name = object["name"]?.stringValue ?? "?"
            // The shared vector names the argument path; the fault carries it as
            // JSONPath.
            let path = "$." + (try #require(object["path"]?.stringValue))
            do {
                _ = try AriaV2RecallLensRequest(tool: "moot_recall_composed", arguments: try #require(object["arguments"]))
                Issue.record("\(name): admitted, expected a refusal at \(path)")
            } catch let error as JSONRPCError {
                #expect(error.code == -32602, "\(name)")
                #expect(error.data?.objectValue?["path"]?.stringValue == path, "\(name): \(error.message)")
            }
        }
    }

    /// Files one memory in the test wing at `eventTime` and returns its id.
    private func file(_ dispatcher: ToolDispatcher, _ content: String, eventTime: String) async throws -> String {
        let result = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
            "content": .string(content), "subject": .string(String(content.prefix(40))),
            "location": .string("composed"), "wing": .string("Composed Recall Tests"),
            "event_time": .string(eventTime), "impatient": .bool(true),
        ]))
        #expect(result.objectValue?["isError"]?.boolValue != true, "filing must succeed: \(result)")
        return try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?
            .objectValue?["memory_id"]?.stringValue)
    }

    /// The profile and its three sessions, each session `responds_to` the
    /// profile. Returns the profile id (canonical lowercase, as the door
    /// reports it) and the session bodies oldest first.
    private func seed(_ dispatcher: ToolDispatcher) async throws -> (profile: String, sessions: [String]) {
        let profile = try await file(dispatcher, "Profile of Dana. Dana runs most mornings.", eventTime: "2024-01-01T09:00:00Z")
        let sessions = [
            ("Dana prefers road shoes for running. She buys them in pairs.", "2024-02-01T10:00:00Z"),
            ("Dana switched to trail shoes for running. The road pair is retired.", "2024-03-01T10:00:00Z"),
            ("Dana now runs barefoot on grass. No shoes at all this spring.", "2024-04-01T10:00:00Z"),
        ]
        for (body, time) in sessions {
            let session = try await file(dispatcher, body, eventTime: time)
            let link = try await dispatcher.dispatch(name: "moot_link_memories", arguments: .object([
                "from_id": .string(session), "to_id": .string(profile), "relationship": .string("responds_to"),
            ]))
            #expect(link.objectValue?["isError"]?.boolValue != true, "link must succeed: \(link)")
        }
        return (profile, sessions.map(\.0))
    }

    private func composed(_ dispatcher: ToolDispatcher, anchor: String, pick: String, limit: Int,
                          extra: [String: JSONValue] = [:]) async throws -> JSONValue {
        var arguments: [String: JSONValue] = [
            "query": .string("what shoes does Dana run in"),
            "gather": .array([.object(["chain": .object([
                "anchor_memory_id": .string(anchor), "kinds": .array([.string("responds_to")]),
                "direction": .string("incoming"), "depth": .integer(1),
            ])])]),
            "sequence": .object(["key": .string("event_time"), "split": .object(["time_gap": .integer(43_200)])]),
            "select": .object(["pick": .string(pick)]),
            "limit": .integer(Int64(limit)),
        ]
        arguments.merge(extra) { _, new in new }
        return try await dispatcher.dispatch(name: "moot_recall_composed", arguments: .object(arguments))
    }

    private func rows(_ result: JSONValue) -> [[String: JSONValue]] {
        (result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["results"]?.arrayValue ?? [])
            .compactMap(\.objectValue)
    }

    private func stages(_ result: JSONValue) -> [String: JSONValue] {
        result.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["composed"]?.objectValue ?? [:]
    }

    @Test("trace walks the profile's sessions and returns every unit oldest first, bodies whole")
    func trace() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let (profile, sessions) = try await seed(dispatcher)
        let result = try await composed(dispatcher, anchor: profile.lowercased(), pick: "trace", limit: 5)
        let structured = try #require(result.objectValue?["structuredContent"]?.objectValue)
        #expect(structured["tool"] == .string("moot_recall_composed"))
        let returned = rows(result)
        #expect(returned.map { $0["bestSpan"]?.stringValue } == sessions.map(Optional.some))
        #expect(returned.map { $0["unit"] } == [.integer(0), .integer(1), .integer(2)])
        for row in returned {
            #expect(row["retrievalSource"] == .string("composed"))
            #expect(row["scores"] == .object([:]), "no signal requested, no column")
            #expect(row["replacedBy"] == nil)
        }
        #expect(stages(result) == [
            "gathered": .integer(3), "bounded": .integer(3), "units": .integer(3),
            "afterThreshold": .integer(3), "picked": .integer(3),
            "absentSignals": .array([]), "cut": .array([]),
        ])
        let text = result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        #expect(text.contains("Returned 3 composed recall result(s)."), "\(text)")
    }

    @Test("latest returns the newest session, and end_date is the as-of bound")
    func latestAsOf() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let (profile, sessions) = try await seed(dispatcher)
        let latest = try await composed(dispatcher, anchor: profile, pick: "latest", limit: 1)
        #expect(rows(latest).map { $0["bestSpan"]?.stringValue } == [sessions[2]])
        let asOf = try await composed(dispatcher, anchor: profile, pick: "latest", limit: 1,
                                      extra: ["end_date": .string("2024-03-15")])
        #expect(rows(asOf).map { $0["bestSpan"]?.stringValue } == [sessions[1]])
        #expect(stages(asOf)["bounded"] == .integer(2), "the later session is outside the bound")
        let budgeted = try await composed(dispatcher, anchor: profile, pick: "latest", limit: 1,
                                          extra: ["unit_budget_chars": .integer(10)])
        #expect(rows(budgeted).isEmpty, "the only member does not fit the budget")
        let cut = stages(budgeted)["cut"]?.arrayValue ?? []
        #expect(cut.count == 1 && cut.first?.objectValue?["unit"] == .integer(0))
    }

    @Test("a time_window threshold without end_date is refused naming select.thresholds")
    func timeWindowNeedsEndDate() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        let (profile, _) = try await seed(dispatcher)
        do {
            let result = try await composed(dispatcher, anchor: profile, pick: "latest", limit: 1, extra: [
                "select": .object(["thresholds": .array([.object(["time_window": .integer(86_400)])]), "pick": .string("latest")]),
            ])
            // A refusal raised by the run reaches the caller as an
            // invalid_argument envelope whose message names the argument.
            let error = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
            #expect(result.objectValue?["isError"]?.boolValue == true, "\(result)")
            #expect(error?["code"] == .string("invalid_argument"), "\(result)")
            #expect(error?["message"]?.stringValue?.contains("'select.thresholds'") == true, "\(result)")
        } catch let error as JSONRPCError {
            #expect(error.code == -32602)
            #expect(error.data?.objectValue?["path"]?.stringValue == "select.thresholds")
        }
    }
}
