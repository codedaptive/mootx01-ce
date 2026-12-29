// AriaV2FactQualityLevelTests.swift
//
// The two fact quality level tools through the live v2 dispatcher.
// `moot_fact_quality_level_status` takes no argument and lists every fact kind
// with its level (90 when unset) and origin; a frozen serve answers it.
// `moot_fact_quality_level_set` takes a kind and a level, writes the estate's
// `fact_extraction.level.<kind>` row and reports it read back; an unknown kind
// or level is an invalid argument and writes nothing; a frozen serve refuses
// it.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

@Suite("ARIA v2 fact quality level tools", .serialized)
struct AriaV2FactQualityLevelTests {

    private func makeDispatcher(frozen: Bool = false, storage existing: InMemoryStorage? = nil)
        async throws -> (ToolDispatcher, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-fact-quality-level")
        let storage = existing ?? InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        if existing == nil { _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant) }
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        return (ToolDispatcher(kit: kit, handle: handle, posture: frozen ? .frozen : .live), storage)
    }

    private func levels(_ result: JSONValue) -> [JSONValue] {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue?["levels"]?.arrayValue ?? []
    }

    private func row(_ kind: String, _ level: String, _ origin: String) -> JSONValue {
        .object(["kind": .string(kind), "level": .string(level), "origin": .string(origin)])
    }

    private func text(_ result: JSONValue) -> String? {
        result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue
    }

    @Test("status lists every kind at 90 by default; set writes one kind and reports it read back")
    func statusAndSet() async throws {
        let (live, storage) = try await makeDispatcher()
        let shown = try await live.dispatch(name: "moot_fact_quality_level_status", arguments: .object([:]))
        #expect(levels(shown) == FactQualityLevelSetting.kinds.map { row($0, "90", "default") })
        #expect(text(shown)?.hasPrefix("Every fact kind is at 90 (default).") == true)

        let set = try await live.dispatch(name: "moot_fact_quality_level_set",
                                          arguments: .object(["kind": .string("age"), "level": .string("80")]))
        #expect(set.objectValue?["structuredContent"]?.objectValue?["data"] == .object(["origin": .string("setting")]))
        #expect(text(set)?.hasPrefix("Fact quality level saved (setting).") == true)
        #expect(try await EstatePreferenceTable(storage: storage).qualityLevelRows() == ["age": "80"])

        let after = try await live.dispatch(name: "moot_fact_quality_level_status", arguments: .object([:]))
        #expect(levels(after).first == row("age", "80", "setting"))
        #expect(levels(after).dropFirst().allSatisfy { $0.objectValue?["origin"] == .string("default") })
        #expect(text(after)?.hasPrefix("Every fact kind is at 90 (default) except: age 80.") == true)
    }

    @Test("an unknown kind or level, a missing or extra argument, and a status argument are invalid arguments; nothing is written")
    func invalidArguments() async throws {
        let (live, storage) = try await makeDispatcher()
        let cases: [(JSONValue, String)] = [
            (.object(["kind": .string("not_a_kind"), "level": .string("90")]), "$.kind"),
            (.object(["kind": .string("age"), "level": .string("70")]), "$.level"),
            (.object(["kind": .string("age"), "level": .integer(90)]), "$.level"),
            (.object(["kind": .string("age")]), "$.level"),
            (.object(["kind": .string("age"), "level": .string("90"), "extra": .bool(true)]), "$.extra"),
        ]
        for (arguments, path) in cases {
            do {
                _ = try await live.dispatch(name: "moot_fact_quality_level_set", arguments: arguments)
                Issue.record("\(arguments) must be refused")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.invalidParams)
                #expect(error.data?.objectValue?["path"] == .string(path), "\(arguments)")
            }
        }
        do {
            _ = try await live.dispatch(name: "moot_fact_quality_level_status", arguments: .object(["kind": .string("age")]))
            Issue.record("a status argument must be refused")
        } catch let error as JSONRPCError {
            #expect(error.message == "moot_fact_quality_level_status is inspection-only in ARIA v2 and accepts no arguments")
        }
        #expect(try await EstatePreferenceTable(storage: storage).qualityLevelRows().isEmpty)
    }

    @Test("a stored value that names no level is reported refused")
    func refusedRow() async throws {
        let (live, storage) = try await makeDispatcher()
        // Written past the validated setter, as a damaged or foreign row would be.
        try await EstatePreferenceTable(storage: storage).ensure()
        _ = try await storage.rowStore.upsert(table: EstatePreferenceTable.tableName, values: [
            "key": .text("fact_extraction.level.event"), "value": .text("70"), "updated_at": .text("2026-10-07T00:00:00Z")],
            conflictColumns: ["key"])
        let shown = try await live.dispatch(name: "moot_fact_quality_level_status", arguments: .object([:]))
        #expect(levels(shown).contains(row("event", "90", "refused")))
        #expect(text(shown)?.contains("event refused (fact extraction stays off until it is set)") == true)
    }

    @Test("a frozen serve answers the status tool and refuses the set tool, the rows unchanged")
    func frozenServe() async throws {
        let (_, storage) = try await makeDispatcher()
        let (frozen, _) = try await makeDispatcher(frozen: true, storage: storage)
        let shown = try await frozen.dispatch(name: "moot_fact_quality_level_status", arguments: .object([:]))
        #expect(levels(shown).count == FactQualityLevelSetting.kinds.count)
        let refused = try await frozen.dispatch(name: "moot_fact_quality_level_set",
                                                arguments: .object(["kind": .string("age"), "level": .string("80")]))
        #expect(refused.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"] == .string("estate_frozen"))
        #expect(try await EstatePreferenceTable(storage: storage).qualityLevelRows().isEmpty)
    }
}
