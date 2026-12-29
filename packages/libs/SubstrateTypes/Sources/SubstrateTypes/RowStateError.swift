// RowStateError.swift

import Foundation

/// Typed failure from row-state transition validation.
public enum RowStateError: Error, Sendable, Equatable {
    /// The verb is not permitted from the given state.
    case illegalTransition(RowState, RowVerb)
    /// A row invariant would be violated. The payload describes it.
    case violatesInvariant(String)
}
