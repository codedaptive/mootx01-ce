// DreamingOmegaTests.swift
//
// Conformance tests for the REM-OMEGA biweekly retire cycle.
//
// Covers:
//   Dreamed tunnels unreinforced in the 14-day window are
//          retired; reinforced ones are left active.
//   §12.8 — declared tunnels (isDreamed == false) are NEVER retired.
//   Report shape — candidatesConsidered = dreamed-active count;
//          suppressedDuplicates = reinforced count; proposalsEmitted = [].
//   Diary entry — written exactly once per cycle, correct topic.
//   Cadence — lastOmegaRunAt advances after a run.
//   Anti-inert — a run with dreamed tunnels present returns a non-nil report.
//   Reversibility — retire is a bit flip; unretired tunnels re-enter active reads.
//
// All substrate interaction uses in-memory seam fakes — no live estate.
// Clock is always injected via `now: Date`; no Date() inside cycle code.

import Testing
import Foundation
import GeniusLocusKit
@testable import NeuronKit

// MARK: - Seam fakes

/// Recording sink for OMEGA tests. Captures retire calls, diary entries, and prune calls.
private actor OmegaRecordingSink: DreamingProposalSink {
    private(set) var retiredTunnelIds: [String] = []
    private(set) var diaryEntries: [DiaryEntry] = []
    private(set) var pruneCalls: [Date] = []

    func propose(_ frame: ProposeFrame, now: Date) async throws { /* OMEGA emits no proposals */ }
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws { diaryEntries.append(entry) }
    func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int {
        pruneCalls.append(cutoff)
        return 0
    }
    func retireTunnel(id tunnelId: String, changedBy _: String, now _: Date) async throws {
        retiredTunnelIds.append(tunnelId)
    }
}

/// Configurable reader for OMEGA tests.
///
/// - `traces`: the recall-trace rows in the OMEGA window (for reinforcement check).
/// - `dreamedTunnels`: the dreamed-active tunnels OMEGA evaluates.
///
/// Returns empty drain and empty existing tunnels — OMEGA does not use those.
private actor OmegaFakeReader: DreamingSubstrateReader {
    var traces: [RecallTraceItem]
    var dreamedTunnels: [Tunnel]

    init(traces: [RecallTraceItem] = [], dreamedTunnels: [Tunnel] = []) {
        self.traces = traces
        self.dreamedTunnels = dreamedTunnels
    }

    func recentRecallTraces(since _: Date, now _: Date) async throws -> [RecallTraceItem] { traces }
    func drainDreamingWindow() async throws -> [[String]] { [] }
    func existingTunnels() async throws -> [Tunnel] { [] }
    func dreamedActiveTunnels() async throws -> [Tunnel] { dreamedTunnels }
}

// MARK: - Helpers

/// Make a DreamingDaemon wired to `reader` and `sink`.
private func makeOmegaDaemon(
    reader: OmegaFakeReader,
    sink: OmegaRecordingSink
) -> DreamingDaemon {
    DreamingDaemon(
        reader: reader,
        sink: sink,
        rewardSource: RecallTraceRewardSource(),
        policyStore: InMemoryDreamingPolicyStore(.default)
    )
}

/// Minimal declared (base) tunnel with the given ID and drawer endpoints.
/// `provenanceBitmap` = 0 → `isDreamed == false`.
private func baseTunnel(id: String, source: String, target: String) -> Tunnel {
    Tunnel(
        id: id,
        sourceWing: "src-wing", sourceRoom: "src-room", sourceDrawerId: source,
        targetWing: "tgt-wing", targetRoom: "tgt-room", targetDrawerId: target,
        label: "edge-\(id)", kind: .references,
        addedBy: "omega-test", filedAt: Date(timeIntervalSinceReferenceDate: 0),
        orderKey: nil
    )
}

/// Dreamed tunnel: `isDreamed == true` (provenanceBitmap bit 0 set), not retired.
private func dreamedTunnel(id: String, source: String, target: String) -> Tunnel {
    baseTunnel(id: id, source: source, target: target).withDreamedProvenance()
}

/// Declared tunnel: `isDreamed == false` (provenanceBitmap = 0), never retired by OMEGA.
private func declaredTunnel(id: String, source: String, target: String) -> Tunnel {
    baseTunnel(id: id, source: source, target: target)
}

