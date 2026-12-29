// AriaV2RecallSettingsTests.swift
//
// The four recall setting tools through the live v2 dispatcher. A status tool
// (`moot_recall_effort_status`, `moot_recall_candidate_pick_status`) takes no
// argument and shows the value in force and its origin, and a frozen serve
// answers it; a set tool (`moot_recall_effort_set`,
// `moot_recall_candidate_pick_set`) writes the estate's preferences row and
// the running kit and reports the value read back, a status then shows it, a
// restarted kit installs it, and a frozen serve refuses it. A value outside the
// set, a missing value, or any status argument is an invalid argument; a kit
// with no installed estate refuses a set; the combined tool names are gone.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Testing
@testable import AriaMCP

@Suite("ARIA v2 recall settings tools", .serialized)
struct AriaV2RecallSettingsTests {

    /// A dispatcher over a fresh in-memory estate, or over `storage` (a
    /// restart of that estate). `install` installs the estate's recall rows on
    /// the kit, as serve does once the estate is open.
    private func makeDispatcher(frozen: Bool = false, install: Bool = true,
                                storage existing: InMemoryStorage? = nil) async throws -> (ToolDispatcher, GeniusLocusKit, InMemoryStorage) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-recall-settings")
        let storage = existing ?? InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        if existing == nil { _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_790_000_000)) }
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_790_000_000))
        if install { try await kit.installRecallSettings(for: handle) }
        return (ToolDispatcher(kit: kit, handle: handle, posture: frozen ? .frozen : .live), kit, storage)
    }

    private func data(_ result: JSONValue) -> JSONValue? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]
    }

    private func errorCode(_ result: JSONValue) -> JSONValue? {
        result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]
    }

    private func text(_ result: JSONValue) -> JSONValue? {
        result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]
    }

    private func effect(_ result: JSONValue) -> JSONValue? {
        result.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue?["effect"]
    }

    @Test("status shows the default; a set persists and reads back, status then shows it, a restart keeps it")
    func statusAndSet() async throws {
        let (live, kit, storage) = try await makeDispatcher()
        let shown = try await live.dispatch(name: "moot_recall_effort_status", arguments: .object([:]))
        #expect(data(shown) == .object(["effort": .string("low"), "origin": .string("default")]))
        #expect(effect(shown) == .string("read"))
        let pick = try await live.dispatch(name: "moot_recall_candidate_pick_status", arguments: .object([:]))
        #expect(data(pick) == .object(["candidate_pick": .string("score"), "origin": .string("default")]))

        let set = try await live.dispatch(name: "moot_recall_effort_set", arguments: .object(["effort": .string("high")]))
        #expect(data(set) == .object(["origin": .string("setting")]))
        #expect(effect(set) == .string("write"))
        #expect(text(set) == .string("Recall effort saved (setting)."))
        let setPick = try await live.dispatch(name: "moot_recall_candidate_pick_set", arguments: .object(["candidate_pick": .string("legacy")]))
        #expect(data(setPick) == .object(["origin": .string("setting")]))
        #expect(text(setPick) == .string("Candidate pick saved (setting)."))

        let effortNow = try await live.dispatch(name: "moot_recall_effort_status", arguments: .object([:]))
        #expect(data(effortNow) == .object(["effort": .string("high"), "origin": .string("setting")]))
        let pickNow = try await live.dispatch(name: "moot_recall_candidate_pick_status", arguments: .object([:]))
        #expect(data(pickNow) == .object(["candidate_pick": .string("legacy"), "origin": .string("setting")]))

        let expected = RecallSettings(effort: .high, candidatePick: .legacy)
        #expect(await kit.recallSettings == expected)
        #expect(try await RecallSettings.read(from: EstatePreferenceTable(storage: storage)) == expected)

        let (restarted, _, _) = try await makeDispatcher(storage: storage)
        let again = try await restarted.dispatch(name: "moot_recall_effort_status", arguments: .object([:]))
        #expect(data(again) == .object(["effort": .string("high"), "origin": .string("setting")]))
    }

    @Test("status reports what the table holds when it differs; a refused row blocks the other row's set and is never rewritten by it")
    func persistedAndRefused() async throws {
        let (live, kit, storage) = try await makeDispatcher()
        let table = EstatePreferenceTable(storage: storage)
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        // A command writes the row while the server runs.
        try await table.set(.recallEffort, to: "ultra", now: now)
        let shown = try await live.dispatch(name: "moot_recall_effort_status", arguments: .object([:]))
        #expect(data(shown) == .object(["effort": .string("low"), "origin": .string("default"), "persisted": .string("ultra")]))
        #expect(text(shown)
                == .string("Recall effort is low (default). The estate preferences hold ultra, which this server takes at its next start."))
        // A row the reader refuses: the other row's set is refused, its recovery
        // names the status tool, and nothing is written.
        try await table.set(.recallEffort, to: "extreme", now: now)
        let refused = try await live.dispatch(name: "moot_recall_candidate_pick_set", arguments: .object(["candidate_pick": .string("legacy")]))
        #expect(errorCode(refused) == .string("recall_settings_unwritten"))
        #expect(refused.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["recovery"]
                == .object(["tool": .string("moot_recall_candidate_pick_status"), "arguments": .object([:])]))
        #expect(try await table.values() == [.recallEffort: "extreme"])
        #expect(await kit.recallSettings == .unset)
        let again = try await live.dispatch(name: "moot_recall_candidate_pick_status", arguments: .object([:]))
        #expect(data(again)?.objectValue?["persisted"] == .string("refused"))
        // Setting the refused row itself replaces it.
        let fixed = try await live.dispatch(name: "moot_recall_effort_set", arguments: .object(["effort": .string("medium")]))
        #expect(data(fixed) == .object(["origin": .string("setting")]))
    }

    @Test("a value outside the set, a missing value, or a status argument is an invalid argument")
    func invalidArguments() async throws {
        let (live, _, _) = try await makeDispatcher(install: false)
        do {
            _ = try await live.dispatch(name: "moot_recall_effort_set", arguments: .object(["effort": .string("extreme")]))
            Issue.record("an unknown level must be refused")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
            #expect(error.data?.objectValue?["path"] == .string("$.effort"))
            #expect(error.data?.objectValue?["allowed"] == .array(["high", "low", "medium", "ultra"].map(JSONValue.string)))
        }
        do {
            _ = try await live.dispatch(name: "moot_recall_candidate_pick_set", arguments: .object(["candidate_pick": .string("hit_rate")]))
            Issue.record("an unknown pick must be refused")
        } catch let error as JSONRPCError {
            #expect(error.data?.objectValue?["allowed"] == .array(["legacy", "score"].map(JSONValue.string)))
        }
        do {
            _ = try await live.dispatch(name: "moot_recall_effort_set", arguments: .object([:]))
            Issue.record("a set with no value must be refused")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
            #expect(error.data?.objectValue?["path"] == .string("$.effort"))
        }
        do {
            _ = try await live.dispatch(name: "moot_recall_candidate_pick_status", arguments: .object(["candidate_pick": .string("score")]))
            Issue.record("a status argument must be refused")
        } catch let error as JSONRPCError {
            #expect(error.code == JSONRPCErrorCode.invalidParams)
            #expect(error.data?.objectValue?["path"] == .string("$.candidate_pick"))
            #expect(error.message == "moot_recall_candidate_pick_status is inspection-only in ARIA v2 and accepts no arguments")
            #expect(error.data?.objectValue?["correction"]
                    == .string("Call moot_recall_candidate_pick_status with an empty arguments object."))
        }
    }

    @Test("no installed estate refuses a set and still answers a status")
    func noSettingsDirectory() async throws {
        let (unpersisted, _, _) = try await makeDispatcher(install: false)
        let refused = try await unpersisted.dispatch(name: "moot_recall_effort_set", arguments: .object(["effort": .string("ultra")]))
        #expect(errorCode(refused) == .string("recall_settings_unavailable"))
        let shown = try await unpersisted.dispatch(name: "moot_recall_effort_status", arguments: .object([:]))
        #expect(data(shown)?.objectValue?["effort"] == .string("low"))
    }

    @Test("a frozen serve answers both status tools and refuses both set tools, the rows unchanged")
    func frozenServe() async throws {
        let (_, _, storage) = try await makeDispatcher(install: false)
        let table = EstatePreferenceTable(storage: storage)
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        _ = try await RecallSettings.write(effort: .medium, to: table, now: now)
        _ = try await RecallSettings.write(candidatePick: .legacy, to: table, now: now)
        let (frozen, kit, _) = try await makeDispatcher(frozen: true, storage: storage)

        let effort = try await frozen.dispatch(name: "moot_recall_effort_status", arguments: .object([:]))
        #expect(data(effort) == .object(["effort": .string("medium"), "origin": .string("setting")]))
        let pick = try await frozen.dispatch(name: "moot_recall_candidate_pick_status", arguments: .object([:]))
        #expect(data(pick) == .object(["candidate_pick": .string("legacy"), "origin": .string("setting")]))

        for (tool, arguments) in [("moot_recall_effort_set", JSONValue.object(["effort": .string("ultra")])),
                                  ("moot_recall_candidate_pick_set", .object(["candidate_pick": .string("score")]))] {
            let result = try await frozen.dispatch(name: tool, arguments: arguments)
            #expect(errorCode(result) == .string("estate_frozen"), "\(tool)")
        }
        #expect(try await table.values() == [.recallEffort: "medium", .recallCandidatePick: "legacy"])
        #expect(await kit.recallSettings == RecallSettings(effort: .medium, candidatePick: .legacy))
    }

    @Test("the combined tool names are gone from the catalog and the dispatcher")
    func combinedNamesGone() async throws {
        let names = Set(ToolProjection.tools(environment: [:]).map(\.name))
        for tool in ["moot_recall_effort_status", "moot_recall_effort_set",
                     "moot_recall_candidate_pick_status", "moot_recall_candidate_pick_set"] {
            #expect(names.contains(tool), "\(tool)")
        }
        let (live, _, _) = try await makeDispatcher(install: false)
        for tool in ["moot_recall_effort", "moot_recall_candidate_pick"] {
            #expect(!names.contains(tool), "\(tool)")
            do {
                _ = try await live.dispatch(name: tool, arguments: .object([:]))
                Issue.record("\(tool) must not be dispatched")
            } catch let error as JSONRPCError {
                #expect(error.code == JSONRPCErrorCode.methodNotFound, "\(tool)")
            }
        }
    }
}
