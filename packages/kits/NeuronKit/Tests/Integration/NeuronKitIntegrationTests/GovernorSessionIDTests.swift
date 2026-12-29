// GovernorSessionIDTests.swift
//
// V6 of the neuron-determinism-callers contract: every dreaming call the
// governor makes takes its session id from the injected `sessionIDSource`,
// one call per dreaming call, rather than minting one itself.
//
// The default-source test (last in the suite) omits `sessionIDSource`, so the
// public init's default `UUID().uuidString.lowercased()` supplies the id. The
// internal init has no default, so this test builds its governor through the
// public init over an in-memory estate. The id is read back from the
// dreamStart / dreamEnd markers, so no seam is needed to reach the private
// property.
//
// HARNESS
// The REM-ALPHA fire path from DreamingAlphaGateTests §1: one pending dreaming
// item, then a tick at t = 31 s, past the 30 s default timer interval.
// - V6 runs over FakeGovernorSubstrate: the fake queue holds the one item, and
//   the fake dreaming sink records the session id of each cycle bracket the
//   daemon opens and closes.
// - The default-source test and F1 open an in-memory estate: two captured
//   drawers and an external-origin recall enqueue the item. The production
//   dreaming sink writes dreamStart / dreamEnd markers into the estate audit
//   log. The in-memory backend retains that log (EstatePreferenceTableTests
//   reads the same log back), so the markers are readable through
//   GeniusLocusKit.auditEvents.
//
// F1 runs a REM-ALPHA fire, with three co-recalls and both drawers marked used,
// under a capturing Intellectus sink. It asserts a dreamed tunnel and no Think.
// It is the Swift twin of the F1 test in
// rust/tests/governor_session_id_tests.rs. It sits before the default-source test,
// which stays last in the suite.

import Foundation
import Synchronization
import Testing
@testable import GeniusLocusKit
import LocusKit
import IntellectusLib
import SubstrateTypes
@testable import NeuronKit

private let captureNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Hands out a scripted sequence of session ids, one per call. Mutex-guarded
/// because the governor's source is a @Sendable closure.
private final class GovernorSessionIDFeed: Sendable {
    private let ids: Mutex<[String]>

    init(_ ids: [String]) {
        self.ids = Mutex(ids)
    }

    /// Returns the next scripted id. Once the script runs out it returns
    /// "unscripted", so an unexpected extra call fails an assertion rather than
    /// trapping the test process.
    func next() -> String {
        ids.withLock { queue -> String in
            guard !queue.isEmpty else { return "unscripted" }
            return queue.removeFirst()
        }
    }
}

/// Records every StatSample it receives, so the F1 test can read back the think events.
/// Mirrors the capturing sink in EstateDreamingSinkTests, which is file-private there.
private final class F1ThinkCapturingSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        recorded.append(sample)
    }

    var samples: [StatSample] {
        lock.lock(); defer { lock.unlock() }
        return recorded
    }
}

/// One `.think` event as the sink reported it.
private struct F1ThinkEvent: Equatable {
    let rowID: String
    let nounType: Int
}

/// Every `.think` event the sink received for `estate`, in emission order. Other
/// kinds and other estates are excluded, so unrelated samples do not count.
private func f1ThinkEvents(in capturing: F1ThinkCapturingSink, estate: String) -> [F1ThinkEvent] {
    capturing.samples.compactMap { sample in
        guard case let .event(kind, nounType, rowID, sampleEstate, _) = sample,
              kind == .think, sampleEstate == estate else { return nil }
        return F1ThinkEvent(rowID: rowID, nounType: nounType)
    }
}

/// Restores global Intellectus state to (disabled, NoOpSink).
private func f1ResetIntellectus() {
    Intellectus.setEnabled(false)
    Intellectus.install(sink: NoOpSink.shared)
}

@Suite("V6 governor sessionIDSource: a REM-ALPHA fire stamps the source's id")
struct GovernorSessionIDTests {

    // MARK: - Infrastructure (as in DreamingAlphaGateTests)