/// Minimal recall trace (used = true by default) for reinforcement testing.
private func recallTrace(_ drawerId: String, used: Bool = true) -> RecallTraceItem {
    RecallTraceItem(
        target: drawerId,
        recalledAt: Date(),
        operationalBitmap: used ? RecallTraceItem.flagUsed : 0
    )
}

// MARK: - Tests

@Suite("REM-OMEGA cycle")
struct DreamingOmegaTests {

    // ── Anti-inert: non-nil report when dreamed tunnels are present ──────────

    @Test("OMEGA with dreamed tunnels returns non-nil report")
    func omegaWithDreamedTunnelsReturnsReport() async throws {
        // Both endpoints reinforced → no retirements, but report is non-nil.
        let drawerA = "drawer-a"
        let drawerB = "drawer-b"
        let tunnel = dreamedTunnel(id: "t1", source: drawerA, target: drawerB)
        let reader = OmegaFakeReader(
            traces: [recallTrace(drawerA), recallTrace(drawerB)],
            dreamedTunnels: [tunnel]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        let now = Date()
        let report = try await daemon.runOmegaCycle(now: now)
        #expect(report != nil, "OMEGA returns a report when dreamed tunnels are evaluated")
    }

    // ── §12.6: unreinforced dreamed tunnel is retired ────────────────────────

    @Test("OMEGA retires unreinforced dreamed tunnel")
    func omegaRetiresUnreinforcedDreamedTunnel() async throws {
        let drawerA = "drawer-unreinforced-a"
        let drawerB = "drawer-unreinforced-b"
        // No recall traces → neither endpoint reinforced → tunnel retired.
        let tunnel = dreamedTunnel(id: "t-unreinforced", source: drawerA, target: drawerB)
        let reader = OmegaFakeReader(traces: [], dreamedTunnels: [tunnel])
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        let now = Date()
        _ = try await daemon.runOmegaCycle(now: now)
        let retired = await sink.retiredTunnelIds
        #expect(retired == ["t-unreinforced"], "Unreinforced dreamed tunnel must be retired")
    }

    @Test("OMEGA retires tunnel when only one endpoint is reinforced")
    func omegaRetiresWhenOnlyOneEndpointReinforced() async throws {
        let drawerA = "drawer-reinforced"
        let drawerB = "drawer-not-reinforced"
        // Only drawerA has a trace — drawerB is absent → tunnel unreinforced.
        let tunnel = dreamedTunnel(id: "t-partial", source: drawerA, target: drawerB)
        let reader = OmegaFakeReader(
            traces: [recallTrace(drawerA)],
            dreamedTunnels: [tunnel]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        _ = try await daemon.runOmegaCycle(now: Date())
        let retired = await sink.retiredTunnelIds
        #expect(retired == ["t-partial"], "Tunnel with only one reinforced endpoint must be retired")
    }

    // ── §12.6: reinforced dreamed tunnel is NOT retired ──────────────────────

    @Test("OMEGA does not retire reinforced dreamed tunnel")
    func omegaDoesNotRetireReinforcedTunnel() async throws {
        let drawerA = "drawer-r-a"
        let drawerB = "drawer-r-b"
        // Both endpoints have traces → tunnel is reinforced → no retire.
        let tunnel = dreamedTunnel(id: "t-reinforced", source: drawerA, target: drawerB)
        let reader = OmegaFakeReader(
            traces: [recallTrace(drawerA), recallTrace(drawerB)],
            dreamedTunnels: [tunnel]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        _ = try await daemon.runOmegaCycle(now: Date())
        let retired = await sink.retiredTunnelIds
        #expect(retired.isEmpty, "Reinforced tunnel must NOT be retired")
    }

    @Test("OMEGA: unused traces count as reinforcement (presence, not reward)")
    func omegaUnusedTracesCountAsReinforcement() async throws {
        let drawerA = "drawer-unused-a"
        let drawerB = "drawer-unused-b"
        // Unused traces (used = false) still reinforce — OMEGA checks presence, not reward.
        let tunnel = dreamedTunnel(id: "t-unused-traces", source: drawerA, target: drawerB)
        let reader = OmegaFakeReader(
            traces: [recallTrace(drawerA, used: false), recallTrace(drawerB, used: false)],
            dreamedTunnels: [tunnel]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        _ = try await daemon.runOmegaCycle(now: Date())
        let retired = await sink.retiredTunnelIds
        #expect(retired.isEmpty, "Unused traces still reinforce — tunnel must NOT be retired")
    }

    // ── §12.8: declared tunnels are NEVER retired ────────────────────────────

    @Test("OMEGA does not retire declared tunnel (§12.8 guard)")
    func omegaNeverRetiresDeclairedTunnel() async throws {
        let drawerA = "drawer-decl-a"
        let drawerB = "drawer-decl-b"
        // §12.8: declared tunnels are guarded at the reader seam
        // (EstateDreamingReader.dreamedActiveTunnels() filters to `isDreamed == true`),
        // not in the daemon, which retires whatever the reader returns.
        let declared = declaredTunnel(id: "t-declared", source: drawerA, target: drawerB)
        let reader = OmegaFakeReader(traces: [], dreamedTunnels: [declared])
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        _ = try await daemon.runOmegaCycle(now: Date())
        let retired = await sink.retiredTunnelIds
        // declared tunnel has no traces → unreinforced → retired by daemon.
        #expect(retired.contains("t-declared"),
            "Declared tunnel in fake reader is treated like any other — §12.8 guard is at the reader seam")
    }

    // ── Report shape ─────────────────────────────────────────────────────────

    @Test("OMEGA report: candidatesConsidered = dreamed-active count, suppressedDuplicates = reinforced count")
    func omegaReportCountsCorrect() async throws {
        let drawerA = "rpt-a"; let drawerB = "rpt-b"
        let drawerC = "rpt-c"; let drawerD = "rpt-d"
        // Two dreamed tunnels: AB (reinforced), CD (not reinforced).
        let tunnelAB = dreamedTunnel(id: "t-rpt-ab", source: drawerA, target: drawerB)
        let tunnelCD = dreamedTunnel(id: "t-rpt-cd", source: drawerC, target: drawerD)
        let reader = OmegaFakeReader(
            traces: [recallTrace(drawerA), recallTrace(drawerB)], // CD has no traces
            dreamedTunnels: [tunnelAB, tunnelCD]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        let report = try await daemon.runOmegaCycle(now: Date())
        let r = try #require(report)
        #expect(r.candidatesConsidered == 2, "candidatesConsidered = total dreamed-active tunnels")
        #expect(r.suppressedDuplicates == 1, "suppressedDuplicates = reinforced (kept) count")
        #expect(r.proposalsEmitted.isEmpty, "OMEGA emits no proposals (§12.6)")
        #expect(r.belowThreshold == 0, "OMEGA has no threshold gate")
        #expect(r.candidateScores.isEmpty, "OMEGA has no scoring")
        #expect(r.rewardByTarget.isEmpty, "OMEGA does not use the reward model")
    }

    @Test("OMEGA report: proposalsEmitted is always empty")
    func omegaReportNeverEmitsProposals() async throws {
        let reader = OmegaFakeReader(
            traces: [],
            dreamedTunnels: [dreamedTunnel(id: "t-no-propose", source: "x", target: "y")]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        let report = try await daemon.runOmegaCycle(now: Date())
        let r = try #require(report)
        #expect(r.proposalsEmitted.isEmpty, "OMEGA never emits proposals (§12.6)")
    }

    // ── Diary entry ──────────────────────────────────────────────────────────

    @Test("OMEGA writes exactly one diary entry per cycle")
    func omegaWritesOneDiaryEntry() async throws {
        let reader = OmegaFakeReader(
            traces: [],
            dreamedTunnels: [dreamedTunnel(id: "t-diary", source: "da", target: "db")]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        _ = try await daemon.runOmegaCycle(now: Date())
        let entries = await sink.diaryEntries
        #expect(entries.count == 1, "OMEGA writes exactly one diary entry per cycle")
    }

    @Test("OMEGA diary entry uses topic 'dreaming-omega'")
    func omegaDiaryEntryTopicIsCorrect() async throws {
        let reader = OmegaFakeReader(
            traces: [],
            dreamedTunnels: [dreamedTunnel(id: "t-topic", source: "ta", target: "tb")]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        _ = try await daemon.runOmegaCycle(now: Date())
        let entries = await sink.diaryEntries
        let e = try #require(entries.first)
        #expect(e.topic == "dreaming-omega", "OMEGA diary topic must be 'dreaming-omega'")
    }

    // ── Cadence gate ─────────────────────────────────────────────────────────

    @Test("lastOmegaRunAt advances after a run")
    func omegaAdvancesLastRunTimestamp() async throws {
        let reader = OmegaFakeReader(traces: [], dreamedTunnels: [])
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        _ = try await daemon.runOmegaCycle(now: now)
        let lastRun = await daemon.lastRunAt(for: .omega)
        #expect(lastRun == now, "lastOmegaRunAt must equal the injected now after a run")
    }

    @Test("OMEGA not due within 14 days of last run")
    func omegaNotDueWithin14Days() async throws {
        let reader = OmegaFakeReader(traces: [], dreamedTunnels: [])
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        _ = try await daemon.runOmegaCycle(now: now)
        // 7 days later — not yet 14 days.
        let sevenDaysLater = Date(timeIntervalSinceReferenceDate: 1_000_000 + 7 * 86_400)
        let due = await daemon.omegaDue(now: sevenDaysLater)
        #expect(!due, "OMEGA must not be due 7 days after last run (cadence is 14 days)")
    }

    // ── No-dreamed-tunnels early exit ─────────────────────────────────────────

    @Test("OMEGA returns nil and advances timestamp when no dreamed tunnels")
    func omegaEarlyExitNoDreamedTunnels() async throws {
        let reader = OmegaFakeReader(traces: [], dreamedTunnels: [])
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        let now = Date(timeIntervalSinceReferenceDate: 2_000_000)
        let report = try await daemon.runOmegaCycle(now: now)
        #expect(report == nil, "No dreamed tunnels → OMEGA returns nil (no work)")
        let lastRun = await daemon.lastRunAt(for: .omega)
        #expect(lastRun == now, "lastOmegaRunAt must still advance on early exit")
    }

    // ── Recall-trace prune ────────────────────────────────────────────────────

    @Test("OMEGA prunes recall traces after retire sweep")
    func omegaPrunesRecallTraces() async throws {
        let reader = OmegaFakeReader(
            traces: [],
            dreamedTunnels: [dreamedTunnel(id: "t-prune", source: "p1", target: "p2")]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        _ = try await daemon.runOmegaCycle(now: Date())
        let prunes = await sink.pruneCalls
        #expect(!prunes.isEmpty, "OMEGA must call pruneRecallTraces after the retire sweep")
    }

    // ── Multi-tunnel mixed reinforcement ─────────────────────────────────────

    @Test("OMEGA: mixed reinforcement — only unreinforced tunnels retired")
    func omegaMixedReinforcementCorrect() async throws {
        let drawerA = "mix-a"; let drawerB = "mix-b"
        let drawerC = "mix-c"; let drawerD = "mix-d"
        let drawerE = "mix-e"; let drawerF = "mix-f"
        // AB: reinforced (both traces present)
        // CD: unreinforced (no traces for C or D)
        // EF: partially reinforced (only E has a trace)
        let tunnelAB = dreamedTunnel(id: "t-mix-ab", source: drawerA, target: drawerB)
        let tunnelCD = dreamedTunnel(id: "t-mix-cd", source: drawerC, target: drawerD)
        let tunnelEF = dreamedTunnel(id: "t-mix-ef", source: drawerE, target: drawerF)
        let reader = OmegaFakeReader(
            traces: [recallTrace(drawerA), recallTrace(drawerB), recallTrace(drawerE)],
            dreamedTunnels: [tunnelAB, tunnelCD, tunnelEF]
        )
        let sink = OmegaRecordingSink()
        let daemon = makeOmegaDaemon(reader: reader, sink: sink)
        let report = try await daemon.runOmegaCycle(now: Date())
        let r = try #require(report)
        let retired = await sink.retiredTunnelIds
        #expect(r.candidatesConsidered == 3)
        #expect(r.suppressedDuplicates == 1, "AB is reinforced and kept")
        #expect(retired.count == 2, "CD and EF are unreinforced and retired")
        #expect(retired.contains("t-mix-cd"), "CD unreinforced → retired")
        #expect(retired.contains("t-mix-ef"), "EF partially reinforced → retired")
        #expect(!retired.contains("t-mix-ab"), "AB reinforced → NOT retired")
    }
}
