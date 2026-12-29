import Foundation

/// Lattice region — a closed interval `[low, high]` over the
/// integer lattice axis that the manifest's `zoom_window_low` /
/// `zoom_window_high` rows occupy.
///
/// Per GENIUSLOCUSKIT_SPEC § 5 B-4, each estate declares a window over
/// the shared lattice, and "overlap" between a query region and an
/// estate is non-emptiness of the intersection. The region is closed
/// on both ends so a single-point region `[k, k]` is meaningful (a query
/// at exactly one lattice node, useful for unit tests and pinpoint reads).
public struct LatticeRegion: Sendable, Equatable {

    /// Lower bound of the region, inclusive.
    public let low: Int

    /// Upper bound of the region, inclusive.
    public let high: Int

    /// Construct a region. `low` must be `<= high`; otherwise the
    /// coordinator raises `.invalidLatticeRegion` when the region
    /// is presented to `fanOutRecall`.
    public init(low: Int, high: Int) {
        self.low = low
        self.high = high
    }
}
