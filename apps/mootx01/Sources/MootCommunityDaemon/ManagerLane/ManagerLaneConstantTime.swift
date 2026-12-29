// ManagerLaneConstantTime.swift
//
// The constant-time byte comparison the gate and the SCRAM primitives use for secrets.

/// Byte comparison whose time does not depend on where the inputs differ.
enum ManagerLaneConstantTime {
    /// True when both inputs hold the same bytes. Lengths are compared first: every
    /// secret compared here (a StoredKey, a token hash, a setup code) has a fixed,
    /// public length.
    static func equal<A: Collection<UInt8>, B: Collection<UInt8>>(_ lhs: A, _ rhs: B) -> Bool {
        guard lhs.count == rhs.count else { return false }
        return zip(lhs, rhs).reduce(UInt8(0)) { $0 | ($1.0 ^ $1.1) } == 0
    }
}
