import Foundation
import LocusKit
import SubstrateML

/// One sweep's outcome. Deterministic for a given estate state.
public struct ConflictProjectionSweepReport: Sendable {
    /// Projection exclusion counts (`coverage: projected/scanned`).
    public let diagnostics: ConflictProjectionDiagnostics
    /// Coordinate buckets that hit the cap (report line only when > 0).
    public let truncatedBuckets: Int
    /// Within-bucket pairs evaluated this sweep.
    public let pairsEvaluated: Int
    public let counts: ConflictSweepCounts
    /// Full detail for ProvenContradiction findings: the block the surface
    /// renders (result id, rule, coordinate, reasons, source ids).
    public let proven: [ConflictFinding]
    /// Full detail for HistoricalSuccession findings — the "superseded,
    /// not conflicting" ledger.
    public let historical: [ConflictFinding]
}
