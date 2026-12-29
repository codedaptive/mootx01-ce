// AutonomicGovernor+GovernorReport.swift
//
// What one tick of `AutonomicGovernor` (AutonomicGovernor.swift) fired.

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

extension AutonomicGovernor {
    /// What fired on one tick — returned for tests; ignored by `run()`.
    public struct GovernorReport: Sendable {
        public let dreamingFired: Bool
        public let signalsTicked: Bool
        /// True when this tick dispatched a graph-analytics scan Task.
        public let graphAnalyticsFired: Bool
        /// True when this tick dispatched a graph-centrality producer Task —
        /// the duty that computes per-drawer eigenvalue centrality and
        /// registers the GraphCache the recall `graph` column reads.
        public let graphCentralityFired: Bool
        /// True when this tick dispatched a preference producer Task — the duty
        /// that fits per-drawer Bradley-Terry preference strengths from the
        /// recall-trace reward history and registers the PreferenceStore the
        /// recall `preference` column reads.
        public let preferenceFired: Bool
        /// True when this tick dispatched a topology-snapshot duty Task.
        public let topologySnapshotFired: Bool
        /// True when this tick ran the PoolReducer (novel-token merge-back).
        /// Reflects the cadence gate firing — true even on an empty-pool no-op
        /// or a logged reduce error. False when the cadence has not elapsed or
        /// no pool paths are configured.
        public let poolReduceFired: Bool
        /// True when this tick LIVE-SWAPPED the word-class table after a
        /// non-noop reduce — the running tagger adopted the artifact in-session
        /// (no restart). False on a noop/absent reduce, even after a reseed.
        public let tableSwapped: Bool
        /// The word-class table version after this tick. Bumped on every live
        /// swap; lets tests/telemetry observe in-session learning.
        public let tableVersion: UInt64
        /// True when this tick dispatched a GC sweep Task via
        /// `kit.sweepStaleInFlightJobs`. The sweep probes stream drain leases
        /// and reclaims orphaned cur→new rows for stale streams.
        /// False when the cadence has not yet elapsed (30 s default).
        public let gcSweepFired: Bool
        /// True when REM-BETA was due this tick and an HNSW maintenance handle was
        /// passed to the governor, enabling BETA compaction and
        /// `reclaimSupersededGenerations`. False when BETA was not due or no handle
        /// is installed. Reports the cadence/handle gate regardless of the cycle's
        /// outcome. Mirrors Rust `GovernorReport.hnsw_reclaim_fired`.
        public let hnswReclaimFired: Bool
    }
}
