import AriaMCPWire
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Synchronization
import Testing
@testable import AriaMCP

/// A fresh storage did not classify as new, so there is no token to create its
/// estate's current layout with.
private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

/// Pins four Swift dispatch paths: the dispatch `now` reaches the
/// NeuronKit primitive that stamps its telemetry with the caller's instant.
///
/// | Tool | Path | Sample |
/// |---|---|---|
/// | `moot_recall_walk` | `AriaV2GeniusLocusRecallLensAuthority` → `WalkRecall.run(now:)` → `ShapedRecall` → `hybridRecall(now:)` | `neuronkit.recall.candidate_count` |
/// | `moot_lens_bias` | `AriaV2LensLower` → `Bias.run(now:)` → `learnedPreference` → `bradleyTerry(now:)` | `neuronkit.tournament.bt_update` |
/// | `moot_synthesize` | `AriaV2OrchestrationLower.synthesize` → `GroundedSynthesis.run` → `hybridRecall(now:)` | `neuronkit.recall.candidate_count` |
/// | `moot_memory_search` with `answer: "always"` | `AriaV2MemoryOperations` answer step → `GroundedSynthesis.run` → `hybridRecall(now:)` | `neuronkit.recall.candidate_count` |
///
/// Each test seeds the estate through one dispatcher, then makes the measured
/// call through a second dispatcher whose bench clock is pinned through
/// `MOOT_BENCH_EPOCH_NOW`. The measured call is that dispatcher's only tool
/// call, so its request `now` is the bench clock's first read: the pinned
/// base. Every captured sample must carry that instant; a wall-clock read on
/// the path gives a `ts` near the test machine's clock and the test fails.
///
/// The suite installs a global Intellectus sink, so each test body, seeding
/// included, runs under `intellectusGlobalGate`: seeding emits samples too, and
/// outside the gate they would land in another suite's capture window.
@Suite("dispatch paths pass the dispatch now to NeuronKit", .serialized)
struct DispatchNowPinTests {

    /// The pinned bench-clock base.
    private static let pinnedInstant = "2026-09-08T00:00:00Z"

    /// `pinnedInstant` in epoch seconds: 20 704 days after 1970-01-01, times
    /// 86 400. A literal, so the expected value does not depend on the parser
    /// the code under test also uses.
    private static let pinnedEpochSeconds: Double = 1_788_825_600

    /// Captures every metric sample with its tags and timestamp.
    private final class MetricCapture: StatsSink, @unchecked Sendable {
        struct Metric: Sendable {
            let name: String
            let tags: [String: String]
            let ts: Double
        }
        private let buffer = Mutex<[Metric]>([])
        func receive(_ sample: StatSample) {
            if case .metric(let name, _, let tags, let ts) = sample {
                buffer.withLock { $0.append(Metric(name: name, tags: tags, ts: ts)) }
            }
        }
        var metrics: [Metric] { buffer.withLock { $0 } }
    }

