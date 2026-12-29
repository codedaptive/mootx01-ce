// StandingSignalSchedulerTests+Emissions.swift
// StandingSignalSchedulerTests: emission routing, event triggers and unknown-signal errors (suite declared in StandingSignalSchedulerTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// `ProposalKind` is declared in BOTH LocusKit (Int-backed, in
// ProposalOperational.swift) and GeniusLocusKit (string-backed Brain-layer
// taxonomy, in Brain/ProposalKind.swift). This test imports both modules,
// so the bare name is ambiguous. Every `ProposalKind` reference in this
// file is the GLK Brain-layer enum — its cases (`.amend`, `.testPropose`,
// `.other(String)`, …) exist only on the GLK type.
//
// A `GeniusLocusKit.ProposalKind` qualifier does NOT work: the module name
// is shadowed by the same-named `GeniusLocusKit` actor, so the qualifier
// resolves to the actor and fails. The correct disambiguator is a SCOPED
// import of the exact enum — a single-declaration import takes name-lookup
// priority, so the bare `ProposalKind` in this file binds to the GLK enum.
import enum GeniusLocusKit.ProposalKind

extension StandingSignalSchedulerTests {
    // MARK: - 4. Four emission classes

    @Test
    func proposeEmissionIsRoutedToProposeVerb() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = SignalSpec(
            name: "propose-emitter",
            trigger: .interval(seconds: 1),
            emit: { _ in [
                .propose(ProposalFrame(
                    target: "row-A", kind: .testPropose, justification: nil)),
            ] })
        let id = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        try await kit.signalTick(in: handle, now: t0.addingTimeInterval(5))
        let reports = try await kit.signalStatus(in: handle)
        let report = reports.first(where: { $0.signalID == id })!
        #expect(report.recentOutcomes.count == 1)
        // The propose verb is live; scaffold targets produce `routeFailed` (expected:
        // the verb reaches LocusKit, looks up the missing drawer, and surfaces
        // `underlyingEstateFailure`). `routedButVerbStubbed` is tolerated as
        // legacy/backward-compatible boundary-reach; `routed` means a live success.
        // All three confirm the scheduler reached the verb boundary.
        switch report.recentOutcomes[0] {
        case .routed(let verb), .routedButVerbStubbed(let verb), .routeFailed(let verb, _):
            #expect(verb == "propose")
        default:
            Issue.record("expected routed, routedButVerbStubbed, or routeFailed, got \(report.recentOutcomes[0])")
        }
    }

    @Test
    func associateEmissionIsRoutedToAssociateVerb() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = SignalSpec(
            name: "associate-emitter",
            trigger: .interval(seconds: 1),
            emit: { _ in [
                .associate(AssociationFrame(a: "row-A", b: "row-B", weight: 0.5)),
            ] })
        let id = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        try await kit.signalTick(in: handle, now: t0.addingTimeInterval(5))
        let report = try await kit.signalStatus(in: handle).first(where: { $0.signalID == id })!
        #expect(report.recentOutcomes.count == 1)
        // The associate verb is live; scaffold targets produce `routeFailed` (expected).
        // `routedButVerbStubbed` is tolerated as legacy/backward-compatible boundary-reach.
        // All three forms confirm the scheduler reached the verb boundary.
        switch report.recentOutcomes[0] {
        case .routed(let verb), .routedButVerbStubbed(let verb), .routeFailed(let verb, _):
            #expect(verb == "associate")
        default:
            Issue.record("expected routed, routedButVerbStubbed, or routeFailed, got \(report.recentOutcomes[0])")
        }
    }

    @Test
    func mutateCandidateRoutesThroughPropose() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = SignalSpec(
            name: "mutate-candidate-emitter",
            trigger: .interval(seconds: 1),
            emit: { _ in [
                .mutateCandidate(rowID: "row-A", kind: .confirm),
            ] })
        let id = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        try await kit.signalTick(in: handle, now: t0.addingTimeInterval(5))
        let report = try await kit.signalStatus(in: handle).first(where: { $0.signalID == id })!
        // Architecture spec §11.1: mutate-candidate is "routed through
        // `propose` for confirmation." The recorded verb is propose, not mutate.
        // Propose is live; scaffold targets produce `routeFailed` (expected).
        // `routedButVerbStubbed` is tolerated as legacy boundary-reach.
        // All three forms confirm the propose verb was reached.
        switch report.recentOutcomes[0] {
        case .routed(let verb), .routedButVerbStubbed(let verb), .routeFailed(let verb, _):
            #expect(verb == "propose")
        default:
            Issue.record("expected propose routing, got \(report.recentOutcomes[0])")
        }
    }

    @Test
    func diagnosticEmissionIsSurfacedViaSignalStatus() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = SignalSpec(
            name: "diag-emitter",
            trigger: .interval(seconds: 1),
            emit: { ctx in [
                .diagnostic(DiagnosticReport(
                    title: "first",
                    detail: "details",
                    observedAt: ctx.now)),
            ] })
        let id = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        try await kit.signalTick(in: handle, now: t0.addingTimeInterval(5))
        let report = try await kit.signalStatus(in: handle).first(where: { $0.signalID == id })!
        // Architecture spec §11.1: diagnostic is "not a verb call;
        // surfaced via `signal_status()`."
        #expect(report.recentOutcomes == [.diagnosticRecorded])
        #expect(report.recentDiagnostics.count == 1)
        #expect(report.recentDiagnostics.first?.title == "first")
    }

    // MARK: - 5. Event trigger via requestFire

    @Test
    func eventTriggerOnlyFiresOnRequest() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = SignalSpec(
            name: "event-trigger",
            trigger: .event(name: "external"),
            emit: { ctx in [
                .diagnostic(DiagnosticReport(
                    title: "fired",
                    detail: "event=\(ctx.signalID.rawValue)",
                    observedAt: ctx.now)),
            ] })
        let id = try await kit.registerStandingSignal(spec, in: handle, now: t0)

        // Tick alone must NOT fire an event-trigger signal — that
        // would defeat the four-class trigger contract.
        try await kit.signalTick(in: handle, now: t0.addingTimeInterval(99))
        var report = try await kit.signalStatus(in: handle).first(where: { $0.signalID == id })!
        #expect(report.emissionCount == 0)

        // requestFire reaches the same enqueue/drain pipeline.
        try await kit.signalRequestFire(id, in: handle, now: t0.addingTimeInterval(100))
        report = try await kit.signalStatus(in: handle).first(where: { $0.signalID == id })!
        #expect(report.emissionCount == 1)
    }

    // MARK: - 6. Unregister and unknown-signal errors

    @Test
    func subscribeToUnknownSignalThrows() async throws {
        let (kit, handle) = try await openOneEstate()
        // Mint a scheduler against the handle so signalSubscribe gets
        // past the schedulerNotStarted guard and reaches the
        // schedulerSignalNotRegistered guard the test is checking.
        _ = try await kit.registerStandingSignal(SignalSpec(
            name: "anchor", trigger: .event(name: "anchor"),
            emit: { _ in [] }), in: handle, now: t0)
        let bogus = SignalID(rawValue: "00000000-0000-0000-0000-000000000000")
        do {
            _ = try await kit.signalSubscribe(bogus, in: handle) { _ in }
            Issue.record("expected schedulerSignalNotRegistered")
        } catch GeniusLocusKitError.schedulerSignalNotRegistered(let id) {
            #expect(id == bogus)
        }
    }

    @Test
    func statusBeforeAnyRegistrationThrowsSchedulerNotStarted() async throws {
        let (kit, handle) = try await openOneEstate()
        do {
            _ = try await kit.signalStatus(in: handle)
            Issue.record("expected schedulerNotStarted")
        } catch GeniusLocusKitError.schedulerNotStarted(let uuid) {
            #expect(uuid == handle.estateUUID)
        }
    }
}
