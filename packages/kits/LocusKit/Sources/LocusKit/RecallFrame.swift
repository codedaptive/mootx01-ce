import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// MARK: - RecallFrame

/// Slots for the `recall` verb. Per spec § 7.8.3.
public struct RecallFrame: Sendable {
    /// Filter chain interpreted as implicit conjunction
    /// (equivalent to `Filter.all(filterChain)`). Per spec § 7.9.1.
    /// An empty chain is accepted: `BitmapEvaluator.insertDefaults`
    /// prepends default state, trust, and sensitivity filters before
    /// evaluation, so an empty chain recalls currently-believed content.
    public var filterChain: [Filter]
    /// How much of each row to hydrate. Per spec § 7.3.
    public var hydrationLevel: HydrationLevel
    /// Maximum rows per page. nil = implementation default.
    public var limit: Int?
    /// Ordering of results.
    public var ordering: Ordering
    /// Historical reconstruction — return rows as they were at
    /// this timestamp. nil = current state. Per spec § 6.8.
    public var asOf: HLC?
    /// How many of the surfaced rows to write as recall-trace rows.
    /// nil = write NO trace rows (the default). n = write at most the
    /// first n rows that were returned to the caller. Only the
    /// GLK RecallDirector primary locus call sets this; all other
    /// estate.recall calls leave it nil to avoid silent write amplification.
    /// Zero trace rows is correct for internal or VaultBridge-style scans
    /// that do not participate in the reward cycle.
    public var traceLimit: Int?

    public init(
        filterChain: [Filter],
        hydrationLevel: HydrationLevel = .structured,
        limit: Int? = nil,
        ordering: Ordering = .byEventTimeDesc,
        asOf: HLC? = nil,
        traceLimit: Int? = nil
    ) {
        self.filterChain = filterChain
        self.hydrationLevel = hydrationLevel
        self.limit = limit
        self.ordering = ordering
        self.asOf = asOf
        self.traceLimit = traceLimit
    }
}
