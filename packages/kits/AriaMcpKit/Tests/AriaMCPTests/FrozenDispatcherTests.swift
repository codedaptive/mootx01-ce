// FrozenDispatcherTests.swift: the frozen posture at the dispatcher, on a SQLite estate file, so the tests can check the estate is byte-identical on disk.
//
// Coverage:
//   1. Posture comes from the explicit flag, then MOOTX01_FROZEN, and derived
//      dispatchers carry it unchanged.
//   2. `memory` is view-only when frozen: every other command is refused
//      before the adapter runs and before session state records the call,
//      with the estate byte-identical on disk; the same delete lands live.
//   3. A frozen search then dereference writes no recall-trace rows and leaves
//      the reward mark untouched (probed through kit.markRecallUsed); the live
//      path marks them (positive control).
//   4. moot_synthesize proceeds when frozen and leaves the estate byte-identical.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import ServingLib
@testable import AriaMCP

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

/// `.serialized`: filesystem interaction; keep sequential to avoid temp-file
/// collisions.
@Suite("Frozen dispatcher", .serialized, .scratchDirectory)
struct FrozenDispatcherTests {

    // MARK: - Helpers

    private func tempDBURL() throws -> URL {
        let dir = ScratchDirectory.active
            .appendingPathComponent("FrozenPostureTests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appendingPathComponent("test.sqlite")
    }

    /// Open a SQLite-backed GLK estate and return (kit, handle). Dispatchers
    /// are built per test so live and frozen can share one estate.
    private func openSQLiteEstate(url: URL) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "frozen-posture-tests")
        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        )
        let storage = try SQLiteStorage(configuration: configuration)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixtureCaptureInstant)
        return (kit, handle)
    }

    private func firstText(_ result: JSONValue) -> String {
        result.objectValue?["content"]?.arrayValue?.first?
            .objectValue?["text"]?.stringValue ?? ""
    }

    private func isError(_ result: JSONValue) -> Bool {
        result.objectValue?["isError"]?.boolValue ?? false
    }

    /// The on-disk estate: the main database file plus its WAL sibling (the
    /// kit runs SQLite in WAL mode, so a write that has not been checkpointed
    /// lives in `-wal`). Two snapshots that compare equal prove no byte of
    /// committed or pending state changed between them.
    private func estateBytes(_ url: URL) throws -> [Data] {
        let wal = URL(fileURLWithPath: url.path + "-wal")
        let walBytes = FileManager.default.fileExists(atPath: wal.path) ? try Data(contentsOf: wal) : Data()
        return [try Data(contentsOf: url), walBytes]
    }

    private func fileMemory(_ dispatcher: ToolDispatcher, content: String, location: String) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string(content),
                "subject": .string(String(content.prefix(120))),
                "location": .string(location),
            ])
        )
        let idLine = firstText(result).split(separator: "\n").first.map(String.init) ?? ""
        let id = idLine.replacingOccurrences(of: "filed memory ", with: "")
        #expect(!id.isEmpty, "filed memory id must be non-empty; got: \(firstText(result))")
        return id
    }

    private func search(_ dispatcher: ToolDispatcher, query: String) async throws -> JSONValue {
        try await dispatcher.dispatch(name: "moot_memory_search",
                                      arguments: .object(["query": .string(query)]))
    }

    private func status(_ dispatcher: ToolDispatcher) async throws -> String {
        firstText(try await dispatcher.dispatch(name: "moot_estate_status", arguments: .object([:])))
    }

    // MARK: - Construction

    @Test func postureComesFromFlagThenEnvironment() async throws {
        let url = try tempDBURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let (kit, handle) = try await openSQLiteEstate(url: url)

        #expect(ToolDispatcher(kit: kit, handle: handle, environment: [:]).posture == .live)
        #expect(ToolDispatcher(kit: kit, handle: handle,
                               environment: ["MOOTX01_FROZEN": "1"]).posture == .frozen)
        // Explicit posture (the --frozen flag) wins over the environment twin.
        let explicit = ToolDispatcher(kit: kit, handle: handle,
                                      environment: ["MOOTX01_FROZEN": "0"], posture: .frozen)
        #expect(explicit.posture == .frozen)
        // Derived dispatchers carry the posture unchanged.
        #expect(explicit.registering(handle).posture == .frozen)
        #expect(explicit.withMonitoringControl(nil).posture == .frozen)
    }


    // MARK: - Command-classified tool: memory is view-only when frozen

    /// `memory` is classified per call: `view` proceeds and reads; every
    /// other command, and a missing or unknown one, is refused before the
    /// adapter runs and before session state records the call, with the
    /// estate byte-identical on disk. The adapter itself is posture-blind:
    /// the same `delete` lands through a live dispatcher.
    @Test func frozenMemoryToolIsViewOnly() async throws {
        let url = try tempDBURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let (kit, handle) = try await openSQLiteEstate(url: url)
        let memoryOn = ["MOOTX01_MEMORY_TOOL": "1"]
        let live = ToolDispatcher(kit: kit, handle: handle, environment: memoryOn)
        let frozen = ToolDispatcher(kit: kit, handle: handle, environment: memoryOn, posture: .frozen)
        let path = "/memories/frozen-notes.txt"

        // One file created live, so view has something to read and delete a target.
        let created = try await live.dispatch(name: "memory", arguments: .object([
            "command": .string("create"), "path": .string(path),
            "file_text": .string("frozen posture view-only test"),
        ]))
        #expect(firstText(created).contains("File created successfully"), "precondition; got: \(firstText(created))")

        let before = try estateBytes(url)
        let callsBefore = await frozen.modeSessionState.totalCallCount
        let mutating: [(command: String?, arguments: [String: JSONValue])] = [
            ("create", ["path": .string("/memories/other.txt"), "file_text": .string("must not land")]),
            ("str_replace", ["path": .string(path), "old_str": .string("view-only"), "new_str": .string("must not land")]),
            ("insert", ["path": .string(path), "insert_line": .integer(0), "insert_text": .string("must not land")]),
            ("delete", ["path": .string(path)]),
            ("rename", ["old_path": .string(path), "new_path": .string("/memories/renamed.txt")]),
            ("frobnicate", ["path": .string(path)]),
            (nil, ["path": .string(path)]),
        ]
        for (command, arguments) in mutating {
            var args = arguments
            if let command { args["command"] = .string(command) }
            let result = try await frozen.dispatch(name: "memory", arguments: .object(args))
            #expect(isError(result), "memory \(command ?? "(missing)") must be refused when frozen; got: \(firstText(result))")
            #expect(firstText(result) == EstatePosture.refusalMessage(tool: "memory", command: command))
        }
        #expect(try estateBytes(url) == before, "refused memory commands must leave the estate byte-identical on disk")
        let callsAfterRefusals = await frozen.modeSessionState.totalCallCount
        #expect(callsAfterRefusals == callsBefore, "a refused memory command must not be recorded in session state")

        // view proceeds and reads the live-created file; the dispatcher records it.
        let view = try await frozen.dispatch(name: "memory",
                                             arguments: .object(["command": .string("view"), "path": .string(path)]))
        #expect(!isError(view) && firstText(view).contains("frozen posture view-only test"),
                "memory view is a read and must work when frozen; got: \(firstText(view))")
        let callsAfterView = await frozen.modeSessionState.totalCallCount
        #expect(callsAfterView == callsBefore + 1, "a view the dispatcher lets through is recorded")

        // The adapter is posture-blind: the same delete lands live.
        let deleted = try await live.dispatch(name: "memory",
                                              arguments: .object(["command": .string("delete"), "path": .string(path)]))
        #expect(firstText(deleted).hasPrefix("Successfully deleted"), "live delete must still work; got: \(firstText(deleted))")
        let gone = try await frozen.dispatch(name: "memory",
                                             arguments: .object(["command": .string("view"), "path": .string(path)]))
        #expect(firstText(gone).contains("does not exist"), "the deleted file must be gone; got: \(firstText(gone))")
    }

    // MARK: - Selected read-path trace characterization

    @Test
    func frozenSearchThenDereferenceLeavesTracesUnmarked() async throws {
        let url = try tempDBURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let (kit, handle) = try await openSQLiteEstate(url: url)
        let live = ToolDispatcher(kit: kit, handle: handle, environment: [:])
        let frozen = ToolDispatcher(kit: kit, handle: handle, environment: [:], posture: .frozen)

        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "frozen trace reward test", channel: .typed, room: "trace-room",
            latticeAnchor: .udc("000"), addedBy: "frozen-posture-tests",
            embeddingModelID: "test-model-v1", subject: "frozen trace reward test"), now: fixtureCaptureInstant)
        let id = drawer.id.lowercased()
        _ = try await search(live, query: "frozen trace reward")
        // A second live search seeds a second target trace row, so a probe that
        // flips one row is distinguishable from a probe that flips none.
        _ = try await search(live, query: "frozen trace reward test")
        let seeded = try await kit.countRecallTraces(handle)
        #expect(seeded > 0, "live search must seed trace rows")

        // Frozen search: surfaces the drawer, writes no trace row.
        let frozenSearch = try await search(frozen, query: "frozen trace reward")
        // The positive first-text membership observation is false on v2:
        // IDs belong to the structured rows, not the compact summary.
        #expect(!firstText(frozenSearch).contains(id))
        let results = try #require(frozenSearch.objectValue?["structuredContent"]?
            .objectValue?["data"]?.objectValue?["results"]?.arrayValue)
        #expect(results.contains { $0.objectValue?["memory_id"] == .string(id) })
        #expect(try await kit.countRecallTraces(handle) == seeded,
                "a frozen search must not write recall-trace rows")

        // Frozen dereference: succeeds, marks nothing.
        let get = try await frozen.dispatch(name: "moot_memory_get", arguments: .object(["memory_id": .string(id)]))
        #expect(!isError(get), "moot_memory_get is a read and must work when frozen; got: \(get)")
        // The count is per target: every trace row whose target is this drawer,
        // compared lowercased. An estate-wide count cannot see one flipped row
        // among unrelated rows, so the probe is checked against the target rows.
        let targets = try await kit.recentRecallTraces(in: handle, since: .distantPast, now: Date())
            .filter { $0.target.lowercased() == id }
        #expect(targets.count >= 2, "the two live searches must seed two target trace rows")
        #expect(targets.allSatisfy { !$0.used }, "a frozen dereference must leave every target trace unused")
        // The probe flips each unused target row in its window and returns how many
        // it flipped. Exact equality: a target row whose bit was set makes it fail.
        let unmarked = try await kit.markRecallUsed(handle, target: drawer.id, now: Date())
        #expect(unmarked == targets.count,
                "every target trace must still be unmarked after a frozen dereference (probe flipped \(unmarked) of \(targets.count))")
        #expect(try await kit.countRecallTraces(handle) == seeded)
    }

    /// Positive control: the same selected search/get path marks live traces.
    @Test func liveSearchThenDereferenceMarksTracesUsed() async throws {
        let url = try tempDBURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let (kit, handle) = try await openSQLiteEstate(url: url)
        let live = ToolDispatcher(kit: kit, handle: handle, environment: [:])
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "live trace reward control", channel: .typed, room: "trace-room",
            latticeAnchor: .udc("000"), addedBy: "frozen-posture-tests",
            embeddingModelID: "test-model-v1", subject: "live trace reward control"), now: fixtureCaptureInstant)
        let id = drawer.id.lowercased()
        let result = try await search(live, query: "live trace reward control")
        let results = try #require(result.objectValue?["structuredContent"]?
            .objectValue?["data"]?.objectValue?["results"]?.arrayValue)
        #expect(results.contains { $0.objectValue?["memory_id"] == .string(id) })
        let seeded = try await kit.countRecallTraces(handle)
        #expect(seeded > 0)
        let get = try await live.dispatch(name: "moot_memory_get",
            arguments: .object(["memory_id": .string(id)]))
        #expect(!isError(get))
        let remaining = try await kit.markRecallUsed(handle, target: drawer.id, now: Date())
        #expect(remaining == 0, "live selected dereference must already mark the stored-id trace")
        #expect(try await kit.countRecallTraces(handle) == seeded)
    }

    // MARK: - moot_synthesize is a read under frozen

    /// `moot_synthesize` reads candidates and generates text; it writes no
    /// drawer, packet, journal, meta, trace, or reward. A frozen dispatcher
    /// must let it through, and the estate must be byte-identical before and
    /// after the call.
    @Test func frozenSynthesizeProceedsAndEstateIsUnchanged() async throws {
        let url = try tempDBURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let (kit, handle) = try await openSQLiteEstate(url: url)
        let live = ToolDispatcher(kit: kit, handle: handle, environment: [:])
        let frozen = ToolDispatcher(kit: kit, handle: handle, environment: [:], posture: .frozen)

        _ = try await fileMemory(live, content: "carbon compounds synthesis test", location: "synth-room")
        let before = try estateBytes(url)

        let result = try await frozen.dispatch(
            name: "moot_synthesize",
            arguments: .object(["query": .string("carbon compounds"), "limit": .integer(5)]))
        #expect(!isError(result),
                "moot_synthesize is a read and must work when frozen; got: \(firstText(result))")
        #expect(try estateBytes(url) == before,
                "moot_synthesize must leave the estate byte-identical on disk")
        // The frozen refused-set must not name moot_synthesize.
        #expect(!ToolMutationInventory.frozenRefusedTools.contains("moot_synthesize"),
                "moot_synthesize must not be in the refused set after FRZ-3")
        #expect(ToolMutationInventory.frozenReadTools.contains("moot_synthesize"),
                "moot_synthesize must be in the explicit read set after FRZ-3")
    }

}
