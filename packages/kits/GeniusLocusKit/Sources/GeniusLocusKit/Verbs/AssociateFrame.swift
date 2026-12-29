import Foundation
import SubstrateTypes
import LocusKit

/// Slots for the `associate` verb.
///
/// `associate` files a new Association row from drawer `a` to drawer `b`
/// unless a row with the same natural key (source and target drawer ids,
/// wing and room names, and label) exists; then it is a no-op. An
/// existing row is never strengthened (cookbook §10.8 asks for
/// create-or-strengthen). Substrate-driven (Brain layer / dreaming
/// daemon). The GLK surface declares the frame so the nine-verb shape
/// is consistent.
public struct AssociateFrame: Sendable, Equatable {
    /// One endpoint of the association.
    public let a: RowID
    /// The other endpoint.
    public let b: RowID
    /// Weight of the association, nominally in [0, 1]; not validated. GLK
    /// passes it to LocusKit's `Estate.associate`, which does not read or
    /// store it.
    public let weight: Double

    public init(a: RowID, b: RowID, weight: Double) {
        self.a = a
        self.b = b
        self.weight = weight
    }
}
