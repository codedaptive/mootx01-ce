// One suite's tests (238 lines): the test rule keeps one suite under 300 lines in one file.
import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// Shared lease fixtures: HandoverSupport.swift.

// MARK: - Lease custody and the eight-step handover

@Suite("Two-phase handover sequencing (Kong decision 3)")
struct HandoverCoordinatorTests {

    private struct Rig {
        let recorder = CallRecorder()
        let scratch = ScratchDirectory()
        let clock = FixedClock()
        let random = SeededRandom()
        let estate: CountingEstate
        let installer: CountingInstaller
        let process: CountingProcess
        let sourceAuth: FakeSourceAuthentication
        let coordinator: HandoverCoordinator
        let leaseAuthority: LeaseAuthority

        init(sourceStillRunning: Bool = false) {
            estate = CountingEstate(recorder: recorder, proof: leaseEstate)
            installer = CountingInstaller(recorder: recorder)
            process = CountingProcess(recorder: recorder, sourceStillRunning: sourceStillRunning)
            sourceAuth = FakeSourceAuthentication(recorder: recorder, identity: sourceIdentity)
            coordinator = HandoverCoordinator(
                estate: estate, installer: installer, process: process, sourceAuthentication: sourceAuth
            )
            leaseAuthority = LeaseAuthority(
                journal: LeaseConsumptionJournal(fileURL: scratch.url.appendingPathComponent("lease.journal")),
                clock: clock.closure, randomBytes: random.closure
            )
        }

        /// Drive steps 1 through `upTo` on the happy path.
        func drive(upTo step: HandoverStep) async throws -> HandoverLease? {
            var lease: HandoverLease?
            if step.rawValue >= HandoverStep.targetPrepared.rawValue {
                try await coordinator.prepareTarget()
            }
            if step.rawValue >= HandoverStep.sourceAuthenticated.rawValue {
                _ = try await coordinator.authenticateSource()
            }
            if step.rawValue >= HandoverStep.estateClosed.rawValue {
                _ = try await coordinator.quiesceSource {
                    ProviderGenerations(credential: 1, provider: 2, descriptor: 3)
                }
            }
            if step.rawValue >= HandoverStep.leaseIssued.rawValue {
                lease = try await coordinator.issueLease(
                    authority: leaseAuthority, estate: leaseEstate,
                    sourceInstance: UUID(), targetInstance: targetInstance,
                    targetIdentity: targetIdentity,
                    generations: leaseGenerations, installationRoot: leaseRoot
                )
            }
            if step.rawValue >= HandoverStep.sourceExited.rawValue {
                try await coordinator.verifySourceExit()
            }
            if step.rawValue >= HandoverStep.targetReady.rawValue {
                try await coordinator.consumeAndStartTarget {
                    self.recorder.record("target.activate")
                }
            }
            if step.rawValue >= HandoverStep.sourceRemoved.rawValue {
                try await coordinator.removeSource()
            }
            return lease
        }
    }

    @Test("the happy path runs all eight steps in the mandated order")
    func happyPath() async throws {
        let rig = Rig()
        _ = try await rig.drive(upTo: .sourceRemoved)
        let events = rig.recorder.events
        // The estate quiescence order INSIDE step 3 is itself mandated.
        let quiescence = events.filter { $0.hasPrefix("estate.") && $0 != "estate.open" }
        #expect(quiescence == ["estate.stopWrites", "estate.drain", "estate.checkpoint", "estate.close"])
        // Cross-step order: prepare < authenticate < quiesce < exit-verify <
        // target activation < source removal.
        let order = [
            "installer.prepareTargetDisabled", "sourceAuth.authenticate",
            "estate.stopWrites", "process.verifySourceExited",
            "target.activate", "installer.removeSource",
        ]
        let indices = order.compactMap { event in events.firstIndex(of: event) }
        #expect(indices.count == order.count)
        #expect(indices == indices.sorted())
        let step = await rig.coordinator.step
        #expect(step == .sourceRemoved)
    }

