// UInt64 as a random number generator, for ShapeLadderTests' bounded-plan test.

/// A deterministic generator for the bounded-plan test.
extension UInt64: @retroactive RandomNumberGenerator {
    public mutating func next() -> UInt64 {
        self = self &* 6364136223846793005 &+ 1442695040888963407
        return self
    }
}
