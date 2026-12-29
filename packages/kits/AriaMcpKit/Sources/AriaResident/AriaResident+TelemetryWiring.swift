// AriaResident+TelemetryWiring.swift
import Foundation
import MootProductIdentity
import AriaMCP
import CognitionKit
import LatticeLib
import FactExtractionKit
import GeniusLocusKit
import NeuronKit
import ObserverSink
import IntellectusLib
import OSLog
import Synchronization
import VaultKit

extension AriaResident {
    // MARK: - Telemetry install (resident-mode, opt-in)

    /// What `installManagerTelemetry` returns when telemetry is wired: the durable
    /// store (for topology snapshot read/write and the monitoring gate) and the
    /// observer program (for its bounded recent window). Nil overall means
    /// telemetry is off — and off is free.
    public struct TelemetryWiring: Sendable {
        /// The durable stats store. Owns the persisted monitoring flag and the
        /// topology_snapshots table.
        public let store: StatsStore
        /// The resident observer program: installed window + enable decision.
        public let observer: Observer
    }
}
