extension RecallShape {
    /// Resolve the effective candidate-pool depth for a computed engine default.
    ///
    /// When `frontierK` is `nil` the engine default is returned unchanged. When
    /// set, the override is clamped to `[frontierKFloor, frontierKCeiling]` so a
    /// recipe cannot widen the pool past the engine ceiling or narrow it below the
    /// engine floor.
    ///
    /// - Parameter engineDefault: the RecallDirector's computed `frontierK`.
    /// - Returns: the clamped override, or `engineDefault` when no override is set.
    public func effectiveFrontierK(engineDefault: Int) -> Int {
        guard let override = frontierK else { return engineDefault }
        return min(Self.frontierKCeiling, max(Self.frontierKFloor, override))
    }
}
