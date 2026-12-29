import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

/// Snapshot of all three bitmap columns for a row at a specific point
/// in time. Returned by `Estate.bitmapState(rowID:asOf:)`.
///
/// The three `Int64` columns are the row's `adjectiveBitmap`,
/// `operationalBitmap`, and `provenance` values as they would have
/// read at `asOf` — reconstructed by folding the row's audit log via
/// `AuditLogFold.projectStateAt` (clock-decision §11: state evolves
/// in ingest-HLC order; wall-clock is not a fold axis).
public struct BitmapState: Sendable {
    public let rowID: RowID
    public let asOf: HLC
    public let adjectiveBitmap: Int64
    public let operationalBitmap: Int64
    public let provenanceBitmap: Int64
}
