import Foundation

/// Provider-neutral extraction seam. Implementations include Apple's
/// Foundation Models and native NuExtract adapters.
public protocol FactExtractor: Sendable {
    var spec: FactExtractorModelSpec { get }
    /// Stable semantic runtime configuration; excludes leases, deadlines and owner IDs.
    var executionIdentity: String? { get }
    /// The template library this extractor fills (ADR-037), or nil when it
    /// uses none. GeniusLocusKit checks its bits against the estate's recorded
    /// bits at activation and records them.
    var templateLibrary: FactTemplateLibrary? { get }
    /// The confidence floor to cut this extractor's candidates at while the
    /// estate's `fact_confidence_floor` is unset (GeniusLocusKit, Fact
    /// review): a judge package's `default_cut` when its judge stage runs,
    /// nil otherwise, which leaves the floor at its default.
    var defaultConfidenceFloor: Double? { get }
    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse
}
