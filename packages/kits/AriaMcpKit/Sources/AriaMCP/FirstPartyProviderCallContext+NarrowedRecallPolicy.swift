extension FirstPartyProviderCallContext {
    /// The policy one call receives: this session's policy narrowed by the
    /// daemon authority's.
    ///
    /// A manager session (`holdsRecallPolicy`) takes the lower sensitivity of
    /// its own and the authority's (lower raw value, as in
    /// `FirstPartyRecallPolicy.restricted(by:)`), so no grant lifts it; every
    /// other session takes `restricted(by:)`. Exportability is exportable-only
    /// when either side requires it, in both cases.
    func narrowedRecallPolicy(by authority: FirstPartyRecallPolicy) -> FirstPartyRecallPolicy {
        guard holdsRecallPolicy else { return recallPolicy.restricted(by: authority) }
        return FirstPartyRecallPolicy(
            maximumSensitivity: authority.maximumSensitivity.rawValue < recallPolicy.maximumSensitivity.rawValue
                ? authority.maximumSensitivity : recallPolicy.maximumSensitivity,
            exportability: recallPolicy.exportability == .exportableOnly || authority.exportability == .exportableOnly
                ? .exportableOnly : .any
        )
    }
}
