import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import IntellectusLib
import SubstrateTypes
@testable import NeuronKit

private let captureNow = Date(timeIntervalSince1970: 1_700_000_000)

// MARK: - Capturing sink (local to this file)

/// Records every received StatSample. Thread-safe via NSLock.
private final class CapturingSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var _samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        _samples.append(sample)
    }

    var samples: [StatSample] {
        lock.lock(); defer { lock.unlock() }
        return _samples
    }
}

/// Restore global Intellectus state to (disabled, NoOpSink).
private func resetIntellectus() {
    Intellectus.setEnabled(false)
    Intellectus.install(sink: NoOpSink.shared)
}

/// The estate identity the Think tests pin, as uppercase hyphenated text. This is
/// the rendering `UUID.uuidString` produces, and the S-57 ruling fixes it for estate
/// ids in NeuronKit Think events and emission tags. The Rust port must render the
/// same text.
private let pinnedEstateText = "6BA7B810-9DAD-11D1-80B4-00C04FD430C8"

/// Tests the sink's forwarding and telemetry through injected estate writes.
/// A daemon cycle validates the production adapters against a live estate;
/// the diary-time test reads back the stored fractional cycle instant.
@Suite("EstateDreamingSink — production adapter integration")
struct EstateDreamingSinkTests {

    // MARK: - Infrastructure

