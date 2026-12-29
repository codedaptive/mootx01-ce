extension RecallShape {
    /// Whether the given dense lane key inverts its objective to FARTHEST
    /// (anti-similarity). Returns `false` for any key not in `antiSimilarLanes`
    /// — so an empty set keeps every lane nearest (the back-compat default).
    ///
    /// - Parameter laneKey: a dense lane identifier (`"dense:<modelID>"`).
    /// - Returns: `true` when the lane should query the farthest variant.
    public func isAntiSimilar(_ laneKey: String) -> Bool {
        antiSimilarLanes.contains(laneKey)
    }
}
