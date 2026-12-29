// GeniusLocusKit+RebuildProgress.swift
//
// Rebuild progress: the latest report, its box and the host observer.
// Part of the GeniusLocusKit actor; its stored state is in GeniusLocusKit.swift.

import ConvergenceKit
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import LatticeLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateML
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {

    /// The running rebuild's latest progress report, nil when no rebuild
    /// span is open.
    public func derivedRebuildProgress(for handle: EstateHandle) -> RebuildProgress? {
        rebuildProgressBoxes[handle]?.latest
    }

    /// The estate's progress box, created on first use. The retrain's
    /// progress closure captures it and records through it.
    internal func rebuildProgressBox(_ handle: EstateHandle) -> RebuildProgressBox {
        if let box = rebuildProgressBoxes[handle] { return box }
        let box = RebuildProgressBox()
        rebuildProgressBoxes[handle] = box
        return box
    }

    /// Record a rebuild progress report and hand it to the estate's host
    /// observer, if one is registered.
    internal func recordRebuildProgress(_ handle: EstateHandle, _ progress: RebuildProgress) {
        rebuildProgressBox(handle).record(progress)
    }

    /// Register (or clear, with nil) the host's rebuild progress observer for
    /// `handle`. The resident daemon and the drain command register a stderr
    /// heartbeat; the kit itself never prints.
    public func setRebuildProgressObserver(_ handle: EstateHandle, _ observer: RebuildProgressObserver?) {
        rebuildProgressBox(handle).observer = observer
    }
}