    /// Opens a fresh in-memory estate for the daemon-cycle and diary-time tests.
    private func makeKit() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dreaming-sink-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: captureNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: captureNow)
        return (kit, handle)
    }

    private func captureFrame(content: String, room: String = "sink-test") -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: .udc("547"),
            addedBy: "sink-test",
            embeddingModelID: "test-model-v1"
        )
    }

    private let testNow = Date(timeIntervalSince1970: 1_000_000)

    @Test func dreamSinkCreatesDreamedTunnelForPassingPair() async throws {
        let (kit, handle) = try await makeKit()
        let a = try await kit.capture(handle, captureFrame(content: "alpha"), now: captureNow).id
        let b = try await kit.capture(handle, captureFrame(content: "beta"), now: captureNow).id
        let sink = EstateDreamingSink(handle: handle, kit: kit)
        try await sink.writeDreamedTunnels([DreamTunnelPair(sourceDrawerID: a, targetDrawerID: b)], changedBy: "dreaming-daemon", now: testNow)
        let tunnels = try await kit.allTunnels(in: handle)
        #expect(tunnels.count == 1)
        let tunnel = try #require(tunnels.first)
        #expect(tunnel.sourceDrawerId == a && tunnel.targetDrawerId == b)
        #expect(tunnel.isDreamed && !tunnel.isRetired)
        #expect(try await kit.recallProposals(handle).isEmpty)
    }

    @Test func dreamSinkRevivesRetiredDreamedPair() async throws {
        let (kit, handle) = try await makeKit()
        let a = try await kit.capture(handle, captureFrame(content: "alpha"), now: captureNow).id
        let b = try await kit.capture(handle, captureFrame(content: "beta"), now: captureNow).id
        let sink = EstateDreamingSink(handle: handle, kit: kit)
        let pair = DreamTunnelPair(sourceDrawerID: a, targetDrawerID: b)
        try await sink.writeDreamedTunnels([pair], changedBy: "dreaming-daemon", now: testNow)
        let first = try #require(try await kit.allTunnels(in: handle).first)
        try await sink.retireTunnel(id: first.id, changedBy: "dreaming-daemon", now: testNow)
        #expect(try await kit.allTunnels(in: handle).first?.isRetired == true)
        try await sink.writeDreamedTunnels([pair], changedBy: "dreaming-daemon", now: testNow.addingTimeInterval(60))
        let tunnels = try await kit.allTunnels(in: handle)
        #expect(tunnels.count == 1)
        #expect(tunnels.first?.id == first.id)
        #expect(tunnels.first?.isDreamed == true)
        #expect(tunnels.first?.isRetired == false)
    }

    @Test func dreamSinkErrorSurfacesAsDocumented() async throws {
        let (kit, handle) = try await makeKit()
        try await kit.close(handle)
        let sink = EstateDreamingSink(handle: handle, kit: kit)
        do {
            try await sink.writeDreamedTunnels([DreamTunnelPair(sourceDrawerID: "a", targetDrawerID: "b")], changedBy: "dreaming-daemon", now: testNow)
            Issue.record("closed handle accepted a dream write")
        } catch GeniusLocusKitError.estateNotOpen(let estateUUID) {
            #expect(estateUUID == handle.estateUUID)
        }
    }

    @Test func dreamSinkDeclaredPairBlocksCreation() async throws {
        let (kit, handle) = try await makeKit()
        let a = try await kit.capture(handle, captureFrame(content: "alpha"), now: captureNow).id
        let b = try await kit.capture(handle, captureFrame(content: "beta"), now: captureNow).id
        let declared = try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "w", sourceRoom: "sink-test", targetWing: "w", targetRoom: "sink-test",
            label: "declared", addedBy: "user", sourceDrawerId: b, targetDrawerId: a, kind: .references), now: testNow)
        #expect(!declared.isDreamed)
        try await EstateDreamingSink(handle: handle, kit: kit).writeDreamedTunnels(
            [DreamTunnelPair(sourceDrawerID: a, targetDrawerID: b)], changedBy: "dreaming-daemon", now: testNow)
        let tunnels = try await kit.allTunnels(in: handle)
        #expect(tunnels.count == 1)
        #expect(tunnels.first == declared)
    }

    @Test func nonTunnelProposalStillGoesToPropose() async throws {
        let (kit, handle) = try await makeKit()
        let a = try await kit.capture(handle, captureFrame(content: "alpha"), now: captureNow).id
        try await EstateDreamingSink(handle: handle, kit: kit).propose(
            ProposeFrame(target: a, kind: .miningPattern, justification: "pattern"), now: testNow)
        let proposals = try await kit.recallProposals(handle)
        #expect(proposals.count == 1)
        let proposal = try #require(proposals.first)
        #expect(proposal.filedAt == testNow)
        #expect(try await kit.allTunnels(in: handle).isEmpty)
    }

    // MARK: - § 2b  Cycle instant reaches the stored diary entry, in ms

    /// The cycle instant 2026-03-14T15:09:26.535Z, with a sub-second part so
    /// that a whole-second comparison cannot hide a unit error.
    private let cycleInstant = Date(timeIntervalSince1970: 1_773_500_966.535)

    /// The same instant as whole epoch milliseconds, written as a literal so
    /// the expectation does not pass through the Double conversion under test.
    private let cycleInstantMillis: Int64 = 1_773_500_966_535

    /// Whole epoch milliseconds of a stored `Date`, rounded to the nearest
    /// millisecond. Rounding rather than truncation, so a Double product that
    /// lands a fraction of a millisecond below the whole value cannot drop one.
    private func epochMillis(_ date: Date) throws -> Int64 {
        try #require(Int64(exactly: (date.timeIntervalSince1970 * 1000).rounded()))
    }

    // Builds the entry as DreamingDaemon's cycle does (filedAt: now), records it
    // through the sink, and reads it back through the estate. The stored time
    // must be the cycle instant at millisecond precision.
    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // Reads the stored millisecond value back from the estate.
    @Test("recordCycleDiary stores the cycle instant as the dreaming diary entry's time, in ms")
    func dreamingSinkStampsDiaryEntryWithCycleInstant() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeKit()
            let sink = EstateDreamingSink(handle: handle, kit: kit)
            let entry = DiaryEntry(
                agentName: "dreaming-daemon",
                entry: "dreaming cycle 1: considered 2, proposed 1, suppressed 0, below-threshold 0",
                topic: "dreaming-cycle",
                wing: "wing_dreaming-daemon",
                room: "diary",
                filedAt: cycleInstant,
                embeddingModelID: ""
            )
            try await sink.recordCycleDiary(entry, now: cycleInstant)
            let entries = try await kit.readDiaryEntries(
                in: handle,
                agentName: "dreaming-daemon",
                lastN: 10,
                now: cycleInstant
            )
            #expect(entries.count == 1)
            let stored = try #require(entries.first)
            let storedMillis = try epochMillis(stored.filedAt)
            #expect(storedMillis == cycleInstantMillis,
                "diary filedAt must equal the cycle instant in ms (\(cycleInstantMillis)); got \(storedMillis)")
        }
    }

    // MARK: - § 3  Integration: DreamingDaemon with real sink + real reader

    // triggerDreamingCycle() emits to the global Intellectus singleton.
    // Acquires the shared Intellectus lock to exclude telemetry captures
    // that have enabled monitoring.
    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // One dreaming-sink round trip uses a live estate.
    @Test("integration: DreamingDaemon with EstateDreamingSink triggers a cycle and lands data")
    func integrationDaemonCycleLandsData() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeKit()

            // Capture two drawers so the external-origin recall can surface them.
            let room = "dreaming-test-room"
            _ = try await kit.capture(handle, captureFrame(content: "dreaming test drawer A", room: room), now: captureNow)
            _ = try await kit.capture(handle, captureFrame(content: "dreaming test drawer B", room: room), now: captureNow)

            // Fire an external-origin recall to enqueue a DreamingItem.
            // B-10a: dreaming enqueue fires ONLY on external-origin requests.
            // Filter: `currentlyBelieve` — returns all live drawers in the estate.
            // Both captured drawers surface, so enqueueDreamingItem is called
            // with ≥ 2 distinct ids and a DreamingItem lands in the queue.
            let recallRequest = GLKRecallRequest(
                frame: RecallFrame(
                    filterChain: [.currentlyBelieve],
                    limit: 10
                ),
                mode: .locusOnly,
                scoring: .raw,
                limit: 10,
                fallback: .failClosed,
                origin: .external
            )
            _ = try await kit.recall(handle, recallRequest, now: captureNow)

            // Build the production adapter pair (reader drains the enqueued item).
            let reader = EstateDreamingReader(handle: handle, kit: kit)
            let sink = EstateDreamingSink(handle: handle, kit: kit)
            let policyStore = InMemoryDreamingPolicyStore()
            let daemon = NeuronKit.dreamingDaemon(
                reader: reader,
                sink: sink,
                policyStore: policyStore
            )

            // Lenient policy: min_attempts=1 so one co-recall event is sufficient.
            try await daemon.registerDreamingPolicy(
                minSuccessRate: 0.0,
                minConfidence: 0.0,
                minAttempts: 1
            )

            let report = try await daemon.triggerDreamingCycle(now: testNow, sessionID: "test-cycle")

            // The cycle must have drained the enqueued window, considered the
            // pair, and emitted exactly one diary entry.
            #expect(report.candidatesConsidered >= 1, "should consider the drained drawer pair")
            #expect(report.diaryEntry.agentName == "dreaming-daemon")

            // Diary entry must be in the estate.
            let diaryEntries = try await kit.readDiaryEntries(
                in: handle,
                agentName: "dreaming-daemon",
                lastN: 10,
                now: testNow
            )
            #expect(diaryEntries.count == 1, "exactly one diary entry per cycle")
            #expect(diaryEntries[0].topic == "dreaming-cycle")
        }
    }

    // MARK: - § 6  Cycle-level think emission (TEL-02)

    // ALPHA writes dreamed tunnels without Think events; THETA still emits one
    // Think event per stored proposal, carrying the stored proposal ID.

    // A fresh daemon has no prior timer tick, so the first pump call fires and
    // runs the ALPHA cycle through the sink with injected writes.
    @Test("pump writes dreamed tunnels without proposals or Think events")
    func pumpWritesDreamsWithoutThink() async throws {
        let writes = DreamingAdapterWrites(estateUUID: try #require(UUID(uuidString: pinnedEstateText)))
        let ids = ["drawer-a", "drawer-b", "drawer-c", "drawer-d"]
        let daemon = DreamingDaemon(
            reader: ScriptedDreamingReader(
                traces: ids.map { thinTrace($0, used: true) },
                windowBatches: [strongPairWindows(ids)]
            ),
            sink: writes.makeSink(),
            policyStore: InMemoryDreamingPolicyStore()
        )
        let capturing = CapturingSink()

        try await withIntellectusLock {
            Intellectus.install(sink: capturing)
            Intellectus.setEnabled(true)
            defer { resetIntellectus() }

            let maybeReport = try await daemon.pump(now: thinCycleNow, sessionID: "think-pump")
            let report = try #require(maybeReport, "the first pump call on a fresh daemon must fire")
            #expect(report.proposalsEmitted.isEmpty)
            #expect(report.dreamedTunnelPairs.count == 2)
            #expect(await writes.proposals.isEmpty)
            #expect(await writes.dreamedCandidates.count == 2)
            #expect(thinkEvents(in: capturing, estate: pinnedEstateText).isEmpty)
        }
    }

    // On an event-mode daemon, pumpOnEvent fires when the observation count
    // reaches the policy's eventObservationThreshold. The count passed here is
    // exactly that threshold, so the test sits on the boundary that opens the gate.
    @Test("pumpOnEvent writes dreamed tunnels without proposals or Think events")
    func pumpOnEventWritesDreamsWithoutThink() async throws {
        let writes = DreamingAdapterWrites(estateUUID: try #require(UUID(uuidString: pinnedEstateText)))
        let ids = ["drawer-a", "drawer-b", "drawer-c", "drawer-d"]
        // Default gates, so the strong pairs clear and the event threshold is 1.
        let policy = DreamingPolicy()
        let daemon = DreamingDaemon(
            reader: ScriptedDreamingReader(
                traces: ids.map { thinTrace($0, used: true) },
                windowBatches: [strongPairWindows(ids)]
            ),
            sink: writes.makeSink(),
            policyStore: InMemoryDreamingPolicyStore(policy),
            triggerMode: .event,
            policy: policy
        )
        let capturing = CapturingSink()

        try await withIntellectusLock {
            Intellectus.install(sink: capturing)
            Intellectus.setEnabled(true)
            defer { resetIntellectus() }

            let maybeReport = try await daemon.pumpOnEvent(
                observationCount: policy.eventObservationThreshold,
                now: thinCycleNow,
                sessionID: "think-event"
            )
            let report = try #require(maybeReport, "pumpOnEvent at the threshold must fire")
            #expect(report.proposalsEmitted.isEmpty)
            #expect(report.dreamedTunnelPairs.count == 2)
            #expect(await writes.proposals.isEmpty)
            #expect(await writes.dreamedCandidates.count == 2)
            #expect(thinkEvents(in: capturing, estate: pinnedEstateText).isEmpty)
        }
    }

    // runThetaCycle pairs every used drawer in the 24 h window. The relaxed gates
    // (one attempt, confidence 0.1) are the ones DreamingProposalNowTests uses, so
    // the THETA pairs clear and emit.
    @Test("runThetaCycle emits one think event per stored proposal, carrying the stored id")
    func thetaCycleEmitsThinkPerProposalWithStoredId() async throws {
        let writes = DreamingAdapterWrites(estateUUID: try #require(UUID(uuidString: pinnedEstateText)))
        let ids = ["drawer-a", "drawer-b", "drawer-c", "drawer-d"]
        let policy = DreamingPolicy(
            minSuccessRate: 0.1, minConfidence: 0.1, minAttempts: 1, tickIntervalMs: 30_000)
        let daemon = DreamingDaemon(
            reader: ScriptedDreamingReader(traces: ids.map { thinTrace($0, used: true) }),
            sink: writes.makeSink(),
            rewardSource: RecallTraceRewardSource(),
            policyStore: InMemoryDreamingPolicyStore(policy),
            policy: policy
        )
        let capturing = CapturingSink()

        try await withIntellectusLock {
            Intellectus.install(sink: capturing)
            Intellectus.setEnabled(true)
            defer { resetIntellectus() }

            let maybeReport = try await daemon.runThetaCycle(now: thinCycleNow)
            let report = try #require(maybeReport, "THETA with four used drawers must run a cycle")
            try await expectOneThinkPerStoredProposal(
                writes: writes,
                capturing: capturing,
                emittedCount: report.proposalsEmitted.count
            )
        }
    }

    /// The cycle's reported proposal count and Think events must agree with the
    /// fake write's stored rows, including their IDs, estate, noun and cycle time.
    private func expectOneThinkPerStoredProposal(
        writes: DreamingAdapterWrites,
        capturing: CapturingSink,
        emittedCount: Int
    ) async throws {
        let stored = await writes.proposals
        #expect(!stored.isEmpty, "the cycle must persist at least one proposal")
        #expect(stored.count == emittedCount,
            "stored proposals must match the report's emitted count \(emittedCount); got \(stored.count)")

        // The write fixture and the sink must share the pinned estate identity.
        #expect(writes.estateUUID.uuidString == pinnedEstateText,
            "the cycle's estate must be the pinned estate \(pinnedEstateText); got \(writes.estateUUID.uuidString)")
        let events = thinkEvents(in: capturing, estate: pinnedEstateText)
        #expect(events.count == stored.count,
            "one .think event per stored proposal; got \(events.count) events for \(stored.count) proposals")
        #expect(Set(events.map(\.rowID)) == Set(stored.map(\.id)),
            "event rowIDs must equal the stored proposal ids")
        #expect(events.allSatisfy { $0.nounType == Int(NounType.proposal.rawValue) },
            "every think event must carry NounType.proposal")
        #expect(events.allSatisfy { $0.estate == pinnedEstateText },
            "every think event must carry the pinned estate text \(pinnedEstateText)")
        #expect(events.allSatisfy { $0.ts == thinCycleNow.timeIntervalSince1970 },
            "every think event must carry the cycle's now (\(thinCycleNow.timeIntervalSince1970))")
    }
}

