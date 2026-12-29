// EstateHostConfig.swift
import Foundation
import AriaMCP
import CognitionKit
import FactExtractionKit
import GeniusLocusKit
import LatticeLib
import NeuronKit
import ObserverSink
import Synchronization

/// Everything one host needs besides the kit and the handle.
struct EstateHostConfig: Sendable {
    /// Who owns the estate; decides the marker and the close.
    var ownership: EstateHostOwnership
    /// The marker a `.host` host writes; ignored for `.caller`.
    var marker: EstatePIDMarker?
    /// Autonomic governor base tick, ms. Also the preference-reconciliation period.
    var brainTickMs: Int
    /// Period of the fact-extraction duty worker, seconds (at least 1).
    var dutyCadenceSeconds: Int
    /// Period of the fast duty lane (span encode) and of the two on-demand
    /// duties that are drained when something queued them, seconds (at least 1).
    var fastCadenceSeconds: Int
    /// Period of the five slow duty workers (subject backfill, lattice score, wing lexicon, room topics, chest rebin), seconds (at least 1).
    var slowDutySeconds: Int
    /// Period of the anomaly-sweep duty worker, seconds (at least 1).
    var anomalySweepSeconds: Int
    var launchesDerivedAccelerators: Bool
    var frozen: Bool
    var launchNow: Date
    var connectionSecret: String?
    /// Batch limits for the row-debt duties, installed on the kit for this estate.
    var dutyLimits: DutyLimits
    /// Signal 14 period; also the cadence handed to the off-to-on spec factory.
    var factExtractionCadenceSeconds: TimeInterval
    /// Rebuilds the fact extractor on demand; nil leaves Signal 14 inert and,
    /// on a rebuild, unregisters the extractor an earlier build activated.
    var factExtractorFactory: (@Sendable () async -> (any FactExtractor)?)?
    /// Rebuilds the fact qualifier on demand.
    var factQualifierFactory: (@Sendable () async -> (any FactQualifier, FactQualificationPolicy, String?)?)?
    /// The shared manager stats store, or nil when telemetry is off. Each host
    /// builds its OWN topology closures over it, keyed by its own estate UUID.
    var statsStore: StatsStore?
    /// Where the governor's pool reducer reads submitted tokens from. The
    /// default is LatticeLib's platform pool; nil skips the pool reduce. Only a
    /// test overrides it.
    var poolDirectory: URL?
    /// The writable table artifact the pool reducer merges into. nil skips the
    /// pool reduce, as a nil `poolDirectory` does.
    var poolTableArtifactURL: URL?
    /// The clock the host's AutonomicGovernor reads once per tick. The governor
    /// passes that instant to every daemon and to the graph-analytics scan. The
    /// production default is the wall clock; a test pins it.
    var governorClock: @Sendable () -> Date

    init(
        ownership: EstateHostOwnership,
        marker: EstatePIDMarker?,
        brainTickMs: Int,
        dutyCadenceSeconds: Int,
        fastCadenceSeconds: Int,
        slowDutySeconds: Int = DutySchedule.productSlowDutySeconds,
        anomalySweepSeconds: Int = DutySchedule.productAnomalySweepSeconds,
        launchesDerivedAccelerators: Bool,
        frozen: Bool,
        launchNow: Date,
        connectionSecret: String?,
        dutyLimits: DutyLimits = DutyLimits(),
        factExtractionCadenceSeconds: TimeInterval = FactExtractionSignal.defaultCadenceSeconds,
        factExtractorFactory: (@Sendable () async -> (any FactExtractor)?)? = nil,
        factQualifierFactory: (@Sendable () async -> (any FactQualifier, FactQualificationPolicy, String?)?)? = nil,
        statsStore: StatsStore? = nil,
        poolDirectory: URL? = NovelPoolSubmitter.poolDirectory(),
        poolTableArtifactURL: URL? = NovelPoolSubmitter.tableArtifactURL(),
        governorClock: @escaping @Sendable () -> Date = { Date() }
    ) {
        self.ownership = ownership
        self.marker = marker
        self.brainTickMs = brainTickMs
        self.dutyCadenceSeconds = dutyCadenceSeconds
        self.fastCadenceSeconds = fastCadenceSeconds
        self.slowDutySeconds = slowDutySeconds
        self.anomalySweepSeconds = anomalySweepSeconds
        self.launchesDerivedAccelerators = launchesDerivedAccelerators
        self.frozen = frozen
        self.launchNow = launchNow
        self.connectionSecret = connectionSecret
        self.dutyLimits = dutyLimits
        self.factExtractionCadenceSeconds = factExtractionCadenceSeconds
        self.factExtractorFactory = factExtractorFactory
        self.factQualifierFactory = factQualifierFactory
        self.statsStore = statsStore
        self.poolDirectory = poolDirectory
        self.poolTableArtifactURL = poolTableArtifactURL
        self.governorClock = governorClock
    }
}
