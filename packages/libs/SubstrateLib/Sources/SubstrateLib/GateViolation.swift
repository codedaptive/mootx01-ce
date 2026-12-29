// GateViolation.swift
//
// Why `AuditGate.admit` refuses a write.

public enum GateViolation: Error, Sendable {
    /// A written slot is not declared in basis ∪ union for this instance.
    case undeclaredField(label: String)
    /// The value is out of the field's legal set or does not fit width.
    case illegalValue(label: String, value: Int64)
    /// The resulting transition is illegal or the combination forbidden
    /// (I-22). Carries the underlying RowStateAutomaton error.
    case basisViolation(Error)
    /// The state encoded in the write does not match what `verb` produces
    /// (state is verb-driven), or a capture used a non-capture verb or an
    /// illegal initial state.
    case stateInconsistentWithVerb(verb: String)
    /// The event name a caller asked to record is neither `verb`'s own token
    /// nor registered for it in `AuditGate.recordedEventNames`.
    case unregisteredEventName(verb: String, event: String)
}
