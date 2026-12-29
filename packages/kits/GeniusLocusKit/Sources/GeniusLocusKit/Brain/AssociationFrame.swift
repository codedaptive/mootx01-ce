import Foundation
import LocusKit

/// Brain-layer association frame for the `associate` verb. Mirrors
/// the substrate-side `AssociateFrame` (`Verbs/AssociateFrame.swift`) with
/// the same three fields. The scheduler converts to `AssociateFrame`
/// before dispatch.
public struct AssociationFrame: Sendable, Equatable, Codable {
    public let a: RowID
    public let b: RowID
    public let weight: Double

    public init(a: RowID, b: RowID, weight: Double) {
        self.a = a
        self.b = b
        self.weight = weight
    }
}
