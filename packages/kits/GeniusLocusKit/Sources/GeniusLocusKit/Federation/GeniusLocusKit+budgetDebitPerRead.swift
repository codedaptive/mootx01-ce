import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import LocusKit

public extension GeniusLocusKit {
    /// Per-read budget debit quantum.
    ///
    /// Spec §6 states "the federation layer debits [the budget] as inference
    /// is spent" but does not specify the debit amount. The fail-closed rule
    /// (as required when the spec is silent) is 0.01 per read, giving ~100
    /// reads on a full 1.0 budget. Grants whose budget is already 0.0 or
    /// below refuse all further reads.
    static let budgetDebitPerRead: Double = 0.01
}
