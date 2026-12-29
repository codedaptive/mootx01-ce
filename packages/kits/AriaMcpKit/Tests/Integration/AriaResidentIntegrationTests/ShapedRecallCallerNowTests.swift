import AriaMCPWire
import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
import Synchronization
import Testing
@testable import AriaMCP

/// Pins the Swift `moot_recall_shaped` preset path: the dispatch
/// `now` reaches NeuronKit.
///
/// A `moot_recall_shaped` call with the `session_hybrid` preset runs
/// `AriaV2GeniusLocusRecallLensAuthority` → `ShapedRecall.run(input:)` →
/// NeuronKit `hybridRecall(now:)`, which stamps its
/// `neuronkit.recall.candidate_count` sample with `now.timeIntervalSince1970`.
/// The dispatcher's bench clock is pinned through `MOOT_BENCH_EPOCH_NOW`, so
/// the sample's `ts` equals the pinned instant only if the authority passes
/// the dispatch `now` down. A wall-clock read anywhere on that path gives a
/// `ts` near the test machine's clock instead, and the test fails.
///
/// This suite lives in the integration target because it installs the
/// process-wide Intellectus sink, so the body runs under
/// `intellectusGlobalGate`.
@Suite("moot_recall_shaped passes the dispatch now to NeuronKit", .serialized)
struct ShapedRecallCallerNowTests {

    /// The pinned bench-clock base. The dispatcher's first `now()` read returns
    /// it exactly; each later read adds one second (BenchClock contract).
    private static let pinnedInstant = "2026-09-08T00:00:00Z"

    /// `pinnedInstant` in epoch seconds: 20 704 days after 1970-01-01, times
    /// 86 400. Written as a literal so the expected value does not depend on
    /// the parser the code under test also uses.
    private static let pinnedEpochSeconds: Double = 1_788_825_600

    /// Captures every metric sample with its tags and timestamp. Samples arrive
    /// synchronously on the reporting thread, so a mutex guards the buffer.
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

    // BUG K-151: no Rust twin. Rust forwards the instant to recall_scored
    // (CognitionKit rust/src/shaped_recall/run_session_hybrid.rs:21-104), but
    // nothing observable reports it, for the same reasons as recallWalkStampsPinnedNow
    // in DispatchNowPinTests.swift: no NeuronKit hybrid_recall (K-155), wall-time
    // GeniusLocusKit recall telemetry, and no trace row for RecallOrigin::Internal.
    @Test("a session_hybrid moot_recall_shaped call stamps NeuronKit's recall sample with the pinned dispatch now")
    func shapedRecallPresetStampsPinnedNow() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "shaped-recall-caller-now-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: Self.pinnedEpochSeconds))
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: Self.pinnedEpochSeconds))
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "shaped-recall-caller-now-tests", version: "test"),
            tooling: ToolDispatcher(
                kit: kit, handle: handle,
                environment: [BenchClock.envKey: Self.pinnedInstant]))

        // The shaped recall is the dispatcher's only tool call, so its
        // request `now` is the bench clock's first read: the pinned base.
        let request = JSONRPCRequest(
            id: .integer(1),
            method: "tools/call",
            params: .object([
                "name": .string("moot_recall_shaped"),
                "arguments": .object([
                    "query": .string("heron migration survey"),
                    "preset": .string("session_hybrid"),
                ]),
            ]))

        try await intellectusGlobalGate.withLock {
            let capture = MetricCapture()
            Intellectus.install(sink: capture)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let response = try #require(await dispatcher.handle(request))
            guard case .result(let result) = response.payload else {
                Issue.record("moot_recall_shaped must return a result: \(response.payload)")
                return
            }
            #expect(
                result.objectValue?["isError"] == .bool(false),
                "moot_recall_shaped must succeed: \(result)")

            let estateTag = handle.estateUUID.uuidString
            let samples = capture.metrics.filter {
                $0.name == "neuronkit.recall.candidate_count" && $0.tags["estate"] == estateTag
            }
            #expect(
                samples.count == 1,
                "one hybridRecall pass must emit one candidate_count sample for this estate: \(samples.map(\.ts))")
            for sample in samples {
                #expect(
                    sample.ts == Self.pinnedEpochSeconds,
                    "the sample must carry the pinned dispatch now \(Self.pinnedEpochSeconds), got \(sample.ts)")
            }
        }
    }
}
