// updateInflightHighWater.swift

import Synchronization

/// Update the in-flight high-water mark if `current` exceeds the stored value.
/// Uses a compare-exchange loop so concurrent updaters converge on the true max.
/// `compareExchange` returns `(exchanged: Bool, original: Int)` — on failure the
/// `original` (current stored value) is the value to retry with.
@inline(__always)
func updateInflightHighWater(_ current: Int) {
    var stored = globalInflightHighWater.load(ordering: .relaxed)
    while current > stored {
        let (exchanged, original) = globalInflightHighWater.compareExchange(
            expected: stored, desired: current, ordering: .relaxed
        )
        if exchanged { break }
        // Another writer updated the HWM between our load and compare-exchange;
        // retry with the value that is now stored.
        stored = original
    }
}
