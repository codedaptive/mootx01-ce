// TransitionKey.swift
//
// The (from, verb) key of the § 9 lifecycle table.

import SubstrateTypes

/// Composite key (from, verb) for the § 9 lifecycle table.
public struct TransitionKey: Hashable, Sendable {
    public let from: RowState
    public let verb: RowVerb

    public init(_ from: RowState, _ verb: RowVerb) {
        self.from = from
        self.verb = verb
    }
}
