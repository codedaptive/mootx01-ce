// SensitivityGrantLedger+Ceiling.swift
// The sensitivity ceilings a recall reads from the live grant.

import Foundation
import LocusKit

extension SensitivityGrantLedger {

    /// The effective sensitivity ceiling `Filter` to inject into a recall
    /// frame's filter chain, or `nil` when neither tier is granted — in
    /// which case the caller injects nothing and `BitmapEvaluator`'s own
    /// default (`sensitivityAtMost(.elevated)`) applies unchanged.
    ///
    /// Injecting a `Filter.sensitivityAtMost` case here is what makes
    /// `BitmapEvaluator.insertDefaults` skip its own default insertion —
    /// see that function's doc comment: "Conditional on absence so an
    /// explicit sensitivity constraint from the caller suppresses this
    /// default rather than AND-ing against it." This ledger IS that
    /// caller-side constraint; `BitmapEvaluator` itself has no
    /// sensitivity-grant awareness, per "the substrate does not
    /// orchestrate AI; consumers reach it through ARIA."
    func ceilingFilter(now: Date) -> Filter? {
        switch liveTier(now: now) {
        case .secret:
            return .sensitivityAtMost(.secret)
        case .restricted:
            return .sensitivityAtMost(.restricted)
        case nil:
            return nil
        }
    }

    /// The adjective sensitivity a read may reach under the live grant: the
    /// grant's tier, or `nil` when neither tier is granted (the caller then
    /// keeps its own default read ceiling). It maps tiers as `liveGrant` does
    /// (secret to `.secret`, restricted to `.restricted`). In the community
    /// daemon `FirstPartyUnlockGrantRecallPolicyAuthority` reads it as the
    /// read ceiling of a verified Community call.
    func ceilingSensitivity(now: Date) -> AdjectiveSensitivity? {
        switch liveTier(now: now) {
        case .secret:
            return .secret
        case .restricted:
            return .restricted
        case nil:
            return nil
        }
    }
}
