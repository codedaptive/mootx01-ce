// StandingSignalSchedulerTests+Dispatch.swift
// StandingSignalSchedulerTests: requirements 1-3, registration, serial dispatch, status and subscribe (suite declared in StandingSignalSchedulerTests.swift).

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
    // MARK: - 1. Registration

    @Test
    func registeredSignalAppearsInStatus() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = SignalSpec(
            name: "vector-similarity-test",
            trigger: .interval(seconds: 30),
            freshnessTarget: 60,
            concurrencyPolicy: .single,
            emit: { _ in [] })

        let id = try await kit.registerStandingSignal(spec, in: handle, now: t0)
        let reports = try await kit.signalStatus(in: handle)

        #expect(reports.count == 1)
        #expect(reports.first?.signalID == id)
        #expect(reports.first?.name == "vector-similarity-test")
        #expect(reports.first?.triggerTag == "interval")
        #expect(reports.first?.state == .idle)
        #expect(reports.first?.emissionCount == 0)
        #expect(reports.first?.concurrencyPolicy == .single)
    }

    // MARK: - 2. Serial dispatch

    @Test
    func twoDueSignalsDispatchSeriallyInOneLane() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec1 = SignalSpec(
            name: "alpha",
            trigger: .interval(seconds: 30),
            emit: { ctx in [
                .diagnostic(DiagnosticReport(
                    title: "alpha.1",
                    detail: "first",
                    observedAt: ctx.now)),
                .diagnostic(DiagnosticReport(
                    title: "alpha.2",
                    detail: "second",
                    observedAt: ctx.now)),
            ] })
        let spec2 = SignalSpec(
            name: "beta",
            trigger: .interval(seconds: 30),
            emit: { ctx in [
                .diagnostic(DiagnosticReport(
                    title: "beta.1",
                    detail: "first",
                    observedAt: ctx.now)),
            ] })

        let alpha = try await kit.registerStandingSignal(spec1, in: handle, now: t0)
        let beta = try await kit.registerStandingSignal(spec2, in: handle, now: t0)

        // Advance past both signals' first-due window.
        try await kit.signalTick(in: handle, now: t0.addingTimeInterval(31))

        // Inspect drain history: both signals' emissions land in one
        // ordered list — no interleaving at the job grain because
        // QueueKit's `.serializable` claim serialises every drain
        // step. Two alpha jobs precede one beta job because the
        // scheduler enqueues alpha first (sorted by SignalID lexically
        // matters less than the within-signal order; we check both
        // signals' emissions are present and the total count equals
        // the expected three jobs).
        let scheduler = try await kit.ensureScheduler(for: handle)
        let history = await scheduler.drainHistory()
        #expect(history.count == 3, "single serial lane drains every enqueued job exactly once")
        let alphaCount = history.filter { $0.signalID == alpha }.count
        let betaCount = history.filter { $0.signalID == beta }.count
        #expect(alphaCount == 2)
        #expect(betaCount == 1)

        let reports = try await kit.signalStatus(in: handle)
        let alphaReport = reports.first(where: { $0.signalID == alpha })!
        let betaReport = reports.first(where: { $0.signalID == beta })!
        #expect(alphaReport.emissionCount == 2)
        #expect(betaReport.emissionCount == 1)
        #expect(alphaReport.state == .lastRan)
        #expect(betaReport.state == .lastRan)
    }

    // MARK: - 3. Status and subscribe

    @Test
    func subscribeDeliversEmissions() async throws {
        let (kit, handle) = try await openOneEstate()
        let spec = SignalSpec(
            name: "diag",
            trigger: .interval(seconds: 10),
            emit: { ctx in [
                .diagnostic(DiagnosticReport(
                    title: "tick",
                    detail: "from \(ctx.signalID.rawValue)",
                    observedAt: ctx.now)),
            ] })

        let id = try await kit.registerStandingSignal(spec, in: handle, now: t0)

        // Collect emissions through the subscription. An actor-backed
        // collector keeps the test concurrency-clean.
        actor Collector {
            var values: [String] = []
            private var appended: CheckedContinuation<Void, Never>?
            /// Records delivery before waking the test.
            func append(_ s: String) {
                values.append(s)
                appended?.resume()
                appended = nil
            }
            /// Waits for the subscriber task to append, including delivery before the wait.
            func waitForAppend() async {
                guard values.isEmpty else { return }
                await withCheckedContinuation { appended = $0 }
            }
        }
        let collector = Collector()
        _ = try await kit.signalSubscribe(id, in: handle) { emission in
            if case .diagnostic(let report) = emission {
                Task { await collector.append(report.title) }
            }
        }
        try await kit.signalTick(in: handle, now: t0.addingTimeInterval(11))
        await collector.waitForAppend()

        let collected = await collector.values
        #expect(collected == ["tick"])

        let reports = try await kit.signalStatus(in: handle)
        #expect(reports.first?.emissionCount == 1)
        #expect(reports.first?.recentDiagnostics.count == 1)
        #expect(reports.first?.recentDiagnostics.first?.title == "tick")
    }
}
