// RowStateError+CustomStringConvertible.swift

import Foundation

extension RowStateError: CustomStringConvertible {
    /// Compact state-and-verb descriptor without "illegal" prefix.
    /// GateViolation.description wraps this as "illegal state transition: {self}"
    /// to produce the canonical form the AriaMcpKit describe_gate_rejection
    /// parser expects: "illegal state transition: active --reject-->".
    public var description: String {
        switch self {
        case .illegalTransition(let state, let verb):
            // English lowercase via RowState.description and RowVerb.rawValue,
            // matching the ARIA verb surface tokens.
            return "\(state) --\(verb.rawValue)-->"
        case .violatesInvariant(let msg):
            return "safety invariant violation: \(msg)"
        }
    }
}
