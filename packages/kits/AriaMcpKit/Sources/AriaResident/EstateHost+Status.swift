// EstateHost+Status.swift
import Foundation
import AriaMCP
import CognitionKit
import FactExtractionKit
import GeniusLocusKit
import LatticeLib
import NeuronKit
import ObserverSink
import Synchronization

extension EstateHost {
    /// Worker loops launched and not yet ended. Read by tests and by the stop
    /// report; the governor is not counted.
    nonisolated var liveWorkerCount: Int {
        ledger.liveCount
    }

    /// The host's duty state: `notStarted` before the first start, `starting`
    /// while a start is in flight, `running` after a successful start, and
    /// `stopped` after a stop or a failed start. Readable from any thread without
    /// awaiting the host.
    nonisolated var dutyState: EstateDutyState {
        dutyCell.get()
    }

    /// The roster entry for this host: the estate it serves and a live read of
    /// `dutyState`. Built per call, so the entry keeps reporting after the host
    /// has moved to another task.
    nonisolated var status: EstateHostStatus {
        let cell = dutyCell
        return EstateHostStatus(handle: handle, dutyState: { cell.get() })
    }
}
