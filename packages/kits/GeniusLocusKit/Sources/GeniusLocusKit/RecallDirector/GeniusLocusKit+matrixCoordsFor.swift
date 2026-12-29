import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

public extension GeniusLocusKit {
    // MARK: - Matrix coord helper

    /// Derive MatrixValueCoords from a Drawer's three bitmap fields.
    ///
    /// Uses the same fieldPath/value pairs the AuditBridge writes to the
    /// UnifiedAuditLog when a drawer is captured: "adjective", "operational",
    /// and "provenance". Zero bitmaps are excluded because MatrixTier.applyCapture
    /// skips zero-bitmap coords — a zero-bitmap field never appears as a key in
    /// the O or T matrices, so including it as a query or candidate coord would
    /// always produce a cache miss and contribute 0.0 to the score.
    internal func matrixCoordsFor(drawer: LocusKit.Drawer) -> [MatrixValueCoord] {
        var coords: [MatrixValueCoord] = []
        if drawer.adjectiveBitmap != 0 {
            coords.append(MatrixValueCoord(
                fieldPath: "adjective",
                value: .bitmap(UInt64(bitPattern: drawer.adjectiveBitmap))
            ))
        }
        if drawer.operationalBitmap != 0 {
            coords.append(MatrixValueCoord(
                fieldPath: "operational",
                value: .bitmap(UInt64(bitPattern: drawer.operationalBitmap))
            ))
        }
        if drawer.provenance != 0 {
            coords.append(MatrixValueCoord(
                fieldPath: "provenance",
                value: .bitmap(UInt64(bitPattern: drawer.provenance))
            ))
        }
        return coords
    }
}
