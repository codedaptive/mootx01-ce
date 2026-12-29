// EstateHost.swift
//
// What a host never touches: recall settings, the encoder settings, the model
// directory resolver, runtime accounting, or anything else the kit holds once
// for the whole process. Those belong to the process, not to an estate, and a
// second estate installing them would silently replace the first one's.
//
// Stopping is "between claims, not cancellation": the stop signal is latched,
// each worker finishes the claim it is paying (one bounded duty batch), and the
// loop leaves at the top of its next iteration. Only the SLEEPS are cancelled.

import Foundation
import AriaMCP
import CognitionKit
import FactExtractionKit
import GeniusLocusKit
import LatticeLib
import NeuronKit
import ObserverSink
import Synchronization

// MARK: - The host

/// Runs one estate's resident wiring and stops it between claims.
///
/// Lifecycle: `start()` once, `stop()` any number of times. `start()` again
/// while running does nothing; `start()` after `stop()` throws `.stopped`.
/// `stop()` is idempotent: a concurrent or later call awaits the first stop and
/// returns the same report.
actor EstateHost {

    /// The host's lifecycle phase. `EstateHost.phase` mirrors every change into
    /// the duty cell through `didSet`, so a duty-state read never lags a phase.
    enum Phase {
        case idle, starting, running, stopped

        /// The duty word for this phase: `idle` is `notStarted`, the rest map
        /// one to one.
        var dutyState: EstateDutyState {
            switch self {
            case .idle: .notStarted
            case .starting: .starting
            case .running: .running
            case .stopped: .stopped
            }
        }
    }

    let kit: GeniusLocusKit
    let handle: EstateHandle
    let config: EstateHostConfig

    /// The duty state readers see, updated from `phase`. Starts as `notStarted`,
    /// which is the state of `phase == .idle`.
    let dutyCell = EstateDutyCell()

    var phase: Phase = .idle {
        didSet { dutyCell.set(phase.dutyState) }
    }
    /// The in-flight `launch()`. `stop()` waits for it, so a stop never races a
    /// half-wired host.
    var startTask: Task<Void, Error>?
    /// The first stop. Later stops await its value, which is what makes the
    /// report identical and the close happen once.
    var stopTask: Task<EstateHostStopReport, Never>?

    let stopSignal = EstateHostStopSignal()
    let ledger = EstateHostWorkerLedger()
    var workerTasks: [Task<Void, Never>] = []
    var governor: AutonomicGovernor?
    var governorRunTask: Task<Void, Never>?
    var acceleratorTask: Task<Void, Never>?
    /// Whether this host wrote its marker, so stop removes only what it wrote.
    var wroteMarker = false
    /// Extra worker bodies added through `addTestWorker`, launched by `start()`.
    var testWorkerBodies: [@Sendable () async -> Void] = []

    /// Creates a host for `handle`, an estate already open in `kit`. Nothing
    /// runs until `start()`.
    init(kit: GeniusLocusKit, handle: EstateHandle, config: EstateHostConfig) {
        self.kit = kit
        self.handle = handle
        self.config = config
    }
}
