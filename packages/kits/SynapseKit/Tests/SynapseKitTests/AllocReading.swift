// AllocReading.swift: what an AllocProbe measurement saw.

#if canImport(Darwin)

/// What a measurement saw.
struct AllocReading: Sendable, Equatable {
    /// Blocks allocated (malloc, calloc, realloc, aligned allocation).
    let allocations: Int
    /// Highest net live bytes at any moment during the measurement, counting
    /// only blocks allocated inside it (a block freed inside that was
    /// allocated before it makes the net fall below zero, which the peak
    /// ignores).
    let peakLiveBytes: Int
}

#endif
