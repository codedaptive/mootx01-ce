import Foundation

// MARK: - Allowed m values

/// Conformance-restricted band counts for MIH (§1.7 note).
///
/// Restricting to {4,8,16,32} keeps sub_bits ∈ {64,32,16,8}, ensuring
/// each band fits within one u64 word. m=2 (sub_bits=128, word-straddle)
/// is excluded from the conformance suite and requires a separate harness.
public enum MIHBandCount: UInt32, Sendable, CaseIterable {
    case m4  = 4
    case m8  = 8
    case m16 = 16
    case m32 = 32

    /// Bits per band: 256 / m.
    public var subBits: UInt32 { 256 / self.rawValue }
}