// MARK: - § 6 helpers

/// Fixed cycle clock for § 6. It is fractional, so a whole-second truncation or a
/// milliseconds-for-seconds unit error in the emitted `ts` cannot match by chance.
/// 1_800_000_000.5 is exact in binary floating point, so the equality check is exact.
private let thinCycleNow = Date(timeIntervalSince1970: 1_800_000_000.5)

/// A `RecallTraceItem` for `target` stamped at the § 6 cycle clock, with the
/// `used` bit set or clear.
private func thinTrace(_ target: String, used: Bool) -> RecallTraceItem {
    RecallTraceItem(
        target: target,
        recalledAt: thinCycleNow,
        operationalBitmap: used ? RecallTraceItem.flagUsed : 0
    )
}

/// The drained windows for two strong pairs, each pair co-recalled three times.
/// Three co-recalls meet the default `minAttempts` of 3, so under the default
/// policy each pair yields one dreamed tunnel. This is the ALPHA fixture from
/// DreamingProposalNowTests with synthetic drawer IDs.
private func strongPairWindows(_ ids: [String]) -> [[String]] {
    let pairOne = [ids[0], ids[1]]
    let pairTwo = [ids[2], ids[3]]
    return [pairOne, pairOne, pairOne, pairTwo, pairTwo, pairTwo]
}

/// One `.think` event as the sink reported it.
private struct ThinkEventRecord: Equatable {
    let rowID: String
    let nounType: Int
    let estate: String
    let ts: Double
}

/// Every `.think` event the captured sink received for `estate`, in emission
/// order. Other kinds and other estates are excluded, so a cycle's metric samples
/// do not count as think events.
private func thinkEvents(in capturing: CapturingSink, estate: String) -> [ThinkEventRecord] {
    capturing.samples.compactMap { sample in
        guard case let .event(kind, nounType, rowID, sampleEstate, ts) = sample,
              kind == .think, sampleEstate == estate else { return nil }
        return ThinkEventRecord(rowID: rowID, nounType: nounType, estate: sampleEstate, ts: ts)
    }
}
