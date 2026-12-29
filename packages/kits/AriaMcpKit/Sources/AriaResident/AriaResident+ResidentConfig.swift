// AriaResident+ResidentConfig.swift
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
    /// Resident-daemon configuration, resolved by the caller and passed in as a value.
    public struct ResidentConfig: Sendable {
        public var port: UInt16
        public var maxBodyBytes: Int
        public var brainTickMs: Int
        public var monitoringPollMs: Int
        /// Manager stats-store path; nil/empty → telemetry off.
        public var statsStorePath: String?
        /// Obsidian vault root path (canonicalized); nil → vault resident mode off.
        /// When non-nil, `runResidentDaemon` starts a `VaultResidentService` that
        /// continuously syncs the estate with the vault. Callers supply this via
        /// `AriaResident.vaultPath(env:)`. Off by default.
        public var vaultPath: String?
        /// Estate→vault poll interval in seconds (default 60).
        /// Controls how often exportable drawers are pushed from estate to vault.
        public var vaultEstatePollSeconds: Int
        /// Factory that (re)builds the fact extractor on demand, called fresh at
        /// daemon start AND at every off→on preference edge, so an operator who
        /// turns the preference on after launch (or stages a model asset later)
        /// does not leave Signal 14 inert until the next restart. `nil` means
        /// no factory is available and Signal 14 remains inert regardless of the
        /// setting. Resolved by the caller (ServeCommand) so the daemon reads no
        /// environment and no paths itself; the closure itself re-reads the
        /// `fact_extraction` / `fact_extractor` preferences and re-runs
        /// `FactExtractorBuilder.build` each call, so a later asset install or
        /// provider switch is picked up without a restart. The built extractor
        /// carries its own FactExtractorModelSpec, which
        /// `resolveFactExtractionCycle` uses to derive the recipe ID.
        public var factExtractorFactory: (@Sendable () async -> (any FactExtractor)?)?
        public var factQualifierFactory: (@Sendable () async -> (any FactQualifier, FactQualificationPolicy, String?)?)?
        /// Signal 14 period (`duties.fact_extraction_cadence_seconds`), resolved
        /// by the caller from the settings module.
        public var factExtractionCadenceSeconds: TimeInterval
        /// Batch limits for the row-debt duties, resolved by the caller from the
        /// settings module and installed on the kit at daemon start.
        public var dutyLimits: DutyLimits
        /// Governor pool directory handed to every host. The default is LatticeLib's
        /// platform pool; nil skips the pool reduce. Internal, so only a test in
        /// this module overrides it.
        var poolDirectory: URL? = NovelPoolSubmitter.poolDirectory()
        /// Governor pool table artifact handed to every host; see `poolDirectory`.
        var poolTableArtifactURL: URL? = NovelPoolSubmitter.tableArtifactURL()

        public init(
            port: UInt16,
            maxBodyBytes: Int,
            brainTickMs: Int,
            monitoringPollMs: Int,
            statsStorePath: String?,
            vaultPath: String? = nil,
            vaultEstatePollSeconds: Int = 60,
            factExtractorFactory: (@Sendable () async -> (any FactExtractor)?)? = nil,
            factQualifierFactory: (@Sendable () async -> (any FactQualifier, FactQualificationPolicy, String?)?)? = nil,
            factExtractionCadenceSeconds: TimeInterval = FactExtractionSignal.defaultCadenceSeconds,
            dutyLimits: DutyLimits = DutyLimits()
        ) {
            self.port = port
            self.maxBodyBytes = maxBodyBytes
            self.brainTickMs = brainTickMs
            self.monitoringPollMs = monitoringPollMs
            self.statsStorePath = statsStorePath
            self.vaultPath = vaultPath
            self.vaultEstatePollSeconds = vaultEstatePollSeconds
            self.factExtractorFactory = factExtractorFactory
            self.factQualifierFactory = factQualifierFactory
            self.factExtractionCadenceSeconds = factExtractionCadenceSeconds
            self.dutyLimits = dutyLimits
        }
    }
}
