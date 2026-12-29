import Foundation
import LocusKit
import PersistenceKit

/// Why a recall time convergence pass stopped. Rows rewritten before the
/// failure keep their new text; a rerun continues idempotently.
public enum RecallTimeConvergenceError: Error, Equatable {
    /// A candidate row whose `id` is not text; the pass cannot address it.
    case rowWithoutTextID(String)
    /// The storage decoded `recalledAt` as a timestamp: it is opened with
    /// the LocusKit schema, so the pass cannot see the stored text. A caller
    /// error, never counted as unreadable.
    case schemaOpenedStorage
}
