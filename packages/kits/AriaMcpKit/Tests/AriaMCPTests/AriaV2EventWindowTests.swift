// AriaV2EventWindowTests.swift
//
// `start_date` / `end_date` are universal front-door
// arguments. The door strips them before any operation decodes, the
// row-returning operations AND them into their frame as an event-time
// window before the fetch, and a malformed or inverted bound is an
// invalid_argument error on those operations.

import CryptoKit
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

@Suite("ARIA v2 start_date / end_date window")
struct AriaV2EventWindowTests {

    private func makeDispatcher() async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "event-window-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle)
    }

    private func data(_ result: JSONValue) -> [String: JSONValue] {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue ?? [:]
    }

    private func isError(_ result: JSONValue) -> Bool {
        result.objectValue?["isError"]?.boolValue ?? false
    }

    private func file(_ dispatcher: ToolDispatcher, _ content: String, eventTime: String) async throws -> String {
        let result = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
            "content": .string(content), "subject": .string(content),
            "location": .string("window-tests"), "wing": .string("Event Window Tests"),
            "event_time": .string(eventTime), "impatient": .bool(true),
        ]))
        #expect(!isError(result), "filing must succeed: \(result)")
        return data(result)["memory_id"]?.stringValue ?? ""
    }

    private func searchIDs(_ dispatcher: ToolDispatcher, _ extra: [String: JSONValue]) async throws -> (ids: Set<String>, result: JSONValue) {
        var args: [String: JSONValue] = ["query": .string("window probe"), "limit": .integer(10)]
        args.merge(extra) { _, new in new }
        let result = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object(args))
        let ids = Set(data(result)["results"]?.arrayValue?.compactMap { $0.objectValue?["memory_id"]?.stringValue } ?? [])
        return (ids, result)
    }

    @Test("the window parses dates, instants and open ends, and rejects the rest")
    func parsing() {
        let day = AriaV2EventWindow.parse(start: .string("2024-06-01"), end: .string("2024-06-01"))
        guard case .window(let window) = day else { Issue.record("expected a window: \(day)"); return }
        #expect(window.contains(AriaV2EventWindow.parseBound("2024-06-01T00:00:00Z", endOfDay: false)!))
        #expect(window.contains(AriaV2EventWindow.parseBound("2024-06-01T23:59:59Z", endOfDay: false)!))
        #expect(!window.contains(AriaV2EventWindow.parseBound("2024-06-02T00:00:00Z", endOfDay: false)!))
        #expect(window.filters.count == 2)

        guard case .window(let open) = AriaV2EventWindow.parse(start: nil, end: .string("2020-01-01T12:00:00.500Z")) else {
            Issue.record("an end alone is a window"); return
        }
        #expect(open.start == nil && open.filters.count == 1)
        #expect(AriaV2EventWindow.parse(start: nil, end: nil) == .absent)
        guard case .invalid(let path, _) = AriaV2EventWindow.parse(start: .string("June 2024"), end: nil) else {
            Issue.record("a malformed start is invalid"); return
        }
        #expect(path == "start_date")
        guard case .invalid(let inverted, _) = AriaV2EventWindow.parse(start: .string("2024-06-02"), end: .string("2024-06-01")) else {
            Issue.record("inverted bounds are invalid"); return
        }
        #expect(inverted == "start_date")
    }

    @Test("both keys are stripped at the door on every operation")
    func strippedBeforeDecode() async throws {
        let dispatcher = try await makeDispatcher()
        for name in ["moot_memory_search", "moot_memory_list", "moot_fact_search", "moot_estate_status", "moot_recall_precise"] {
            var args: [String: JSONValue] = ["start_date": .string("2024-01-01"), "end_date": .string("2024-12-31")]
            switch name {
            case "moot_memory_search", "moot_recall_precise": args["query"] = .string("anything at all")
            case "moot_memory_list": args["wing"] = .string("Event Window Tests")
            case "moot_fact_search": args["query"] = .string("anything")
            default: break
            }
            let result = try await dispatcher.dispatch(name: name, arguments: .object(args))
            let text = result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
            #expect(!text.contains("start_date") || !text.lowercased().contains("unknown"), "\(name): the keys must not reach the decoder: \(result)")
        }
    }

    @Test("search, list and fact search keep only rows whose event time is inside the window")
    func windowFiltersRows() async throws {
        let dispatcher = try await makeDispatcher()
        let older = try await file(dispatcher, "window probe older", eventTime: "2020-01-15T10:00:00Z")
        let newer = try await file(dispatcher, "window probe newer", eventTime: "2024-06-01T10:00:00Z")

        let all = try await searchIDs(dispatcher, [:])
        #expect(all.ids == [older, newer], "\(all.result)")
        let sinceStart = try await searchIDs(dispatcher, ["start_date": .string("2022-01-01")])
        #expect(sinceStart.ids == [newer], "\(sinceStart.result)")
        let untilEnd = try await searchIDs(dispatcher, ["end_date": .string("2021-01-01")])
        #expect(untilEnd.ids == [older], "\(untilEnd.result)")
        let exactDay = try await searchIDs(dispatcher, ["start_date": .string("2024-06-01"), "end_date": .string("2024-06-01")])
        #expect(exactDay.ids == [newer], "\(exactDay.result)")

        let unwindowed = try await dispatcher.dispatch(name: "moot_memory_list", arguments: .object([
            "wing": .string("Event Window Tests"),
        ]))
        let unwindowedIDs = Set(data(unwindowed)["memories"]?.arrayValue?.compactMap { $0.objectValue?["memory_id"]?.stringValue } ?? [])
        #expect(unwindowedIDs == [older, newer], "\(unwindowed)")
        let listed = try await dispatcher.dispatch(name: "moot_memory_list", arguments: .object([
            "wing": .string("Event Window Tests"), "start_date": .string("2022-01-01"),
        ]))
        let listedIDs = Set(data(listed)["memories"]?.arrayValue?.compactMap { $0.objectValue?["memory_id"]?.stringValue } ?? [])
        #expect(listedIDs == [newer], "\(listed)")

        for (time, object) in [("2020-01-15T10:00:00Z", "older"), ("2024-06-01T10:00:00Z", "newer")] {
            let filed = try await dispatcher.dispatch(name: "moot_file_fact", arguments: .object([
                "subject": .string("window probe"), "predicate": .string("is"), "object": .string(object),
                "event_time": .string(time),
            ]))
            #expect(!isError(filed), "\(filed)")
        }
        let facts = try await dispatcher.dispatch(name: "moot_fact_search", arguments: .object([
            "subject": .string("window probe"), "start_date": .string("2022-01-01"),
        ]))
        let objects = data(facts)["facts"]?.arrayValue?.compactMap { $0.objectValue?["object"]?.stringValue } ?? []
        #expect(objects == ["newer"], "\(facts)")
    }

    @Test("a malformed or inverted bound is an invalid_argument error on a row-returning operation and ignored by a write")
    func malformedBounds() async throws {
        let dispatcher = try await makeDispatcher()
        let malformed = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object([
            "query": .string("window probe"), "start_date": .string("June 2024"),
        ]))
        let malformedText = "\(malformed)"
        #expect(malformedText.contains("invalid_argument") || malformedText.contains("start_date"), "\(malformed)")
        #expect(data(malformed)["results"] == nil, "\(malformed)")

        let inverted = try await dispatcher.dispatch(name: "moot_memory_search", arguments: .object([
            "query": .string("window probe"), "start_date": .string("2024-06-02"), "end_date": .string("2024-06-01"),
        ]))
        #expect(data(inverted)["results"] == nil, "\(inverted)")

        let filed = try await dispatcher.dispatch(name: "moot_file_memory", arguments: .object([
            "content": .string("window probe write"), "subject": .string("window probe write"),
            "location": .string("Projects/window"), "start_date": .string("June 2024"),
        ]))
        #expect(!isError(filed), "a write ignores the window: \(filed)")
    }

    /// A canonical `moot_fact_search` / `moot_fact_timeline` query (canonical
    /// arguments such as `source_states`) honours the window through the
    /// dispatcher and the first-party backend: only facts whose event time is
    /// inside it come back. Two canonical facts are seeded on two filed
    /// memories, one in 2020 and one in 2024.
    @Test("canonical fact queries honour the window")
    func canonicalFactQueriesHonourTheWindow() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "event-window-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        let older = try await file(dispatcher, "Ann lives in Lisbon.", eventTime: "2020-01-15T10:00:00Z")
        let newer = try await file(dispatcher, "Ann lives in Porto.", eventTime: "2024-06-01T10:00:00Z")
        let store = try await DrawerStore(storage: storage, now: pinnedCaptureInstant)
        try await storage.open(schema: FactCanonicalValueStore.schemaDeclaration)
        for (memory, city, filedAt) in [(older, "Lisbon", 1_579_082_400.0), (newer, "Porto", 1_717_236_000.0)] {
            // memory_id is the lowercase wire form; the store keys the drawer by its stored identity.
            let drawer = try #require(try await store.allDrawers().first {
                UUID(uuidString: $0.id) == UUID(uuidString: memory) || $0.id == memory })
            let digest = SHA256.hash(data: Data(drawer.content.utf8)).map { String(format: "%02x", $0) }.joined()
            let fact = KGFact(id: "canonical-\(city)", subject: "Ann", predicate: "lives_in", object: city,
                              sourceDrawerID: drawer.id, evidenceQuote: drawer.content, sourceDigest: digest,
                              filedAt: Date(timeIntervalSince1970: filedAt))
            try await store.addKGFact(fact)
            try await FactCanonicalValueStore.insert(KGFactCanonicalValue(
                catalogID: "fact-shapes-development-v1",
                catalogDigest: "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec",
                shapeID: "location", predicateID: "lives_in", valueType: .text, normalizedValue: city,
                temporalPrecision: nil, assertionKind: .asserted, polarity: .positive, modality: .factual,
                attribution: nil, payloadVersion: 1), factID: fact.id, rowStore: storage.rowStore)
        }
        func objects(_ name: String, _ extra: [String: JSONValue]) async throws -> [String] {
            var args: [String: JSONValue] = ["source_states": .array([.string("current")]), "predicates": .array([.string("lives_in")])]
            args.merge(extra) { _, new in new }
            let result = try await dispatcher.dispatch(name: name, arguments: .object(args))
            #expect(!isError(result), "\(result)")
            return (data(result)["facts"]?.arrayValue?.compactMap { $0.objectValue?["object"]?.stringValue } ?? []).sorted()
        }
        #expect(try await objects("moot_fact_search", [:]) == ["Lisbon", "Porto"], "both facts without a window")
        #expect(try await objects("moot_fact_search", ["start_date": .string("2022-01-01")]) == ["Porto"])
        #expect(try await objects("moot_fact_search", ["end_date": .string("2021-01-01")]) == ["Lisbon"])
        #expect(try await objects("moot_fact_timeline", ["subject": .string("Ann"), "start_date": .string("2024-06-01"),
                                                          "end_date": .string("2024-06-01")]) == ["Porto"])
    }
}
