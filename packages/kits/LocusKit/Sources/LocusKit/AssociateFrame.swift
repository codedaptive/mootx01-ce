import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// MARK: - AssociateFrame

/// Slots for the `associate` verb at the LocusKit substrate.
///
/// Attempts to insert an Association row between two drawers (cookbook §10.8).
/// It never strengthens one: an existing row with the same source wing, room
/// and drawer ID, target wing, room and drawer ID, and label is left unchanged.
public struct AssociateFrame: Sendable {
    /// One endpoint of the association.
    public var a: RowID
    /// The other endpoint.
    public var b: RowID
    /// Coarse weight, nominally in [0, 1]; the range is not checked. `associate`
    /// accepts it and does not store it. No signal source is recorded either:
    /// the association row is built with operational bitmap 0.
    public var weight: Double

    public init(a: RowID, b: RowID, weight: Double) {
        self.a = a
        self.b = b
        self.weight = weight
    }
}