    @Test("every out-of-order callback refuses WITHOUT invoking its authority")
    func outOfOrderRefused() async throws {
        // From idle, every later step must refuse and record nothing.
        do {
            let rig = Rig()
            await #expect(throws: DaemonProviderError.self) {
                _ = try await rig.coordinator.authenticateSource()
            }
            await #expect(throws: DaemonProviderError.self) {
                _ = try await rig.coordinator.quiesceSource { leaseGenerations }
            }
            await #expect(throws: DaemonProviderError.self) {
                try await rig.coordinator.verifySourceExit()
            }
            await #expect(throws: DaemonProviderError.self) {
                try await rig.coordinator.consumeAndStartTarget { rig.recorder.record("target.activate") }
            }
            await #expect(throws: DaemonProviderError.self) {
                try await rig.coordinator.removeSource()
            }
            #expect(rig.recorder.events.isEmpty)
        }

        // Source removal before target readiness — the canonical "step 7
        // needs step 6" refusal, from a machine parked at leaseIssued.
        do {
            let rig = Rig()
            _ = try await rig.drive(upTo: .leaseIssued)
            let before = rig.recorder.count(prefix: "installer.removeSource")
            // The machine sits at leaseIssued, so the next legal step is
            // sourceExited — that is what the violation names as expected.
            await #expect(throws: DaemonProviderError.handoverSequenceViolation(
                expected: .sourceExited, requested: .sourceRemoved
            )) {
                try await rig.coordinator.removeSource()
            }
            #expect(rig.recorder.count(prefix: "installer.removeSource") == before)
        }

        // Lease issue before quiescence.
        do {
            let rig = Rig()
            _ = try await rig.drive(upTo: .sourceAuthenticated)
            await #expect(throws: DaemonProviderError.handoverSequenceViolation(
                expected: .estateClosed, requested: .leaseIssued
            )) {
                _ = try await rig.coordinator.issueLease(
                    authority: rig.leaseAuthority, estate: leaseEstate,
                    sourceInstance: UUID(), targetInstance: targetInstance,
                    targetIdentity: targetIdentity,
                    generations: leaseGenerations, installationRoot: leaseRoot
                )
            }
        }

        // Target start before source-exit verification.
        do {
            let rig = Rig()
            _ = try await rig.drive(upTo: .leaseIssued)
            await #expect(throws: DaemonProviderError.handoverSequenceViolation(
                expected: .sourceExited, requested: .targetReady
            )) {
                try await rig.coordinator.consumeAndStartTarget { rig.recorder.record("target.activate") }
            }
            #expect(!rig.recorder.events.contains("target.activate"))
        }

        // Repeating a completed step.
        do {
            let rig = Rig()
            _ = try await rig.drive(upTo: .targetPrepared)
            let before = rig.recorder.count(prefix: "installer.prepareTargetDisabled")
            await #expect(throws: DaemonProviderError.handoverSequenceViolation(
                expected: .sourceAuthenticated, requested: .targetPrepared
            )) {
                try await rig.coordinator.prepareTarget()
            }
            #expect(rig.recorder.count(prefix: "installer.prepareTargetDisabled") == before)
        }
    }

    @Test("a compatible failure rolls back through the injected installer")
    func rollback() async throws {
        let rig = Rig()
        _ = try await rig.drive(upTo: .leaseIssued)
        let disposition = try await rig.coordinator.fail(compatibleRollbackAvailable: true)
        #expect(disposition == .rolledBack)
        #expect(rig.recorder.count(prefix: "installer.rollbackToSource") == 1)
        let step = await rig.coordinator.step
        #expect(step == .rolledBack)
    }

    @Test("an incompatible failure lands in recoveryRequired and stops")
    func recoveryRequired() async throws {
        let rig = Rig()
        _ = try await rig.drive(upTo: .sourceExited)
        let disposition = try await rig.coordinator.fail(compatibleRollbackAvailable: false)
        #expect(disposition == .recoveryRequired)
        #expect(rig.recorder.count(prefix: "installer.rollbackToSource") == 0)
        let step = await rig.coordinator.step
        #expect(step == .recoveryRequired)
        // A machine in recoveryRequired refuses to continue.
        await #expect(throws: DaemonProviderError.self) {
            try await rig.coordinator.removeSource()
        }
    }

    @Test("a still-running source refuses step 5 and the machine does not advance")
    func sourceStillRunning() async throws {
        let rig = Rig(sourceStillRunning: true)
        _ = try await rig.drive(upTo: .leaseIssued)
        await #expect(throws: DaemonProviderError.self) {
            try await rig.coordinator.verifySourceExit()
        }
        let step = await rig.coordinator.step
        #expect(step == .leaseIssued)
    }

    @Test("crash-at-every-step: a fresh coordinator refuses to resume mid-sequence")
    func crashAtEveryStep() async throws {
        for step in [HandoverStep.targetPrepared, .sourceAuthenticated, .estateClosed, .leaseIssued, .sourceExited] {
            let rig = Rig()
            _ = try await rig.drive(upTo: step)
            // The process "crashes": all coordinator state is lost. A new
            // coordinator (same authorities) must refuse to continue from the
            // middle — only step 1 is legal from idle, so the resumed flow
            // re-prepares rather than double-running a later side effect.
            let resumed = HandoverCoordinator(
                estate: rig.estate, installer: rig.installer,
                process: rig.process, sourceAuthentication: rig.sourceAuth
            )
            await #expect(throws: DaemonProviderError.self) {
                try await resumed.removeSource()
            }
            await #expect(throws: DaemonProviderError.self) {
                try await resumed.consumeAndStartTarget { rig.recorder.record("target.activate") }
            }
        }
    }
}
