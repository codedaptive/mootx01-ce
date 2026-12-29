// GeniusLocusKit+setReindexDrainWindow.swift
//
// The test seam that shortens `reindexMissing`'s small-delta drain wait.
// Part of the GeniusLocusKit actor; its stored state is in GeniusLocusKit.swift.

extension GeniusLocusKit {

    /// Set `reindexDrainWindow` (a stored actor property cannot be assigned
    /// from outside the actor); the seam tests use to shorten the drain wait.
    internal func setReindexDrainWindow(_ window: Duration) {
        reindexDrainWindow = window
    }
}
