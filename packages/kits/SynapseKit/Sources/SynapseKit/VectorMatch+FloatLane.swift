import Foundation

extension VectorMatch {
    /// The float-lane `distance` for a raw float distance `d`: `d` scaled by
    /// 10 000 and rounded to nearest, ties away from zero.
    ///
    /// The conversion saturates exactly as the Rust port's `as i32` cast does,
    /// so the two ports report the same integer for every input: a value at or
    /// beyond the Int32 range (an L2 or dot distance that overflowed to an
    /// infinity, or a finite value too large to scale) clamps to
    /// `Int32.max` / `Int32.min`, and NaN maps to 0. A plain `Int(_:)` would
    /// trap on an infinity or NaN.
    static func floatLaneDistance(_ d: Float) -> Int {
        let scaled = (d * 10_000).rounded()
        if scaled.isNaN { return 0 }
        // Float(Int32.max) rounds up to 2^31, so `>=` catches every value the
        // Int32 range cannot hold; Float(Int32.min) is exactly -2^31.
        if scaled >= Float(Int32.max) { return Int(Int32.max) }
        if scaled <= Float(Int32.min) { return Int(Int32.min) }
        return Int(scaled)
    }
}
