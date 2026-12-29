import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public struct LatticeSuggestion: Sendable, Equatable {
    public let resultID: String
    public let sourceID: String
    public let sourceRevisionDigest: String
    public let workKeyDigest: String
    public let currentCode: String
    public let suggestedCode: String
    public let rawScore: Double
    public let packageID: String
    public let catalogID: String
    public let policyProfileID: String
}
