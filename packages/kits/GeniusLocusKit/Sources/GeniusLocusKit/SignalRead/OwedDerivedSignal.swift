import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit

/// One derived signal the tail did not publish: the wing or room it belongs
/// to, the lane (`lsa`, `lexicon` or `topics`) and the cause. A budget
/// refusal carries the builder's reason (`full_vocabulary_matrix_budget`,
/// `budgetExceeded`); a failed build carries the error text. The signal stays
/// owed to its duty, and the rows the caller wrote are unaffected.
public struct OwedDerivedSignal: Codable, Sendable, Equatable {
    public var scopeID: String
    public var lane: String
    public var reason: String
    public init(scopeID: String, lane: String, reason: String) {
        self.scopeID = scopeID; self.lane = lane; self.reason = reason
    }
}
