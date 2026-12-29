import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

/// One candidate migration plan. The fields are exactly those the
/// `capture` path honours.
public struct MigrationPlan: Sendable, Equatable, Codable {
    /// Human-readable plan name; also the branch name and the key the
    /// caller uses to confirm promotion.
    public let name: String
    /// Room every migrated drawer is filed into under this plan.
    public let room: String
    /// UDC lattice code every migrated drawer is anchored to.
    public let latticeCode: String
    /// Embedding model id tagged on every migrated drawer.
    public let embeddingModelID: String
    /// Sensitivity tier applied to every migrated drawer.
    public let sensitivity: AdjectiveSensitivity

    public init(
        name: String,
        room: String,
        latticeCode: String,
        embeddingModelID: String,
        sensitivity: AdjectiveSensitivity = .normal
    ) {
        self.name = name
        self.room = room
        self.latticeCode = latticeCode
        self.embeddingModelID = embeddingModelID
        self.sensitivity = sensitivity
    }
}
