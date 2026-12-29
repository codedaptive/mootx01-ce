import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

/// One source's fact-extraction state, from the duty's checkpoint for it:
/// the outcome, the reason it recorded (empty when none) and the recipe it was
/// extracted under.
public struct FactExtractionSourceStatus: Sendable, Equatable {
    public let outcome: FactExtractionOutcome
    public let reason: String
    public let recipeID: String
}
