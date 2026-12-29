import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension BitmapEvaluator {
    // MARK: - Default insertion (§ 7.9.5)

    /// Prepend default filters for any concern the caller did
    /// not constrain. Insertion is order-stable but the precise position
    /// is not observable — `evaluateBitmapTier` ANDs the entire chain.
    ///
    /// Each default has a classifier that recognises any Filter case
    /// covering that concern; this includes the named-defaults
    /// (`.currentlyBelieve`, `.trustworthy`) and the
    /// general cases that constrain the same axis (`.state`,
    /// `.trustAtMost`, `.sensitivity`, etc.), so a caller saying
    /// "give me only `.contested` state" suppresses the
    /// `.currentlyBelieve` default rather than ANDing both.
    ///
    /// No confirmation default is inserted. Freshly captured drawers are
    /// unconfirmed by design; callers that need the aging/retention-vouched
    /// subset must ask for `.userConfirmed` explicitly.
    static func insertDefaults(
        _ chain: [Filter], includeSensitivityDefault: Bool = true
    ) -> [Filter] {
        var result = chain
        if !chain.contains(where: isBitmapStateFilter) {
            result.insert(.currentlyBelieve, at: 0)
        }
        if !chain.contains(where: isBitmapTrustFilter) {
            result.insert(.trustworthy, at: 0)
        }
        if includeSensitivityDefault && !chain.contains(where: isBitmapSensitivityFilter) {
            // Sensitivity default — ceiling is `.elevated`, the Normal-tier
            // ceiling per data-movement privacy tiers (Normal tier = normal +
            // elevated; restricted = Private tier; secret = Secret tier).
            // `restricted` and `secret` are excluded from default recall. This
            // is the no-claims posture: this evaluator takes no access claims (SPEC
            // § 9.2), so the ceiling is the same for every caller. A caller that needs
            // another ceiling sets an explicit sensitivity constraint; conditional on
            // absence, that constraint suppresses this default rather than AND-ing
            // against it.
            result.insert(.sensitivityAtMost(.elevated), at: 0)
        }
        if !chain.contains(where: isRecallTierFilter) {
            // Recall tier default (SPEC_CONSOLIDATION_VAGUE_RECALL §4.2).
            // `.currentAndVague` includes ordinary drawers and vague items but
            // excludes absorbed constituents (`represented_by_vague = 1`, bit 21).
            // Until a constituent is absorbed every drawer has bit 21 = 0, so the
            // default is a no-op. Conditional on absence so an explicit
            // tier from the caller suppresses this default.
            result.insert(.recallTier(.currentAndVague), at: 0)
        }
        return result
    }

    private static func isBitmapStateFilter(_ f: Filter) -> Bool {
        switch f {
        case .currentlyBelieve, .usedToBelieve, .knewOnceAndErased,
             .state, .stateInCluster:
            return true
        case .all(let fs), .any(let fs):
            return fs.contains(where: isBitmapStateFilter)
        case .not(let inner):
            return isBitmapStateFilter(inner)
        default:
            return false
        }
    }

    private static func isBitmapTrustFilter(_ f: Filter) -> Bool {
        switch f {
        case .trustworthy, .requiresConfirmation, .trust, .trustAtMost:
            return true
        case .all(let fs), .any(let fs):
            return fs.contains(where: isBitmapTrustFilter)
        case .not(let inner):
            return isBitmapTrustFilter(inner)
        default:
            return false
        }
    }

    static func isBitmapSensitivityFilter(_ f: Filter) -> Bool {
        switch f {
        case .sensitivity, .sensitivityAtMost:
            return true
        case .all(let fs), .any(let fs):
            return fs.contains(where: isBitmapSensitivityFilter)
        case .not(let inner):
            return isBitmapSensitivityFilter(inner)
        default:
            return false
        }
    }

    /// Classifier for the recall tier default axis (§4.2).
    /// Returns true when `f` is — or contains (recursively in .all/.any/.not)
    /// — a `.recallTier` filter. Same shape as `isBitmapSensitivityFilter`.
    private static func isRecallTierFilter(_ f: Filter) -> Bool {
        switch f {
        case .recallTier:
            return true
        case .all(let fs), .any(let fs):
            return fs.contains(where: isRecallTierFilter)
        case .not(let inner):
            return isRecallTierFilter(inner)
        default:
            return false
        }
    }
}
