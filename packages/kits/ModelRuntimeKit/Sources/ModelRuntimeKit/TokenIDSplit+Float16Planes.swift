extension TokenIDSplit {
    /// The form's digit planes of `ids` as Float16, most significant first;
    /// each plane holds `ids.count` values in id order. Every digit is at most
    /// 2047, which Float16 holds exactly, so each value equals its digit.
    /// Throws `RuntimeFailure.inferenceFailed` when any id is below 0 or past
    /// the form's bound, before any plane is made. Each digit converts by
    /// value in a closure: an unapplied `Float16.init` over UInt16 resolves to
    /// `init(bitPattern:)`, which turns digit 53 into the subnormal 53 * 2^-24.
    public func float16Planes(_ ids: [Int]) throws -> [[Float16]] {
        try digits(ids).map { plane in plane.map { Float16($0) } }
    }
}
