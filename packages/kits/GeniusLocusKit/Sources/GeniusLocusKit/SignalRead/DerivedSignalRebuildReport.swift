import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit

public struct DerivedSignalRebuildReport: Codable, Sendable, Equatable {
    public var touchedWings: [String] = []
    public var rebuiltWings: [String] = []
    public var lexiconWings: [String] = []
    /// Touched wings whose lexicon was already current (its stored membership
    /// revision matches the wing's admitted cohort and it is not dirty): left
    /// as they were, neither built nor owed.
    public var currentLexiconWings: [String] = []
    public var topicRooms: [String] = []
    public var owedTopicRooms: [String] = []
    /// Every signal of a touched wing or room that was refused or failed.
    /// Non-empty only when `completed` is false.
    public var owedSignals: [OwedDerivedSignal] = []
    public var completed: Bool = true
    public init() {}

    mutating func owe(_ scopeID: String, lane: String, reason: String) {
        completed = false
        owedSignals.append(.init(scopeID: scopeID, lane: lane, reason: reason))
    }
}
