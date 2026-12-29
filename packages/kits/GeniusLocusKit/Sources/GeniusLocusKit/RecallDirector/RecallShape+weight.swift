extension RecallShape {
    /// The signed weight for a lane key. Returns `defaultWeight(for:)` for any
    /// key absent from `laneWeights` — `1.0` for every key except
    /// `SignalKey.vector`, whose default is `0`.
    ///
    /// - Parameter laneKey: a stable lane identifier — a retrieval lane
    ///   (`"locus"`, `"bm25"`, `"hamming"`, `"dense"`, `"dense:<modelID>"`), a
    ///   matrix/graph/preference column (`"fieldFit"`, `"coOccurrence"`,
    ///   `"temporal"`, `"graph"`, `"preference"`) or a `signal:*` key. See the
    ///   lane-key scheme in the `RecallShape` type doc (`RecallShape.swift`).
    /// - Returns: the configured weight, or the key's default when absent.
    public func weight(for laneKey: String) -> Float {
        laneWeights[laneKey] ?? Self.defaultWeight(for: laneKey)
    }

    /// The weight a lane key carries when no shape and no provisioned default
    /// names it. `1.0` (neutral) for every key except `SignalKey.vector`, which
    /// defaults to `0`: the whole-record vector column (Hamming + dense) is out
    /// of the fused score by ruling (the span rerank
    /// stage carries the semantic signal) and a shape brings it back by setting
    /// the key explicitly. The director's weight resolver and `weight(for:)`
    /// both read this, so the two agree.
    public static func defaultWeight(for laneKey: String) -> Float {
        laneKey == SignalKey.vector ? 0 : 1.0
    }
}
