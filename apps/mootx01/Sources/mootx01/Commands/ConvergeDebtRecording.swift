// ConvergeDebtRecording.swift
//
// What an upgrade convergence step still owes, by step name. A step records
// its debt before it starts work and clears it when done, so a step killed
// part-way is resumed by the next `mootx01 upgrade`. `ConvergeDebtLedger` is
// the durable store; tests pass a recording fake.

protocol ConvergeDebtRecording: Sendable {
    /// The items `step` still owes; empty when it owes nothing.
    func owed(_ step: String) throws -> Set<String>
    /// Replace what `step` owes with `owes`, keeping every other step's debt.
    func record(_ step: String, owes: Set<String>) throws
    /// Forget `step`'s debt.
    func clear(_ step: String) throws
}
