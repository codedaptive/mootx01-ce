// StandingSignalsTests+Dreaming.swift
// StandingSignalsTests: dreaming signal firing cases (suite declared in StandingSignalsTests.swift).

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import GeniusLocusKit

extension StandingSignalsTests {
    // MARK: - Per-signal firing tests

    /// T1. A cycle that reports one proposal written is recorded as one
    /// cycle-complete diagnostic. The signal dispatches no verb: the daemon
    /// persists its own proposals, and the closure returns only the count.
    @Test
    func dreamingSignalReportsCycleCompleteDiagnostic() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = DreamingSignal.spec { _ in 1 }
        let id = try await registerAndFire(
            kit, in: handle, spec: spec,
            cadence: DreamingSignal.defaultCadenceSeconds)

        let report = try await report(kit, in: handle, for: id)
        #expect(report.name == "dreaming-daemon")
        #expect(report.emissionCount == 1,
            "one cycle-complete diagnostic per fire")
        #expect(report.recentDiagnostics.count == 1)
        #expect(report.recentDiagnostics.first?.title == "dreaming-daemon.cycle.complete")
        #expect(report.recentDiagnostics.first?.detail == "proposals emitted this cycle: 1")
        #expect(verbOutcomes(report.recentOutcomes).isEmpty,
            "a dreaming cycle must not route any verb outcome through the scheduler")
    }

    /// T2. An empty estate: the daemon finds no co-occurrence candidates and
    /// returns 0. The cycle still records one cycle-complete diagnostic, and
    /// no proposal row appears.
    @Test
    func dreamingSignalEmitsZeroProposalsForEmptyEstate() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = DreamingSignal.spec { _ in 0 }
        let id = try await registerAndFire(
            kit, in: handle, spec: spec,
            cadence: DreamingSignal.defaultCadenceSeconds)

        let report = try await report(kit, in: handle, for: id)
        #expect(report.name == "dreaming-daemon")
        #expect(report.emissionCount == 1,
            "empty estate: one cycle-complete diagnostic even for zero proposals")
        #expect(report.recentDiagnostics.count == 1)
        #expect(report.recentDiagnostics.first?.title == "dreaming-daemon.cycle.complete")
        #expect(report.recentDiagnostics.first?.detail == "proposals emitted this cycle: 0")
        #expect(verbOutcomes(report.recentOutcomes).isEmpty,
            "a zero-count cycle must not route any verb outcome")
        let proposals = try await kit.recallProposals(handle)
        #expect(proposals.isEmpty,
            "a zero-count cycle on an empty estate writes no proposal rows")
    }

    /// T3. A cycle that throws is recorded as one cycle-error diagnostic whose
    /// detail is the error's description. The signal dispatches no verb.
    @Test
    func dreamingSignalReportsCycleErrorAsDiagnostic() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = DreamingSignal.spec { _ in throw DreamingCycleTestFailure() }
        let id = try await registerAndFire(
            kit, in: handle, spec: spec,
            cadence: DreamingSignal.defaultCadenceSeconds)

        let report = try await report(kit, in: handle, for: id)
        #expect(report.name == "dreaming-daemon")
        #expect(report.emissionCount == 1)
        #expect(report.recentDiagnostics.count == 1)
        #expect(report.recentDiagnostics.first?.title == "dreaming-daemon.cycle.error")
        #expect(report.recentDiagnostics.first?.detail == "dreaming cycle failed")
        #expect(verbOutcomes(report.recentOutcomes).isEmpty,
            "a failed cycle must not route any verb outcome")
    }

    /// T4 (GATE 1). A cycle that persists N proposals through the propose verb
    /// leaves exactly N rows. Propose is live on this estate, so a scheduler-side
    /// propose emission would write a row here. Three daemon writes must leave
    /// three rows, not six, and the report holds only the cycle-complete
    /// diagnostic with zero propose outcomes.
    ///
    /// Swift already single-writes, so this test passes on today's code. It is
    /// a known exemption from the fail-first rule, recorded in the report.
    @Test
    func dreamingSignalCyclePersistingNProposalsLeavesNRows() async throws {
        let (kit, handle) = try await openOneEstate()
        // propose refuses a missing target, so the cycle needs a real drawer.
        let target = try await kit.capture(handle, CaptureFrame(
            content: "dreaming single-write target",
            channel: .typed,
            room: "dreaming-single-write",
            latticeAnchor: .udc("000"),
            addedBy: "dreaming-signal-tests",
            embeddingModelID: "test-model-v1"), now: t0)
        let targetID = target.id
        // The cycle plays EstateDreamingSink: it persists three proposals through
        // the propose verb itself, then returns the count. `.init` resolves against
        // GeniusLocusKit's ProposeFrame; the bare name is ambiguous in this file
        // because LocusKit is also imported.
        let spec = DreamingSignal.spec { _ in
            for _ in 0..<3 {
                try await kit.propose(handle, .init(
                    target: targetID, kind: .miningPattern, justification: nil), now: t0)
            }
            return 3
        }
        let id = try await registerAndFire(
            kit, in: handle, spec: spec,
            cadence: DreamingSignal.defaultCadenceSeconds)

        let proposals = try await kit.recallProposals(handle)
        #expect(proposals.count == 3,
            "three daemon writes leave three proposal rows, not six")

        let report = try await report(kit, in: handle, for: id)
        #expect(report.recentDiagnostics.count == 1)
        #expect(report.recentDiagnostics.first?.title == "dreaming-daemon.cycle.complete")
        #expect(report.recentDiagnostics.first?.detail == "proposals emitted this cycle: 3")
        #expect(verbOutcomes(report.recentOutcomes, verb: "propose").isEmpty,
            "scheduler must not dispatch propose for dreaming (single-write invariant)")
    }

    /// The scheduler's propose routes file at the drain's instant: a tick at
    /// t0 + 5 s drains one `.propose` and one `.mutateCandidate` emission, and
    /// both stored proposals carry that tick's instant as `filedAt`, not the
    /// registration instant t0 nor the wall clock.
    @Test
    func schedulerProposeRoutesFileAtDrainInstant() async throws {
        let (kit, handle) = try await openOneEstate()
        let target = try await kit.capture(handle, CaptureFrame(
            content: "scheduler propose instant target",
            channel: .typed,
            room: "scheduler-propose-instant",
            latticeAnchor: .udc("000"),
            addedBy: "dreaming-signal-tests",
            embeddingModelID: "test-model-v1"), now: t0)
        let targetID = target.id
        let spec = SignalSpec(
            name: "propose-instant-emitter",
            trigger: .interval(seconds: 1),
            emit: { _ in [
                .propose(ProposalFrame(
                    target: targetID, kind: .miningPattern, justification: nil)),
                .mutateCandidate(rowID: targetID, kind: .confirm),
            ] })
        _ = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        try await kit.signalTick(
            in: handle, now: Date(timeIntervalSince1970: 1_700_000_005))

        let proposals = try await kit.recallProposals(handle)
        #expect(proposals.map(\.filedAt) == [
            Date(timeIntervalSince1970: 1_700_000_005),
            Date(timeIntervalSince1970: 1_700_000_005),
        ])
    }

    /// T5 (GATE 2). With no dreaming cycle passed, the shipped registration path
    /// wires the dreaming signal to a not-wired diagnostic. No cycle ran, so the
    /// signal must not record a cycle-complete count.
    @Test
    func dreamingSignalRegisteredWithoutDaemonRecordsNotWired() async throws {
        let (kit, handle) = try await openOneEstate()
        let emptyStore = try await makeEmptyVectorStore()
        let registered = try await kit.registerDefaultStandingSignals(
            in: handle, vectorStore: emptyStore, now: t0)
        let id = try #require(registered[DreamingSignal.signalName],
            "dreaming-daemon must register on the default path")
        try await kit.signalRequestFire(
            id, in: handle,
            now: firstFireTime(after: DreamingSignal.defaultCadenceSeconds))

        let report = try await report(kit, in: handle, for: id)
        #expect(report.name == "dreaming-daemon")
        #expect(report.emissionCount == 1)
        #expect(report.recentDiagnostics.count == 1)
        #expect(report.recentDiagnostics.first?.title == "dreaming-daemon.not-wired")
        #expect(report.recentDiagnostics.first?.detail
            == "no dreaming daemon is wired to this signal; no cycle ran")
        #expect(verbOutcomes(report.recentOutcomes).isEmpty,
            "an unwired dreaming signal must not route any verb outcome")
    }
}

// MARK: - Dreaming signal test scaffolding

/// Error the dreaming cycle throws in the cycle-error test. Its description is
/// the exact text the signal must record as the diagnostic detail.
private struct DreamingCycleTestFailure: Error, CustomStringConvertible {
    var description: String { "dreaming cycle failed" }
}
