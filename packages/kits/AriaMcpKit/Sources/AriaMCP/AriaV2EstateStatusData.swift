import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public struct AriaV2EstateStatusData: Sendable, Equatable {
    /// Registered stored-signal capabilities; reading these never runs inference.
    public let signals: [SignalCapability]
    public let estateID: UUID
    public let estateName: String
    public let memoryCount: Int
    public let factCount: Int
    public let drains: [AriaV2DrainStatusEntry]
    /// FDC floor state: `current`, `missing`, or `stale`.
    /// Computed from `aria.fdc.recalced_data_version` meta against the
    /// current `FDC.recalculationVersion`. See contract §5.
    public let fdcRecalculation: String
    /// Recall-trace depth, or nil when the count could not be read.
    ///
    /// Absent is NOT zero, and the distinction is the point: a fabricated
    /// zero is indistinguishable from a genuinely empty trace table and would
    /// lie about how deep the reward pipeline actually is.
    public let recallTraceCount: Int?
    /// Sync backend state, or `local-only` when no sync engine is wired.
    /// Always present so a consumer never has to guess from an absent field.
    public let syncState: String
    /// Subject debt: how many sensitivity-visible, non-empty memories carry a
    /// subject, out of how many are eligible for one. The gap is the debt the
    /// `subject_backfill` lane works through.
    public let subjectsBearing: Int
    public let subjectsEligible: Int
    /// Shared-content reclaim state, present only when a migration record
    /// exists — an estate that never ran detection leaves the shape unchanged.
    public let sharedContentMigration: AriaV2SharedContentMigration?
    /// Version-skew advisory forwarded from the context.  `nil` when no skew
    /// was detected.  Surfaced as `version_skew` in the structured data.
    /// Defaults to `nil` so call sites that have no advisory need not change.
    public let versionSkewAdvisory: String?
    /// Upstream-release advisory resolved from the provider at call time.
    /// `nil` when the provider is absent or returns nil.  Surfaced as
    /// `update_available` in the structured data; omitted entirely when `nil`.
    /// Defaults to `nil` so call sites without the provider need not change.
    public let updateAdvisory: String?
    /// The estate-wide fact confidence floor (contract 2.0.0 C17): extracted
    /// facts below it are not stored. 0 until the user sets one. Surfaced as
    /// `fact_confidence_floor`, always present.
    public let factConfidenceFloor: Double
    /// Where each of the estate's encoders runs (GeniusLocusKit
    /// `encoderPlacements(for:)`). Surfaced as `encoders`, always present:
    /// an empty array when no encoder is activated.
    public let encoders: [AriaV2EncoderPlacementEntry]
    /// Where each fact-chain model this process loaded runs, on the compute
    /// ladder (ModelRuntimeKit `ModelPlacements`, the latest load per
    /// model, worker children included). Surfaced as `fact_models`, always
    /// present: an empty array before any fact-chain model has loaded.
    public let factModels: [AriaV2FactModelPlacementEntry]

    // Explicit init so existing callers can omit `versionSkewAdvisory`, `updateAdvisory`, `signals`, the floor,
    // `encoders` and `factModels`.
    public init(
        estateID: UUID, estateName: String, memoryCount: Int, factCount: Int,
        drains: [AriaV2DrainStatusEntry], fdcRecalculation: String,
        recallTraceCount: Int?, syncState: String,
        subjectsBearing: Int, subjectsEligible: Int,
        sharedContentMigration: AriaV2SharedContentMigration?,
        versionSkewAdvisory: String? = nil,
        updateAdvisory: String? = nil,
        signals: [SignalCapability] = [],
        factConfidenceFloor: Double = 0,
        encoders: [AriaV2EncoderPlacementEntry] = [],
        factModels: [AriaV2FactModelPlacementEntry] = []
    ) {
        self.estateID = estateID
        self.estateName = estateName
        self.memoryCount = memoryCount
        self.factCount = factCount
        self.drains = drains
        self.fdcRecalculation = fdcRecalculation
        self.recallTraceCount = recallTraceCount
        self.syncState = syncState
        self.subjectsBearing = subjectsBearing
        self.subjectsEligible = subjectsEligible
        self.sharedContentMigration = sharedContentMigration
        self.versionSkewAdvisory = versionSkewAdvisory
        self.updateAdvisory = updateAdvisory
        self.signals = signals
        self.factConfidenceFloor = factConfidenceFloor
        self.encoders = encoders
        self.factModels = factModels
    }
}
