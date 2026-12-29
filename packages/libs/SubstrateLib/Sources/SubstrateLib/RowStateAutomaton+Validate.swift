// RowStateAutomaton+Validate.swift
//
// `RowStateAutomaton.validate`, the § 9 transition gate.

import SubstrateTypes

extension RowStateAutomaton {
    /// Validate that `(state, verb) → next` is legal and that
    /// the resulting field combinations satisfy I-22. Throws on
    /// any violation. This is the § 9 RowVerb transition gate used by
    /// AuditGate and LocusKit's estate verbs; Substrate.mutate/withdraw use § 10.
    public static func validate(
        from state: RowState,
        on verb: RowVerb,
        targetingFields fields: BitmapFields
    ) throws -> RowState {
        guard let next = transition(from: state, on: verb) else {
            throw RowStateError.illegalTransition(state, verb)
        }
        try ForbiddenCombinations.check(state: next, fields: fields)
        return next
    }
}

// MARK: - C1 rule (cookbook § 2.9)
//
// LocusKit's `mutateAdjective` reaches
// `RowStateAutomaton.validate(from:on:targetingFields:)` through
// `AuditGate.admit(verb: .mutate)` before committing, so a forbidden
// combination (notably state=accepted with sensitivity above elevated)
// cannot be written. The reference implementation here is that validator.
