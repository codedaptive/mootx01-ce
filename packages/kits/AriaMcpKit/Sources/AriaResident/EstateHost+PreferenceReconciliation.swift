import Foundation
import AriaMCP
import CognitionKit
import FactExtractionKit
import GeniusLocusKit
// Scoped import: NeuronKit also exports a `TournamentReport`; the estate
// tournament returns GeniusLocusKit's.
import struct GeniusLocusKit.TournamentReport
import LatticeLib
import NeuronKit
import ObserverSink
import PersistenceKit
import Synchronization

extension EstateHost {
    static func preferenceDefaultingOn(
        _ key: EstatePreferenceKey,
        label: String,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        secret: String?
    ) async -> EstatePreferenceValue {
        do {
            return try await kit.provisionedPreference(key, for: handle)
        } catch {
            Logging.stderr.log(
                "AriaResident: provisionedPreference(\(label)) read failed (\(redactPostgresSecrets("\(error)", connectionString: secret))) — defaulting to .on")
            return .on
        }
    }

    /// The preference-reconciliation loop: registers and unregisters the
    /// preference-managed standing signals as the estate's preferences flip, once
    /// per governor tick. Signal 14 goes through `factResolveLatch`: once a build
    /// yields no spec, it is not rebuilt until the next entry into
    /// enabled-and-unregistered, rather than on every tick. Same stop discipline as a duty worker.
    static func runPreferenceReconciliation(
        stop: EstateHostStopSignal,
        initialIDs: [String: SignalID],
        factResolveLatch: FactExtractionResolveLatch,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        config: EstateHostConfig,
        consolidationCycleClosure: @escaping @Sendable (Date) async throws -> ConsolidationSweepReport,
        contradictionSweepCycleClosure: @escaping @Sendable (Date) async throws -> ConflictTunnelProposalReport,
        maintenanceCycleClosure: @escaping @Sendable (Date) async throws -> Int,
        decayCycleClosure: @escaping @Sendable (Date) async throws -> Int,
        byReferenceCycleClosure: @escaping @Sendable (Date) async throws -> Int,
        foldCycleClosure: @escaping @Sendable (Date) async throws -> Void,
        trainingCycleClosure: @escaping @Sendable (Date) async throws -> String,
        tournamentCycleClosure: @escaping @Sendable (Date) async throws -> TournamentReport
    ) async {
        var ids = initialIDs
        var factLatch = factResolveLatch
        let interval = Duration.milliseconds(max(1, config.brainTickMs))
        while !Task.isCancelled && !stop.isStopped {
            // Date() is permitted here: the host is the boundary.
            let now = Date()
            do {
                let factOn = try await kit.provisionedPreference(.factExtraction, for: handle) != .off
                let consolidationOn = try await kit.provisionedPreference(.consolidation, for: handle) != .off
                let contradictionOn = try await kit.provisionedPreference(.contradictionSweep, for: handle) != .off
                let maintenanceOn = try await kit.provisionedPreference(.maintenance, for: handle) != .off
                let adaptiveOn = try await kit.provisionedPreference(.adaptiveRecall, for: handle) != .off
                try await factLatch.reconcile(
                    enabled: factOn, ids: &ids, kit: kit, handle: handle, now: now
                ) {
                    await AriaResident.makeFactExtractionSpec(
                        factExtractorFactory: config.factExtractorFactory,
                        factQualifierFactory: config.factQualifierFactory,
                        cadenceSeconds: config.factExtractionCadenceSeconds,
                        kit: kit, handle: handle, secret: config.connectionSecret)
                }
                try await AriaResident.reconcilePreferenceSignal(name: ConsolidationSignal.signalName, enabled: consolidationOn, ids: &ids, kit: kit, handle: handle, now: now) {
                    ConsolidationSignal.spec(consolidationCycle: consolidationCycleClosure)
                }
                try await AriaResident.reconcilePreferenceSignal(name: ContradictionSweepSignal.signalName, enabled: contradictionOn, ids: &ids, kit: kit, handle: handle, now: now) {
                    ContradictionSweepSignal.spec(sweepCycle: contradictionSweepCycleClosure)
                }
                let maintenanceSpecs: [(String, SignalSpec)] = [
                    (MaintenanceSignal.signalName, MaintenanceSignal.spec(maintenanceCycle: maintenanceCycleClosure)),
                    (DecaySweepSignal.signalName, DecaySweepSignal.spec(decayCycle: decayCycleClosure)),
                    (ByReferenceValiditySignal.signalName, ByReferenceValiditySignal.spec(byReferenceCycle: byReferenceCycleClosure)),
                ]
                for (name, spec) in maintenanceSpecs {
                    try await AriaResident.reconcilePreferenceSignal(name: name, enabled: maintenanceOn, ids: &ids, kit: kit, handle: handle, now: now) { spec }
                }
                let adaptiveSpecs: [(String, SignalSpec)] = [
                    (TemporalCausalitySignal.signalName, TemporalCausalitySignal.spec(foldCycle: foldCycleClosure)),
                    (TrainingSignal.signalName, TrainingSignal.spec(trainingCycle: trainingCycleClosure)),
                    (EndOfDayTournamentSignal.signalName, EndOfDayTournamentSignal.spec(tournamentCycle: tournamentCycleClosure)),
                ]
                for (name, spec) in adaptiveSpecs {
                    try await AriaResident.reconcilePreferenceSignal(name: name, enabled: adaptiveOn, ids: &ids, kit: kit, handle: handle, now: now) { spec }
                }
            } catch {
                Logging.stderr.log("AriaResident preference reconciliation failed; unregistering managed signals: \(redactPostgresSecrets("\(error)", connectionString: config.connectionSecret))")
                let managedNames = [
                    FactExtractionSignal.signalName,
                    ConsolidationSignal.signalName,
                    ContradictionSweepSignal.signalName,
                    MaintenanceSignal.signalName,
                    DecaySweepSignal.signalName,
                    ByReferenceValiditySignal.signalName,
                    TemporalCausalitySignal.signalName,
                    TrainingSignal.signalName,
                    EndOfDayTournamentSignal.signalName,
                ]
                await AriaResident.failClosedPreferenceSignals(
                    names: managedNames, ids: &ids,
                    kit: kit, handle: handle, now: now, secret: config.connectionSecret)
            }
            await stop.sleep(for: interval)
        }
    }
}
