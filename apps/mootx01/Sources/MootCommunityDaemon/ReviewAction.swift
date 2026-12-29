// ReviewAction.swift
// A proposed review action the caller may apply or reverse (CORE-05).

import Foundation

/// A proposed action the caller may apply or reverse during a review session.
///
/// Actions have stable identities: the id is derived deterministically from
/// the session id + the drawer id the action targets. This means the same
/// drawer in the same session always produces the same action id.
///
/// reversalAvailable is dynamic — it is true only when the action has been
/// applied (in durable state) and not yet reversed. At initial session
/// generation time it is false for new actions.
public struct ReviewAction: Sendable, Equatable, Codable {
    /// Stable UUID derived from session id + target drawer id.
    public let id: UUID
    /// Non-empty description of what applying this action will do.
    public let expectedEffect: String
    /// True if this action type supports reversal in principle.
    public let isReversible: Bool
    /// True only when the action has been applied and can currently be reversed.
    /// Updated dynamically from durable state when the session is retrieved.
    public let reversalAvailable: Bool

    public init(id: UUID, expectedEffect: String, isReversible: Bool, reversalAvailable: Bool) {
        self.id = id
        self.expectedEffect = expectedEffect
        self.isReversible = isReversible
        self.reversalAvailable = reversalAvailable
    }
}
