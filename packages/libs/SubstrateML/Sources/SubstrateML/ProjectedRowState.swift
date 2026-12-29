// ProjectedRowState.swift
//
// The row state `AuditLogFold` projects; the overview is in AuditLogFold.swift.

import Foundation
import SubstrateTypes

// MARK: - Projected row state
//
// The fold reconstructs the row's three bitmaps, its lattice anchor, its
// state byte, its tombstone flag, and the HLC of its last event.
// Fingerprint is derived from the
// bitmaps + lattice anchor + manifest hyperplane seeds and is
// not stored on the projected state directly; the caller
// recomputes if needed.

public struct ProjectedRowState: Sendable, Equatable {
    public var rowId: UUID
    public var nounType: NounType
    public var stateRaw: UInt8
    public var adjectiveBitmap: Int64
    public var operationalBitmap: Int64
    public var provenanceBitmap: Int64
    public var latticeAnchor: LatticeAnchor
    public var tombstoned: Bool
    /// HLC of the last event that affected this row. Stable
    /// post-projection.
    public var lastEventHLC: HLC

    public init(rowId: UUID, nounType: NounType, stateRaw: UInt8,
                adjectiveBitmap: Int64, operationalBitmap: Int64,
                provenanceBitmap: Int64, latticeAnchor: LatticeAnchor,
                tombstoned: Bool, lastEventHLC: HLC) {
        self.rowId = rowId
        self.nounType = nounType
        self.stateRaw = stateRaw
        self.adjectiveBitmap = adjectiveBitmap
        self.operationalBitmap = operationalBitmap
        self.provenanceBitmap = provenanceBitmap
        self.latticeAnchor = latticeAnchor
        self.tombstoned = tombstoned
        self.lastEventHLC = lastEventHLC
    }
}
