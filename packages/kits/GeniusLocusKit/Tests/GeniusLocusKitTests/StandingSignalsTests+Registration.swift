// StandingSignalsTests+Registration.swift
// StandingSignalsTests: fact-extraction firing, default registration and cadences (suite declared in StandingSignalsTests.swift).

import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import GeniusLocusKit

extension StandingSignalsTests {
    // MARK: - Registration helper

    @Test
    func factExtractionSignalFiresInjectedCycle() async throws {
        let (kit, handle) = try await openOneEstate()
        let id = try await registerAndFire(
            kit, in: handle,
            spec: FactExtractionSignal.spec(factExtractionCycle: { _ in 3 }),
            cadence: FactExtractionSignal.defaultCadenceSeconds)
        let report = try await report(kit, in: handle, for: id)
        #expect(report.name == FactExtractionSignal.signalName)
        #expect(report.recentDiagnostics.first?.title == "fact-extraction.complete")
        #expect(report.recentDiagnostics.first?.detail.contains("completed 3 source(s)") == true)
    }

    @Test
    func registerDefaultStandingSignalsRegistersAll() async throws {
        let (kit, handle) = try await openOneEstate()
        let emptyStore = try await makeEmptyVectorStore()
        let registered = try await kit.registerDefaultStandingSignals(
            in: handle, vectorStore: emptyStore, now: t0)

        // Six always-on signals: signal 8's slot is empty (the distilled
        // rendering is computed inline at read time) and the eight
        // preference-gated signals (consolidation sweep, contradiction
        // sweep, maintenance-daemon, decay-sweep, by-reference-validity,
        // temporal-causality-fold, training-daemon, end-of-day-tournament)
        // are absent because no live cycle was passed. Any future always-on
        // addition must update this count and extend defaultStandingSignalNames.
        #expect(registered.count == 6, "all six always-on standing signals register")
        #expect(
            Set(registered.keys) == Set(GeniusLocusKit.defaultStandingSignalNames))

        let reports = try await kit.signalStatus(in: handle)
        #expect(reports.count == 6)
        for spec in reports {
            #expect(spec.triggerTag == "interval",
                "every v1 signal is interval-driven at its default cadence")
            #expect(spec.state == .idle)
            #expect(spec.emissionCount == 0)
        }
        // Every default name is represented exactly once in the
        // status report.
        let names = Set(reports.map { $0.name })
        #expect(names == Set(GeniusLocusKit.defaultStandingSignalNames))
    }

    @Test
    func preferenceGatedSignalsRegisterOnlyWithLiveCycles() async throws {
        struct Unfired: Error {}
        let emptyStore = try await makeEmptyVectorStore()

        // nil cycles (the host's `.off` path): neither gated signal
        // registers, and neither name sits in the always-on list.
        let (kit, handle) = try await openOneEstate()
        let withoutCycles = try await kit.registerDefaultStandingSignals(
            in: handle, vectorStore: emptyStore, now: t0)
        #expect(withoutCycles[ConsolidationSignal.signalName] == nil)
        #expect(withoutCycles[ContradictionSweepSignal.signalName] == nil)
        #expect(withoutCycles[MaintenanceSignal.signalName] == nil)
        #expect(withoutCycles[DecaySweepSignal.signalName] == nil)
        #expect(withoutCycles[ByReferenceValiditySignal.signalName] == nil)
        #expect(withoutCycles[TemporalCausalitySignal.signalName] == nil)
        #expect(withoutCycles[TrainingSignal.signalName] == nil)
        #expect(withoutCycles[EndOfDayTournamentSignal.signalName] == nil)
        for name in GeniusLocusKit.preferenceGatedStandingSignalNames {
            #expect(!GeniusLocusKit.defaultStandingSignalNames.contains(name))
        }

        // Live cycles (the host's non-.off path): both register by name.
        // Registration never invokes a cycle, so a throwing closure is
        // enough to prove the wiring.
        let (kit2, handle2) = try await openOneEstate()
        let withCycles = try await kit2.registerDefaultStandingSignals(
            in: handle2, vectorStore: emptyStore,
            consolidationCycle: { _ in throw Unfired() },
            contradictionSweepCycle: { _ in throw Unfired() },
            maintenanceCycle: { _ in throw Unfired() },
            decayCycle: { _ in throw Unfired() },
            byReferenceCycle: { _ in throw Unfired() },
            foldCycle: { _ in throw Unfired() },
            trainingCycle: { _ in throw Unfired() },
            tournamentCycle: { _ in throw Unfired() },
            now: t0)
        #expect(withCycles[ConsolidationSignal.signalName] != nil)
        #expect(withCycles[ContradictionSweepSignal.signalName] != nil)
        #expect(withCycles[MaintenanceSignal.signalName] != nil)
        #expect(withCycles[DecaySweepSignal.signalName] != nil)
        #expect(withCycles[ByReferenceValiditySignal.signalName] != nil)
        #expect(withCycles[TemporalCausalitySignal.signalName] != nil)
        #expect(withCycles[TrainingSignal.signalName] != nil)
        #expect(withCycles[EndOfDayTournamentSignal.signalName] != nil)
        #expect(
            Set(withCycles.keys)
                == Set(GeniusLocusKit.defaultStandingSignalNames
                    + GeniusLocusKit.preferenceGatedStandingSignalNames))
    }

    @Test
    func defaultSignalCadencesMatchArchitectureSpec() throws {
        #expect(DreamingSignal.defaultCadenceSeconds == 86_400,
            "dreaming daemon runs daily")
        #expect(MaintenanceSignal.defaultCadenceSeconds == 21_600,
            "maintenance runs every six hours")
        #expect(VectorSimilaritySignal.defaultCadenceSeconds == 3_600,
            "vector-similarity runs hourly")
        #expect(ContradictionScoutSignal.defaultCadenceSeconds == 86_400,
            "contradiction-scout runs daily")
        #expect(ContradictionSweepSignal.defaultCadenceSeconds == 86_400,
            "contradiction-sweep runs daily")
        #expect(DecaySweepSignal.defaultCadenceSeconds == 86_400,
            "decay-sweep runs daily")
        #expect(ByReferenceValiditySignal.defaultCadenceSeconds == 604_800,
            "byReference validity runs weekly")
        #expect(EndOfDayTournamentSignal.defaultCadenceSeconds == 86_400,
            "end-of-day tournament runs daily")
        #expect(TemporalCausalitySignal.defaultCadenceSeconds == 21_600,
            "T fold runs every six hours")
        #expect(TrainingSignal.defaultCadenceSeconds == 21_600,
            "training-daemon signal runs every six hours")
        #expect(SpanEncodeSignal.defaultCadenceSeconds == 30,
            "span-encode drain runs every 30 s")
        #expect(FactExtractionSignal.defaultCadenceSeconds == 3_600,
            "fact extraction runs hourly")
    }
}
