import Foundation

/// One kind's accept rule at one level (`level-map.json`): the strong
/// variant's score byte `A`, and the weak variants' bytes `B`. A candidate is
/// accepted when `A >= tA`, or when `A >= bA` and some weak variant's
/// `B >= tB[variant]`. An empty `tB` is "A alone": accept at `A >= tA` only,
/// with `bA == tA` (no backup band), so each A-alone rule has one form and
/// two maps that route alike compare equal. Bytes are `FactSignalQuant`
/// bytes, as the router config's `cut.byte`. Rust: `FactLevelRule`.
public struct FactLevelRule: Sendable, Equatable {
    /// The variant whose score is `A`; it is the kind's trusted variant while
    /// the rule applies (its best span is the span read, its probability the
    /// entry's confidence).
    public let strong: String
    /// The strong variant's accept byte.
    public let tA: UInt8
    /// The backup band floor: an `A` in `bA..<tA` needs a weak variant.
    public let bA: UInt8
    /// Weak variant → its accept byte, never `strong`; empty for "A alone"
    /// (then `bA == tA`).
    public let tB: [String: UInt8]

    public init(strong: String, tA: UInt8, bA: UInt8, tB: [String: UInt8]) {
        self.strong = strong; self.tA = tA; self.bA = bA; self.tB = tB
    }
}
