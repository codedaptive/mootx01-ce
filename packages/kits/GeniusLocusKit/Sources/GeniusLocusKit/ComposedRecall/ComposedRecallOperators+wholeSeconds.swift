import Foundation

extension ComposedRecallOperators {
    // MARK: whole seconds

    /// `date` as whole epoch seconds, floored toward minus infinity.
    ///
    /// The INTERFACE types `ComposedRow.event_time` as i64 epoch seconds and
    /// the Rust port floors milliseconds with `div_euclid(1000)` when it
    /// builds a row. Swift keeps the stored `Date` and floors here, at every
    /// split, order and threshold compare, so both ports put sub-second and
    /// pre-epoch instants in the same second. The result stays a `Double`
    /// holding a whole number: no `Int` narrowing, so no trap on a far date.
    static func wholeSeconds(_ date: Date) -> Double {
        floor(date.timeIntervalSince1970)
    }
}
