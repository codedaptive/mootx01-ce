// HammingNN+InitialHeapCapacity.swift: the top-K heap's initial reservation.

extension HammingNN {
    /// Bound the reservation by the candidate lower bound to avoid allocating for an arbitrarily large k.
    internal static func initialHeapCapacity(k: Int, candidateLowerBound: Int) -> Int {
        Swift.min(k, candidateLowerBound)
    }
}
