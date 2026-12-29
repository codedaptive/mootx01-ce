// AriaV2RecallLowerFailureRefusalTests.swift
//
// A lower read failure on a recall operation reaches the caller as a v2
// refusal: `isError: true`, `structuredContent.error` code
// `recall_unavailable`, the message below, and `retryable: false`
// (`AriaV2RecallLensService.execute`, Sources/AriaMCP/AriaV2RecallLensService.swift).
// An argument fault is the caller's error and is never flattened into it:
// each argument-order test sends the same call to an open estate and then to
// the same estate closed, and both replies are the same caller refusal.
// Every call goes through the production `ToolDispatcher`. The Rust twins
// carry the snake_case of the same names and the same arguments.
//
// The walk-only topology of the connected test is CognitionKit's
// DeclaredReadRefusalTests:
//
//   ledger (anchor A, indexed) --tunnel--> hall (bridge B, NOT indexed)
//                                          --tunnel--> archive (target T, NOT indexed)
//
// A is the only recall hit; the walk from A reaches T, which ConnectedRecall
// must hydrate.
//
// The faulting storage that test opens is in AriaV2RecallLowerFailureRefusalTests+FaultingStorage.swift.

import Foundation
import GeniusLocusKit
import CognitionKit
import CorpusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import ServingLib
@testable import LocusKit
@testable import SynapseKit
@testable import AriaMCP

// MARK: - Tests

@Suite("ARIA v2 recall lower-failure refusal", .serialized)
struct AriaV2RecallLowerFailureRefusalTests {

    /// The refusal message every recall lower failure carries, in both ports.
    private static let unavailableMessage =
        "The requested recall or lens operation is unavailable in the selected estate."

    private static let wing = "ops"
    /// Fixed reference time, so ranking is reproducible.
    private static let seedTime = Date(timeIntervalSinceReferenceDate: 1_000_000)
    private static let query = "quarterly reconciliation ledger"

    /// The `structuredContent.error` object of a refusal, after checking
    /// `isError` is true.
    private func refusalError(_ response: JSONValue) throws -> [String: JSONValue] {
        let object = try #require(response.objectValue)
        #expect(object["isError"] == .bool(true), "a lower failure is a refusal, not a success")
        return try #require(object["structuredContent"]?.objectValue?["error"]?.objectValue)
    }

    /// Asserts the full recall-unavailable refusal: code, exact message and
    /// retryable false.
    private func expectRecallUnavailable(_ response: JSONValue) throws {
        let error = try refusalError(response)
        #expect(error["code"] == .string("recall_unavailable"))
        #expect(error["message"] == .string(Self.unavailableMessage))
        #expect(error["retryable"] == .bool(false))
    }

