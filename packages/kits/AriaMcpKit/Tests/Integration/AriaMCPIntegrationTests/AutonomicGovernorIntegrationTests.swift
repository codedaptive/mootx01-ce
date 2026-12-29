// AutonomicGovernorIntegrationTests.swift
//
// Integration tests of the resident Autonomic Governor's topology snapshot
// duty that wait on the real clock for its detached Task: the gate-false skip
// sleeps 200 ms before checking the handler never ran, and the restart skip
// polls for the fingerprint load and then sleeps one second for a write that
// must not come. Their result depends on how soon the cooperative pool runs
// the duty, so they are integration, not unit (rule 11). The rest of the
// governor tests drive `tick(now:)` with no wall-clock wait and are in the
// unit target (Tests/AriaMCPTests/AutonomicGovernorTests.swift).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import AriaMCPTestSupport
@testable import AriaMCP

/// The topology duty's skip paths, observed by waiting on the real clock for
/// the detached duty after a `tick(now:)`.
@Suite("Autonomic governor", .serialized, .scratchDirectory)
struct AutonomicGovernorTests {

    @Test func topologyGateFalseSkipsTheDuty() async throws {
        // Gate (the live monitoring flag) returning false must skip the duty
        // entirely — the handler never fires even at a due cadence.
        let (kit, handle) = try await makeGovernorEstate()
        let counter = CallCounter()
        let governor = AutonomicGovernor(
            kit: kit, handle: handle, baseTickMs: 0,
            topologyCadenceMs: 0,
            topologyHandler: { _, _, _, _ in await counter.increment() },
            topologyGate: { false },
            poolDirectory: nil,
            poolTableArtifactURL: nil,
            clock: { Date(timeIntervalSince1970: 14_000_000) })
        _ = await governor.tick(now: Date(timeIntervalSince1970: 14_000_000))
        // The duty runs in a detached Task; give it a bounded window to
        // (incorrectly) fire before asserting it did not.
        try await Task.sleep(nanoseconds: 200_000_000)
        #expect(await counter.count == 0, "Gate false must skip the topology duty")
    }

    @Test func topologyRestartLoadsFingerprintAndSkipsRecompute() async throws {
        // A FRESH governor (simulating a process restart) loads the persisted
        // fingerprint on its first duty and skips the recompute when the estate is
        // unchanged. Proves the persist→load→skip chain holds across the governor's
        // in-memory state boundary.
        let (kit, handle) = try await makeGovernorEstate()
        // Non-empty estate so the fingerprint is a meaningful, stable value.
        _ = try await kit.capture(handle, CaptureFrame(
            content: "restart-skip probe", channel: .typed, room: "gov-test",
            latticeAnchor: .udc("510"),
            addedBy: "test", embeddingModelID: "test-model-v1"), now: pinnedCaptureInstant)

        // Shared "disk" across both governor lifetimes: persisted fingerprint +
        // a write counter standing in for the snapshot generatedTs advancing.
        let disk = FingerprintStore()
        let handler: @Sendable (String, Date, Data, String) async -> Void = { _, _, _, fp in
            await disk.persist(fp)
        }
        let loader: @Sendable () async -> String? = { await disk.load() }

        // First "process": governor computes and persists the fingerprint.
        let governor1 = AutonomicGovernor(
            kit: kit, handle: handle, topologyCadenceMs: 0,
            topologyHandler: handler, topologyFingerprintLoader: loader,
            poolDirectory: nil, poolTableArtifactURL: nil)
        _ = await governor1.tick(now: Date(timeIntervalSince1970: 16_000_000))
        // Wait for the detached duty to persist rather than sleeping a fixed time.
        #expect(try await eventually { await disk.writeCount == 1 },
                "First governor must persist one snapshot")

        // Second "process": a brand-new governor (no in-memory fingerprint) on the
        // same disk + unchanged estate. Its first duty loads the persisted
        // fingerprint, finds it matches, and skips the write.
        let governor2 = AutonomicGovernor(
            kit: kit, handle: handle, topologyCadenceMs: 0,
            topologyHandler: handler, topologyFingerprintLoader: loader,
            poolDirectory: nil, poolTableArtifactURL: nil)
        let loadsBefore = await disk.loadCount
        _ = await governor2.tick(now: Date(timeIntervalSince1970: 16_000_600))
        // A skip leaves nothing to observe: the duty returns a token equal to the
        // loaded fingerprint and never calls the handler. So first wait until
        // governor2's duty has loaded the persisted fingerprint, which shows the
        // duty started (the load comes before the comparison, so it does not
        // show the duty finished), then allow one second for a write that must
        // not come. A wrong write delayed past that second by a busy pool would
        // still go unseen; the governor exposes no completion signal for the
        // skip path.
        #expect(try await eventually { await disk.loadCount > loadsBefore },
                "Second governor's duty must load the persisted fingerprint")
        try await Task.sleep(nanoseconds: 1_000_000_000)
        #expect(await disk.writeCount == 1,
                "Restart with unchanged estate must skip recompute (loaded fingerprint matched)")
    }
}

// MARK: - Test helper types

/// Actor-isolated stand-in for the persisted topology fingerprint "disk".
/// `persist` mirrors the StatsStore write (counts writes so a skip is observable);
/// `load` mirrors the one-shot fingerprint loader a restarting governor calls, and
/// counts loads so a test can wait until a governor's duty has actually run.
private actor FingerprintStore {
    private(set) var value: String? = nil
    private(set) var writeCount = 0
    private(set) var loadCount = 0
    func persist(_ fp: String) { value = fp; writeCount += 1 }
    func load() -> String? { loadCount += 1; return value }
}

/// Polls `condition` every 10 ms until it holds or `timeout` passes, and returns
/// whether it held. The topology duty runs in a detached Task, so how soon it
/// finishes depends on how busy the cooperative pool is. The package's heavy
/// import tests run beside this suite and can delay it by seconds, so a fixed
/// sleep is not a reliable wait.
private func eventually(timeout: Duration = .seconds(30),
                        _ condition: @Sendable () async -> Bool) async throws -> Bool {
    let clock = ContinuousClock()
    let deadline = clock.now.advanced(by: timeout)
    while clock.now < deadline {
        if await condition() { return true }
        try await Task.sleep(for: .milliseconds(10))
    }
    return await condition()
}
