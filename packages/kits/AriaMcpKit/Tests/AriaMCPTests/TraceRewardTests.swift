// TraceRewardTests.swift — conformance tests for the Swift ARIA_MCP
// trace-reward layer: internal recall, fact-search probes and dreaming write
// zero traces. SurfacedRecallLedger's tests are in SurfacedRecallLedgerTests.swift.
// Estates here are SQLite files opened through SQLiteStorage (openSQLiteEstate).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
@testable import AriaMCP

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

/// Integration tests exercise the full recall-trace wiring end-to-end
/// using SQLite estates.
///
/// `.serialized`: filesystem interaction; keep sequential to avoid temp-file
/// collisions.
@Suite("TraceReward B-10a", .serialized, .scratchDirectory)
struct TraceRewardTests {

    // MARK: - Helpers

    /// A fresh database path in a new directory under ScratchDirectory.active.
    private func tempDBURL() throws -> URL {
        let dir = ScratchDirectory.active
            .appendingPathComponent("TraceRewardTests-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        return dir.appendingPathComponent("test.sqlite")
    }

    /// Open a SQLiteStorage-backed GLK estate and return (kit, handle, dispatcher).
    private func openSQLiteEstate(url: URL) async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "trace-reward-tests")
        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)
        )
        let storage = try SQLiteStorage(configuration: configuration)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: fixtureCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)
        return (kit, handle, dispatcher)
    }

    /// File a memory through the dispatcher and return its drawer id.
    private func fileMemory(
        _ dispatcher: ToolDispatcher,
        content: String,
        location: String
    ) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string(content),
                "subject": .string(String(content.prefix(120))),
                "location": .string(location),
            ])
        )
        let text = result.objectValue?["content"]?.arrayValue?.first?
            .objectValue?["text"]?.stringValue ?? ""
        // "filed memory <id>\n..."
        let idLine = text.split(separator: "\n").first.map(String.init) ?? ""
        let id = idLine.replacingOccurrences(of: "filed memory ", with: "")
        #expect(!id.isEmpty, "filed memory id must be non-empty; got: \(text)")
        return id
    }

    /// Run moot_memory_search and return the raw result text.
    private func search(
        _ dispatcher: ToolDispatcher,
        query: String
    ) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_memory_search",
            arguments: .object(["query": .string(query)])
        )
        return result.objectValue?["content"]?.arrayValue?.first?
            .objectValue?["text"]?.stringValue ?? ""
    }

    /// Guards against a read-only fact search mutating reward/audit history:
    /// `moot_fact_search` with a query runs a dense-lane STATUS probe, which must be
    /// internal-origin and must NOT write recall-trace rows for its incidental
    /// locus hits.
    @Test func factSearchProbeWritesZeroTraceRows() async throws {
        let url = try tempDBURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let (kit, handle, dispatcher) = try await openSQLiteEstate(url: url)

        // A recallable memory so the probe's locus lane returns a hit, plus a
        // fact so fact_search has something to emit.
        _ = try await fileMemory(dispatcher, content: "probe target content", location: "test-room")
        _ = try await dispatcher.dispatch(
            name: "moot_file_fact",
            arguments: .object([
                "subject": .string("Berlin"),
                "predicate": .string("capital_of"),
                "object": .string("Germany"),
            ]))

        // fact_search WITH a query triggers the dense-lane probe.
        let result = try await dispatcher.dispatch(
            name: "moot_fact_search", arguments: .object(["query": .string("Berlin")]))
        #expect(result.objectValue?["isError"]?.boolValue == false)

        let count = try await kit.countRecallTraces(handle)
        #expect(count == 0,
                "fact_search's dense-lane probe must write zero trace rows; got count=\(count)")
    }

    // MARK: - Test 2: internal lens/recipe path writes zero traces

    /// Internal recall (lens/recipe tools) must NOT write recall-trace rows.
    /// Only external searches (ARIA boundary, `origin == .external`) are
    /// allowed to write traces.
    ///
    /// We verify this by calling `kit.recall(_:_:now:)` directly with the default
    /// `.internal` origin and checking that no trace rows are written.
    @Test func internalRecallWritesZeroTraceRows() async throws {
        let url = try tempDBURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }

        let (kit, handle, _) = try await openSQLiteEstate(url: url)

        // File a memory via GLK capture directly (no dispatcher).
        let frame = CaptureFrame(
            content: "internal trace test",
            channel: .typed,
            room: "internal-test",
            latticeAnchor: .udc("000"),
            addedBy: "trace-reward-tests",
            embeddingModelID: "test-model-v1"
        )
        _ = try await kit.capture(handle, frame, now: fixtureCaptureInstant)

        // Internal recall (origin .internal). Must NOT write trace rows
        // (only origin==.external triggers trace writes).
        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            limit: nil,
            ordering: .byEventTimeDesc
        )
        let request = GLKRecallRequest(
            frame: recallFrame,
            mode: .locusOnly,
            scoring: .raw,
            limit: 20,
            fallback: .allowDegraded,
            queryText: "internal trace test",
            origin: .internal  // explicit: this is the internal path
        )
        let result = try await kit.recall(handle, request, now: fixtureCaptureInstant)
        #expect(!result.hits.isEmpty, "internal recall must find the filed memory")

        // Zero trace rows: internal origin must not write traces.
        let count = try await kit.countRecallTraces(handle)
        #expect(count == 0, "internal recall must write zero trace rows; got count=\(count)")
    }

    /// The public dream route performs internal estate work only.  It must not
    /// create externally-attributable recall traces while it scans candidates.
    @Test func dreamDispatchWritesZeroRecallTraceRows() async throws {
        let url = try tempDBURL()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let (kit, handle, dispatcher) = try await openSQLiteEstate(url: url)

        _ = try await fileMemory(dispatcher, content: "dream trace alpha alignment", location: "dream/trace")
        _ = try await fileMemory(dispatcher, content: "dream trace beta alignment", location: "dream/trace")
        _ = try await fileMemory(dispatcher, content: "dream trace gamma alignment", location: "dream/trace")

        let result = try await dispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string("2026-09-01T00:00:00Z"),
                "associates": .string("all"),
            ]))
        #expect(result.objectValue?["isError"]?.boolValue == false)

        let count = try await kit.countRecallTraces(handle)
        #expect(count == 0,
                "moot_dream must not write recall traces; got count=\(count)")
    }

}
