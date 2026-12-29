// DreamCommand+RemCycles.swift
//
// DreamCommand.runRemCycles: the REM half of a dream pass, every due cycle of
// NeuronKit's shared `remCycleTable` (NEURONKIT_SPEC § 12.6). Rust twins:
// AriaMcpKit dream_runner/run_rem_cycles.rs, and run_beta_cycle_entry.rs for
// the REM-BETA entry.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import AriaResident
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import NeuronKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import MootInstallerCore
import MootEstateOpen
import FactExtractionKit
import MootFactExtractorActivation
import MootProductIdentity
import Darwin

extension DreamCommand {
    /// Runs every due REM cycle on `handle` in `remCycleTable` order: REM-ALPHA when `alphaPending`,
    /// then REM-THETA, REM-BETA and REM-OMEGA when their cadences are due, each as its own
    /// "dreaming cycle" stage. An estate that closes under a cycle or the policy restore logs the
    /// closed-estate line and ends the pass with `ExitCode.failure`. Any other policy restore error
    /// warns, the cycles run on spec defaults, and a due REM-BETA is skipped with its own warning;
    /// any other cycle error warns and the later cycles still run. Every line goes to `log`.
    static func runRemCycles(
        kit: GeniusLocusKit, handle: EstateHandle, estateName: String, alphaPending: Bool,
        now: Date, sessionID: String, log: @escaping @Sendable (String) -> Void
    ) async throws {
        // The five seam adapters, as the AutonomicGovernor builds them.
        // `growthProbe: nil` disables the auto-reindex corpus basis retrain: this
        // is a one-shot command, not the resident governor that tracks vocab
        // growth over time. HNSW maintenance is wired as EstateHost+Launch.swift
        // wires the resident's, and only REM-BETA uses it (HNSW compact and
        // generation reclaim; NeuronKit DreamingDaemon.swift:1309-1350). THETA's
        // float-index rebuild runs through CorpusKit's post-publish loop, not this
        // seam. An estate with no VectorStore (LocusOnly) gets nil: BETA then runs
        // the EWC prune only.
        let dreaming = DreamingDaemon(
            reader: EstateDreamingReader(handle: handle, kit: kit),
            sink: EstateDreamingSink(handle: handle, kit: kit),
            rewardSource: RecallTraceRewardSource(),
            policyStore: EstateManifestDreamingPolicyStore(handle: handle, kit: kit),
            growthProbe: nil,
            hnswMaintenance: await kit.registeredVectorStore(for: handle).map {
                EstateHNSWGraphMaintenance(vectorStore: $0)
            }
        )

        // Restore persisted policy, bandit state, cycle memory and the
        // THETA/BETA/OMEGA last-run times, so the one-shot dreamer picks up any
        // prior cycle's learning and the cadence gates see the real history.
        var policyRestoreError: (any Error)?
        do {
            try await dreaming.loadPersistedPolicy()
        } catch {
            // An estate that closed (`estateNotOpen`) ends the run with the
            // closed-estate line; any other load failure leaves the daemon at
            // spec defaults, logged, and the cycles still run except REM-BETA.
            try Self.stopIfEstateClosed(error, step: "policy restore", log: log)
            log("mootx01 dream warning: policy restore failed: \(error) — using spec defaults")
            policyRestoreError = error
        }

        for entry in remCycleTable {
            switch entry.kind {
            case .alpha:
                guard alphaPending else { continue }
                // `runDreamingCycle` bypasses the timer-interval gate, so this
                // on-demand pass runs ALPHA whenever the queue holds jobs.
                try await Self.runDreamStage("dreaming cycle", log: log) {
                    let report = try await Self.runDreamingCycle(dreaming, now: now, sessionID: sessionID)
                    log(Self.alphaCycleLogLine(report, estateName: estateName))
                }
            case .theta:
                guard await dreaming.thetaDue(now: now) else {
                    log("mootx01 dream: \(entry.name) not due — skipping")
                    continue
                }
                try await Self.runDreamStage("dreaming cycle", log: log) {
                    guard let report = try await dreaming.runThetaCycle(now: now) else {
                        log("mootx01 dream: \(entry.name) ran — no used drawers in 24h window")
                        return
                    }
                    log("mootx01 dream: \(entry.name) complete — \(report.proposalsEmitted.count) proposal(s)")
                }
            case .beta:
                // Not due: nothing runs and nothing is logged, as in Rust.
                guard await dreaming.betaDue(now: now) else { continue }
                // BETA never runs on spec defaults: its state save would overwrite
                // the persisted state with them.
                if let error = policyRestoreError {
                    log("mootx01 dream warning: REM-BETA policy restore failed: \(error) — REM-BETA skipped")
                    continue
                }
                try await Self.runDreamStage("dreaming cycle", log: log) {
                    try await dreaming.runBetaCycle(now: now)
                    log("mootx01 dream: REM-BETA complete — EWC prune, HNSW compact, generation reclaim")
                }
            case .omega:
                guard await dreaming.omegaDue(now: now) else {
                    log("mootx01 dream: \(entry.name) not due — skipping")
                    continue
                }
                try await Self.runDreamStage("dreaming cycle", log: log) {
                    try await dreaming.runOmegaCycle(now: now)
                    log("mootx01 dream: \(entry.name) complete — retired unreinforced dreamed tunnels")
                }
            }
        }
    }
}

#endif