    /// Opens a wired in-memory estate, files `contents` into one room through
    /// an unpinned dispatcher, and returns the handle with a pinned dispatcher.
    private func seededEstate(
        label: String, contents: [String]
    ) async throws -> (ARIA_MCPDispatcher, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: label)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)

        let seeder = ToolDispatcher(kit: kit, handle: handle)
        for content in contents {
            let filed = try await seeder.dispatch(
                name: "moot_file_memory",
                arguments: .object([
                    "content": .string(content),
                    "subject": .string(content),
                    "location": .string("survey/herons"),
                    "impatient": .bool(true),
                ]))
            #expect(filed.objectValue?["isError"] == .bool(false), "seed filing must succeed: \(filed)")
        }
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: label, version: "test"),
            tooling: ToolDispatcher(
                kit: kit, handle: handle,
                environment: [BenchClock.envKey: Self.pinnedInstant]))
        return (dispatcher, handle)
    }

    /// Under the global gate: seeds an estate, runs one pinned `tools/call`, and
    /// returns the samples named `metric`. `filterByEstate` narrows to samples
    /// tagged with the seeded estate.
    private func capture(
        label: String, tool: String, arguments: [String: JSONValue],
        metric: String, filterByEstate: Bool
    ) async throws -> [MetricCapture.Metric] {
        let request = JSONRPCRequest(
            id: .integer(1),
            method: "tools/call",
            params: .object(["name": .string(tool), "arguments": .object(arguments)]))
        return try await intellectusGlobalGate.withLock {
            let (dispatcher, handle) = try await seededEstate(
                label: label, contents: ["heron migration survey notes"])
            let estateTag = filterByEstate ? handle.estateUUID.uuidString : nil
            let capture = MetricCapture()
            Intellectus.install(sink: capture)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let response = try #require(await dispatcher.handle(request))
            guard case .result(let result) = response.payload else {
                Issue.record("\(tool) must return a result: \(response.payload)")
                return []
            }
            #expect(result.objectValue?["isError"] == .bool(false), "\(tool) must succeed: \(result)")
            return capture.metrics.filter {
                $0.name == metric && (estateTag == nil || $0.tags["estate"] == estateTag)
            }
        }
    }

    private func expectPinned(_ samples: [MetricCapture.Metric], _ what: String) {
        #expect(!samples.isEmpty, "\(what) must emit at least one sample")
        for sample in samples {
            #expect(
                sample.ts == Self.pinnedEpochSeconds,
                "\(what) sample must carry the pinned dispatch now \(Self.pinnedEpochSeconds), got \(sample.ts)")
        }
    }

    // BUG K-151: no Rust twin. Rust forwards the instant to recall_scored
    // (rust/src/surface/execute_recall.rs:71, rust/src/v2/recall_lens/execute_walk_recall.rs:9-56,
    // rust/src/recipe_tools/execute_walk_recall_typed.rs:6-18, CognitionKit rust/src/walk_recall/run.rs:32-82),
    // but nothing observable reports it: Rust walk recall never reaches NeuronKit
    // hybrid_recall (K-155), GeniusLocusKit recall telemetry stamps wall time
    // (GeniusLocusKit rust/src/telemetry/now_secs.rs:8-14), and RecallOrigin::Internal
    // writes no trace row.
    @Test("moot_recall_walk stamps NeuronKit's recall sample with the pinned dispatch now")
    func recallWalkStampsPinnedNow() async throws {
        let samples = try await capture(
            label: "walk-caller-now", tool: "moot_recall_walk",
            arguments: ["query": .string("heron migration survey")],
            metric: "neuronkit.recall.candidate_count", filterByEstate: true)
        expectPinned(samples, "moot_recall_walk candidate_count")
    }

    @Test("moot_lens_bias stamps the Bradley-Terry fit with the pinned dispatch now")
    func lensBiasStampsPinnedNow() async throws {
        // bt_update carries no estate tag; the capture window holds only this call.
        let samples = try await capture(
            label: "bias-caller-now", tool: "moot_lens_bias", arguments: [:],
            metric: "neuronkit.tournament.bt_update", filterByEstate: false)
        expectPinned(samples, "moot_lens_bias bt_update")
    }

    @Test("moot_synthesize stamps GroundedSynthesis's recall sample with the pinned dispatch now")
    func synthesizeStampsPinnedNow() async throws {
        let samples = try await capture(
            label: "synthesize-caller-now", tool: "moot_synthesize",
            arguments: ["query": .string("heron migration")],
            metric: "neuronkit.recall.candidate_count", filterByEstate: true)
        expectPinned(samples, "moot_synthesize candidate_count")
    }

    // BUG K-151: no Rust twin. The Rust port composes no answer text (no
    // GroundedSynthesis seam, rust/src/v2/estate_memory/estate_v2_memory_service_v2_core_memory_service.rs:296-300), so this
    // behaviour does not exist in Rust.
    /// The plain search step may emit its own candidate_count; every sample for
    /// the estate must carry the pinned instant, so a wall-clock `now` on the
    /// answer step's GroundedSynthesis call is caught.
    @Test("moot_memory_search answer:always stamps the answer synthesis with the pinned dispatch now")
    func memorySearchAnswerStampsPinnedNow() async throws {
        let samples = try await capture(
            label: "search-answer-caller-now", tool: "moot_memory_search",
            arguments: ["query": .string("heron migration"), "answer": .string("always")],
            metric: "neuronkit.recall.candidate_count", filterByEstate: true)
        expectPinned(samples, "moot_memory_search answer:always candidate_count")
    }
}
