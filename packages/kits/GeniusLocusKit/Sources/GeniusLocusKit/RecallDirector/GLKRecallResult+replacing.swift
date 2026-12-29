import LocusKit

extension GLKRecallResult {
    /// A copy of this result with `request`, `hits`, `degradedStages`,
    /// `withheldBySensitivity`, `crossEncoder`, and/or `route` replaced, with
    /// every other field (including the WholeRecordDense lane status, when
    /// compiled) carried over. The director's filter, cross-encoder,
    /// trace-failure and degradation paths and the ARIA anchor-exclusion path
    /// derive results through this so no caller has to spell the
    /// trait-dependent field.
    ///
    /// `route` uses the double-optional pattern: pass `nil` to keep the
    /// current value (default), `.some(nil)` to clear it, or `.some("key")`
    /// to set a new value. This matches the `crossEncoder` parameter.
    public func replacing(
        request: GLKRecallRequest? = nil,
        hits: [RecallHit]? = nil,
        degradedStages: [String]? = nil,
        withheldBySensitivity: Int? = nil,
        crossEncoder: CrossEncoderReport?? = nil,
        route: String?? = nil
    ) -> GLKRecallResult {
        GLKRecallResult(
            request: request ?? self.request, plan: plan, unionProfile: unionProfile,
            hits: hits ?? self.hits,
            withheldBySensitivity: withheldBySensitivity ?? self.withheldBySensitivity,
            denseLaneStatus: denseLaneStatus,
            degradedStages: degradedStages ?? self.degradedStages,
            laneRanks: laneRanks, queryLatticeAnchor: queryLatticeAnchor,
            crossEncoder: crossEncoder ?? self.crossEncoder,
            route: route ?? self.route)
    }
}