    /// A dispatcher over a fresh, open in-memory estate, with the kit and
    /// handle that close it.
    private func openEstate() async throws -> (kit: GeniusLocusKit, handle: EstateHandle, dispatcher: ToolDispatcher) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-recall-lower-failure")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.seedTime)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.seedTime)
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle))
    }

    /// A dispatcher over a fresh in-memory estate whose handle is already
    /// closed, so the first lower read on any recall path fails.
    private func closedEstateDispatcher() async throws -> ToolDispatcher {
        let (kit, handle, dispatcher) = try await openEstate()
        try await kit.close(handle)
        return dispatcher
    }

    /// Asserts the caller's runner-stage refusal: code `invalid_argument`, the
    /// complete `message`, retryable false.
    private func expectInvalidArgument(
        _ response: JSONValue, message: String, estate: String
    ) throws {
        let error = try refusalError(response)
        #expect(error["code"] == .string("invalid_argument"), "\(estate) estate")
        #expect(error["message"] == .string(message), "\(estate) estate")
        #expect(error["retryable"] == .bool(false), "\(estate) estate")
    }

    /// Sends `arguments` to `tool` on a fresh open estate, then closes that
    /// estate and sends them again. Both replies must be the same caller
    /// refusal: the open reply is what the operation answers today, and the
    /// closed reply shows the argument is checked before the first estate read.
    private func expectArgumentRefusalOpenThenClosed(
        tool: String, arguments: JSONValue, message: String
    ) async throws {
        let (kit, handle, dispatcher) = try await openEstate()
        try expectInvalidArgument(
            try await dispatcher.dispatch(name: tool, arguments: arguments),
            message: message, estate: "open")
        try await kit.close(handle)
        try expectInvalidArgument(
            try await dispatcher.dispatch(name: tool, arguments: arguments),
            message: message, estate: "closed")
    }

    /// Opens an in-memory estate through the walk-hydration fault and seeds the
    /// walk-only topology (CognitionKit DeclaredReadRefusalTests.seedWalkOnly).
    /// The estate is created on the bare storage first.
    private func seedWalkOnly(
        fault: RecallWalkHydrationFault
    ) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-recall-walk-hydration")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.seedTime)
        let handle = try await kit.open(
            storage: RecallWalkHydrationFaultingStorage(wrapping: storage, fault: fault),
            owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.seedTime)
        let corpus = try await CorpusContentEngine(
            storage: InMemoryStorage(
                configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
            source: LocusDrawerCorpusContentSource(estate: estate))
        let vsStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectors = VectorStore(storage: vsStorage)

        func capture(room: String, _ content: String) async throws -> Drawer {
            try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: room, latticeAnchor: .udc("000"),
                addedBy: "tester", embeddingModelID: "test-model-v1", wing: Self.wing), now: Self.seedTime)
        }
        func link(_ source: Drawer, _ sourceRoom: String,
                  _ target: Drawer, _ targetRoom: String) async throws {
            _ = try await kit.captureTunnel(handle, TunnelCaptureFrame(
                sourceWing: Self.wing, sourceRoom: sourceRoom,
                targetWing: Self.wing, targetRoom: targetRoom,
                label: "relates", addedBy: "tester",
                sourceDrawerId: source.id, targetDrawerId: target.id, kind: .references), now: Self.seedTime)
        }

        let anchor = try await capture(
            room: "ledger", "The quarterly reconciliation ledger closed at 4217 pounds.")
        let bridge = try await capture(room: "hall", "Cross-reference note for the batch.")
        let target = try await capture(room: "archive", "Retired batch notes kept for reference.")
        // Only the anchor is indexed, so only it is a recall hit; the target is
        // reachable only through the walk.
        try await corpus.indexContent(id: anchor.id, now: Self.seedTime)
        let engram = try await corpus.embed(anchor.content)
        let modelID = await corpus.modelID
        try await vectors.addVector(
            itemID: anchor.id, engram: engram,
            modelID: modelID, modelVersion: "1.0", filedAt: Self.seedTime)
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectors, for: handle)
        try await link(anchor, "ledger", bridge, "hall")
        try await link(bridge, "hall", target, "archive")
        return (kit, handle)
    }

    // slow: 18.9 s in the filtered run, against about 0.2 s for the closed-estate
    // tests. Not profiled. CognitionKit's twin of this fixture costs about the
    // same (38-39 s), and that cost is put down to the corpus and vector-store
    // start-up for the registered lanes, not the recipe. The fixture is already
    // minimal: three drawers and two tunnels. The target sits two tunnels from
    // the anchor so it stays a walk-only row, not a one-hop recall candidate.
    @Test("connected recall refuses a failed walk-only hydration as recall_unavailable")
    func connectedRecallWalkHydrationFailureIsRecallUnavailable() async throws {
        let fault = RecallWalkHydrationFault()
        let (kit, handle) = try await seedWalkOnly(fault: fault)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        let response = try await dispatcher.dispatch(
            name: "moot_recall_connected",
            arguments: .object([
                "query": .string(Self.query),
                "wing": .string(Self.wing),
                "filter": .string("unconfirmed"),
                "limit": .integer(10),
            ]))

        try expectRecallUnavailable(response)
        // The fault fired exactly once, at the first drawers read after the
        // associations read, which is the walk hydration.
        #expect(fault.fired == 1, "the walk hydration read was faulted (fired \(fault.fired))")
        try await kit.close(handle)
    }

    @Test("precise recall on a closed estate is recall_unavailable")
    func preciseRecallOnAClosedEstateIsRecallUnavailable() async throws {
        let dispatcher = try await closedEstateDispatcher()
        let response = try await dispatcher.dispatch(
            name: "moot_recall_precise",
            arguments: .object(["query": .string("anything")]))
        try expectRecallUnavailable(response)
    }

    @Test("precise recall with an unknown composition on a closed estate is the caller's invalid_argument")
    func preciseRecallUnknownCompositionOnAClosedEstateIsInvalidArgument() async throws {
        try await expectArgumentRefusalOpenThenClosed(
            tool: "moot_recall_precise",
            arguments: .object([
                "query": .string("anything"),
                "composition": .string("no-such-composition"),
                // Same input as the Rust twin: `report_withheld` adds an estate read, and
                // the composition check must refuse before it.
                "report_withheld": .bool(true),
            ]),
            message: "unknown composition 'no-such-composition'; valid names: "
                + NeuronKit.CompositionGrid.names.sorted().joined(separator: ", "))
    }

    @Test("temporal recall with an unknown window on a closed estate is the caller's invalid_argument")
    func temporalRecallUnknownWindowOnAClosedEstateIsInvalidArgument() async throws {
        try await expectArgumentRefusalOpenThenClosed(
            tool: "moot_recall_temporal",
            arguments: .object(["query": .string("anything"), "window": .string("no-such-window")]),
            message: "Unknown temporal window or grab selector.")
    }

    @Test("shaped recall with an unknown preset on a closed estate is the caller's invalid_argument")
    func shapedRecallUnknownPresetOnAClosedEstateIsInvalidArgument() async throws {
        let names = Set(RecallShape.presetNames).union(ShapedRecall.assistedPresetNames).sorted()
        try await expectArgumentRefusalOpenThenClosed(
            tool: "moot_recall_shaped",
            arguments: .object(["query": .string("anything"), "preset": .string("no-such-preset")]),
            message: "unknown preset 'no-such-preset'; valid presets: " + names.joined(separator: ", "))
    }

    @Test("distilled recall with an unknown compression on a closed estate is the caller's invalid_argument")
    func distilledRecallUnknownCompressionOnAClosedEstateIsInvalidArgument() async throws {
        try await expectArgumentRefusalOpenThenClosed(
            tool: "moot_recall_distilled",
            arguments: .object(["query": .string("anything"), "compression": .string("no-such-compression")]),
            message: "Unknown compression strategy.")
    }

    @Test("walk recall with an unknown filter on a closed estate is the caller's invalid_argument")
    func walkRecallUnknownFilterOnAClosedEstateIsInvalidArgument() async throws {
        try await expectArgumentRefusalOpenThenClosed(
            tool: "moot_recall_walk",
            arguments: .object(["query": .string("anything"), "filter": .string("no-such-filter")]),
            message: "Unknown filter 'no-such-filter'.")
    }

    @Test("composed recall on a closed estate is recall_unavailable")
    func composedRecallOnAClosedEstateIsRecallUnavailable() async throws {
        let dispatcher = try await closedEstateDispatcher()
        // The Interface sample for moot_recall_composed.
        let arguments: JSONValue = .object([
            "query": .string("what running shoes do I like now"),
            "gather": .array([.object([
                "chain": .object([
                    "anchor_memory_id": .string("0c000000-0000-4000-8000-000000000001"),
                    "kinds": .array([.string("parent")]),
                    "direction": .string("incoming"),
                    "depth": .integer(1),
                ]),
            ])]),
            "sequence": .object([
                "key": .string("event_time"),
                "split": .object(["time_gap": .integer(43200)]),
                "unit_order": .string("last_time"),
                "newest_first": .bool(true),
            ]),
            "select": .object([
                "score": .array([.string("bm25"), .string("span")]),
                "aggregate": .string("max"),
                "thresholds": .array([.object([
                    "top_n": .object(["signal": .string("span"), "n": .integer(3)]),
                ])]),
                "revisions": .bool(true),
                "pick": .string("latest"),
            ]),
            "limit": .integer(1),
            "end_date": .string("2023-06-01"),
        ])
        let response = try await dispatcher.dispatch(
            name: "moot_recall_composed", arguments: arguments)
        try expectRecallUnavailable(response)
    }
}
