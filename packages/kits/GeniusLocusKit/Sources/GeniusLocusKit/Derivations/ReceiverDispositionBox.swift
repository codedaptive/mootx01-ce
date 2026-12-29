import Foundation
import os

/// Carries the receiver's commit decision out of the `@Sendable`
/// acceptance writer LocusKit runs inside its transaction.
final class ReceiverDispositionBox: Sendable {
    private let state = OSAllocatedUnfairLock(initialState: ReceiverAcceptanceDecision(.commit, .waiting))
    var value: ReceiverAcceptanceDecision { state.withLock { $0 } }
    func set(_ decision: ReceiverAcceptanceDecision) { state.withLock { $0 = decision } }
}