    /// Capture one drawer into the estate and return its row id.
    @discardableResult
    private func capture(
        _ kit: GeniusLocusKit,
        _ handle: EstateHandle,
        content: String
    ) async throws -> RowID {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "governor-session-id-room",
            latticeAnchor: .udc("000"),
            addedBy: "governor-session-id-test",
            embeddingModelID: "test-model-v1"
        )
        return try await kit.capture(handle, frame, now: captureNow).id
    }

    /// Fire one external-origin recall, enqueueing a DreamingItem for the
    /// co-surfaced drawer set (enqueue fires only on external origin).
    private func fireRecall(
        _ kit: GeniusLocusKit,
        _ handle: EstateHandle,
        now: Date
    ) async throws {
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.currentlyBelieve], limit: 50),
            mode: .locusOnly,
            scoring: .raw,
            limit: 50,
            fallback: .failClosed,
            origin: .external
        )
        _ = try await kit.recall(handle, request, now: now)
    }

    /// Build a governor with every cadenced duty except dreaming parked at
    /// Int.max, so the dreaming path is the only one a test asserts on. A duty
    /// with no prior fire is due, so the single tick() still runs each duty
    /// once, graphCentralityScan among them; each test joins the spawned duties
    /// with `gov.stop()` inside the lock. `sessionIDSource` is passed after the
    /// defaulted `gcSweepIntervalMs` and `clock`, which keeps it in declaration
    /// order.
    private func makeGovernor(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        sessionIDSource: @escaping @Sendable () -> String
    ) -> AutonomicGovernor {
        AutonomicGovernor(
            kit: kit,
            handle: handle,
            baseTickMs: 5_000,
            graphAnalyticsIntervalMs: Int.max,
            graphCentralityIntervalMs: Int.max,
            preferenceIntervalMs: Int.max,
            topologyCadenceMs: Int.max,
            poolReduceCadenceMs: Int.max,
            topologyHandler: nil,
            topologyFingerprintLoader: nil,
            topologyGate: nil,
            graphAnalyticsHandler: nil,
            poolDirectory: nil,
            poolTableArtifactURL: nil,
            sessionIDSource: sessionIDSource
        )
    }

    /// Build a governor exactly as `makeGovernor` does, but without passing
    /// `sessionIDSource`, so the init's default closure is the id source. The
    /// argument list is otherwise identical. The pool paths stay nil, so the test
    /// never reads the real pool directory.
    private func makeGovernorWithDefaultSource(
        kit: GeniusLocusKit,
        handle: EstateHandle
    ) -> AutonomicGovernor {
        AutonomicGovernor(
            kit: kit,
            handle: handle,
            baseTickMs: 5_000,
            graphAnalyticsIntervalMs: Int.max,
            graphCentralityIntervalMs: Int.max,
            preferenceIntervalMs: Int.max,
            topologyCadenceMs: Int.max,
            poolReduceCadenceMs: Int.max,
            topologyHandler: nil,
            topologyFingerprintLoader: nil,
            topologyGate: nil,
            graphAnalyticsHandler: nil,
            poolDirectory: nil,
            poolTableArtifactURL: nil
        )
    }

    // MARK: - V6

    @Test("V6: a governor tick that fires REM-ALPHA brackets the cycle under an id from sessionIDSource")
    func governorFiredCycleBracketsUnderSourceID() async throws {
        try await withSharedIntellectusLock {
            let fake = FakeGovernorSubstrate()
            // One external-origin recall over two co-surfaced drawers → one pending item.
            await fake.queue.enqueue()

            // Harness guard: the REM-ALPHA gate needs a non-empty dreaming queue.
            // If setup enqueued nothing, fail here rather than at the marker checks.
            let pending = await fake.queue.pending
            #expect((pending ?? 0) >= 1, "setup: expected at least one pending dreaming item")

            let feed = GovernorSessionIDFeed(["gov-1", "gov-2", "gov-3"])
            let gov = fake.makeGovernor(baseTickMs: 5_000, sessionIDSource: { feed.next() })

            let report = await gov.tick(now: Date(timeIntervalSince1970: 31))
            // Join the duties this tick spawned inside the lock, so no emit
            // (the ALPHA cycle's among them) outlives it.
            await gov.stop()
            #expect(report.dreamingFired, "pending > 0 and timer due must fire the REM-ALPHA cycle")

            let brackets = await fake.dreamingSink.brackets
            let ids = brackets.map(\.sessionID)

            #expect(ids.isEmpty == false,
                "a fired REM-ALPHA cycle must write dream bracket markers")
            #expect(ids.allSatisfy { $0.hasPrefix("gov-") },
                "every bracket must carry an id produced by sessionIDSource; got \(ids)")
            // The first dreaming call takes the first scripted id. The count is
            // exactly one start and one end under that id.
            #expect(brackets.filter { $0 == GovernorFakeBracket(hook: "start", sessionID: "gov-1") }.count == 1,
                "the first fire must open one bracket under gov-1")
            #expect(brackets.filter { $0 == GovernorFakeBracket(hook: "end", sessionID: "gov-1") }.count == 1,
                "the first fire must close one bracket under gov-1")
        }
    }

    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // Reads the dreamed tunnel written by the real sink.
    @Test("F1: a governor REM-ALPHA tick writes a dreamed tunnel without Think")
    func f1GovernorTickWritesDreamWithoutThink() async throws {
        let (kit, handle, now) = try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeGovernorEstate(
                ownerIdentifier: "governor-session-id-test", now: captureNow)
            let first = try await capture(kit, handle, content: "REM-ALPHA session-id content A")
            let second = try await capture(kit, handle, content: "REM-ALPHA session-id content B")
            // One fixed instant drives the recalls, the used marks and the tick, so
            // every trace sits inside the reader's window. Three co-recalls meet the
            // default minAttempts of 3. Marking both drawers used gives each evidence
            // target reward 1.0. The contrastive score is then about 0.88 (temperature
            // 0.2, baseline 0.6), which clears the default minConfidence of 0.7.
            let now = captureNow
            for _ in 0..<3 {
                try await fireRecall(kit, handle, now: now)
            }
            _ = try await kit.markRecallUsed(handle, target: first, now: now)
            _ = try await kit.markRecallUsed(handle, target: second, now: now)

            let pending = await kit.dreamingQueuePendingCount(for: handle)
            #expect((pending ?? 0) >= 1, "setup: expected at least one pending dreaming item")
            return (kit, handle, now)
        }
        let capturing = F1ThinkCapturingSink()
        let feed = GovernorSessionIDFeed(["gov-1", "gov-2", "gov-3"])
        let gov = makeGovernor(kit: kit, handle: handle, sessionIDSource: { feed.next() })

        try await withIntellectusLock {
            Intellectus.install(sink: capturing)
            Intellectus.setEnabled(true)
            defer { f1ResetIntellectus() }

            let report = await gov.tick(now: now)
            // Join the duties this tick spawned inside the lock, so no emit
            // (graphCentralityScan's `centrality.score` among them) outlives it.
            await gov.stop()
            #expect(report.dreamingFired, "pending > 0 and timer due must fire the REM-ALPHA cycle")

            #expect(try await kit.recallProposals(handle).isEmpty)
            let tunnels = try await kit.allTunnels(in: handle)
            #expect(tunnels.count == 1)
            #expect(tunnels.first?.isDreamed == true)
            #expect(tunnels.first?.isRetired == false)
            #expect(f1ThinkEvents(in: capturing, estate: handle.estateUUID.uuidString).isEmpty)
        }
    }

    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // The public-init default takes a live estate.
    @Test("default sessionIDSource: a REM-ALPHA fire stamps a lowercase hyphenated UUID")
    func defaultSourceStampsLowercaseHyphenatedUUID() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeGovernorEstate(
                ownerIdentifier: "governor-session-id-test", now: captureNow)
            try await capture(kit, handle, content: "REM-ALPHA session-id content A")
            try await capture(kit, handle, content: "REM-ALPHA session-id content B")
            try await fireRecall(kit, handle, now: captureNow)

            let pending = await kit.dreamingQueuePendingCount(for: handle)
            #expect((pending ?? 0) >= 1, "setup: expected at least one pending dreaming item")

            let gov = makeGovernorWithDefaultSource(kit: kit, handle: handle)
            let report = await gov.tick(now: Date(timeIntervalSince1970: 31))
            // Join the duties this tick spawned inside the lock, so no emit
            // (graphCentralityScan's `centrality.score` among them) outlives it.
            await gov.stop()
            #expect(report.dreamingFired, "pending > 0 and timer due must fire the REM-ALPHA cycle")

            let events = try await kit.auditEvents(handle, after: nil, limit: 10_000)
            let brackets = events.filter { $0.verb == "dreamStart" || $0.verb == "dreamEnd" }
            #expect(brackets.contains { $0.verb == "dreamStart" },
                "a fired REM-ALPHA cycle must write a dreamStart marker")

            // Each bracket reason is "session=<id>". The id is the default closure's
            // output, which must be lowercase and hyphenated (`.lowercased()` on
            // `UUID().uuidString`). Uppercase or unhyphenated output fails here.
            for event in brackets {
                let reason = event.reason ?? ""
                #expect(reason.hasPrefix("session="),
                    "bracket reason must start with session=; got '\(reason)'")
                let id = String(reason.dropFirst("session=".count))
                #expect(id.wholeMatch(of: /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/) != nil,
                    "default session id must match ^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$; got '\(id)'")
            }
        }
    }
}
