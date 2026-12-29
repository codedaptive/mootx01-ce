import Foundation
import LocusKit
import SubstrateML

/// Truncation and availability diagnostics — every place a bounded
/// pass may have dropped candidates is visible here, never silent.
public struct TieredSearchDiagnostics: Sendable, Equatable {
    /// False when a lexical lane ran and the estate has no registered
    /// VectorStore (the lexical lanes are honest no-ops, matching the
    /// hunter's reporting). A tier-1-only run reports true — the typed
    /// lane needs no vector store.
    public let vectorStoreAvailable: Bool
    /// Probe IDs scanned by the shared lexical retrieval pass (0 when
    /// no lexical lane ran).
    public let probesScanned: Int
    /// The typed sweep's coordinate buckets that hit the bucket cap
    /// (0 when tier 1 did not run).
    public let sweepTruncatedBuckets: Int
    /// Qualifying candidates seen per lane BEFORE the fetch cap —
    /// candidates > fetched means the cap truncated that lane.
    public let tier1Candidates: Int
    public let tier2Candidates: Int
    public let tier3Candidates: Int
    /// Tier-1 proven findings excluded by the search's sensitivity
    /// posture (ceiling above `.elevated`). Counted apart so the
    /// gate's activity is visible in the report — the same reason the
    /// typed proposal loop counts `ceilingSkipped` separately.
    public let tier1CeilingFiltered: Int

    static let empty = TieredSearchDiagnostics(
        vectorStoreAvailable: true, probesScanned: 0, sweepTruncatedBuckets: 0,
        tier1Candidates: 0, tier2Candidates: 0, tier3Candidates: 0,
        tier1CeilingFiltered: 0)
}
