extension LatticeScoreError: CustomStringConvertible {
    /// Only `invalidPolicy` has a Rust display twin, `LatticeVerbError::InvalidPolicy`.
    /// Rust carries `invalidResult` and `unavailable` as `Underlying` reasons,
    /// not as distinct cases.
    public var description: String {
        switch self {
        case .invalidPolicy: "invalid lattice policy"
        case .invalidResult: "invalid lattice result"
        case .unavailable: "lattice scoring unavailable"
        }
    }
}
