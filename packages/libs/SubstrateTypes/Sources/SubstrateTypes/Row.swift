// Row.swift
//

// A substrate row at its current state. Mirrors the row layout
// in cookbook § 2.1. Pure data — no logic, no I/O. The full
// substrate (containing rows + audit log + matrices) stays in
// SubstrateLib alongside the verb implementations.

import Foundation

/// Row identifier. Its wire form is UUID's 16-byte big-endian encoding.
/// The typealias lets call sites use the substrate vocabulary
/// (`RowId`) while remaining transparently a `UUID` value.
public typealias RowId = UUID

/// A substrate row at its current state. Mirrors the row layout
/// in cookbook § 2.1.
public struct Row: Sendable {
    /// Row identifier.
    public let id: UUID
    /// Noun category of this row.
    public let nounType: NounType
    /// Lifecycle state. See cookbook § 9.1.
    public var state: RowState
    /// Adjective bitmap column. Bit layout: `RowBitmaps`.
    public var adjectiveBitmap: Int64
    /// Operational bitmap column. Bit layout: `RowBitmaps`.
    public var operationalBitmap: Int64
    /// Provenance bitmap column. Bit layout: `RowBitmaps`.
    public var provenanceBitmap: Int64
    /// 256-bit structural fingerprint.
    public var fingerprint: Fingerprint256
    /// Topic coordinate.
    public var latticeAnchor: LatticeAnchor
    /// Lineage row identifier, nil when the row has no lineage.
    public var lineageId: UUID?
    /// Payload bytes, nil when no payload is held.
    public var content: Data?

    /// Creates a row. `lineageId` and `content` default to nil.
    public init(id: UUID, nounType: NounType, state: RowState,
                adjectiveBitmap: Int64, operationalBitmap: Int64,
                provenanceBitmap: Int64, fingerprint: Fingerprint256,
                latticeAnchor: LatticeAnchor,
                lineageId: UUID? = nil, content: Data? = nil) {
        self.id = id
        self.nounType = nounType
        self.state = state
        self.adjectiveBitmap = adjectiveBitmap
        self.operationalBitmap = operationalBitmap
        self.provenanceBitmap = provenanceBitmap
        self.fingerprint = fingerprint
        self.latticeAnchor = latticeAnchor
        self.lineageId = lineageId
        self.content = content
    }
}
