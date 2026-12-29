use super::*;

impl BitmapEvaluator {
    // -----------------------------------------------------------------
    // Default insertion (§ 7.9.5)
    // -----------------------------------------------------------------

    /// Prepend default filters for any concern the caller did
    /// not constrain. Insertion is order-stable but the precise
    /// position is not observable — `evaluate_bitmap_tier` ANDs the
    /// entire chain.
    ///
    /// Each default has a classifier that recognises any `Filter` case
    /// covering that concern; this includes the named-defaults
    /// (`CurrentlyBelieve`, `Trustworthy`) and the
    /// general cases that constrain the same axis (`State`,
    /// `TrustAtMost`, `Sensitivity`, etc.), so a caller saying "give
    /// me only `Contested` state" suppresses the `CurrentlyBelieve`
    /// default rather than ANDing both.
    ///
    /// No confirmation default is inserted. Freshly captured drawers are
    /// unconfirmed by design; callers that need the aging/retention-vouched
    /// subset must ask for `UserConfirmed` explicitly.
    pub(super) fn insert_defaults(chain: &[Filter], include_sensitivity_default: bool) -> Vec<Filter> {
        let mut result: Vec<Filter> = chain.to_vec();
        if !chain.iter().any(Self::is_bitmap_state_filter) {
            result.insert(0, Filter::CurrentlyBelieve);
        }
        if !chain.iter().any(Self::is_bitmap_trust_filter) {
            result.insert(0, Filter::Trustworthy);
        }
        if include_sensitivity_default && !chain.iter().any(Self::is_bitmap_sensitivity_filter) {
            // Sensitivity default — ceiling is `Elevated`, the Normal-tier
            // ceiling per data-movement privacy tiers / VK-TIER-01 mapping (Normal
            // tier = normal + elevated; restricted = Private tier; secret =
            // Secret tier). `Restricted` and `Secret` are excluded from
            // default recall. This is the no-claims posture: § 9.2
            // access claims (future ARIA_MCP) can LOWER the ceiling when a
            // caller's grant set does not include elevated content. Conditional
            // on absence so an explicit sensitivity constraint from the caller
            // suppresses this default rather than AND-ing against it.
            result.insert(
                0,
                Filter::SensitivityAtMost(crate::adjectives::AdjectiveSensitivity::Elevated),
            );
        }
        if !chain.iter().any(Self::is_recall_tier_filter) {
            // Recall tier default (SPEC_CONSOLIDATION_VAGUE_RECALL §4.2).
            // `CurrentAndVague` includes ordinary drawers and vague items but
            // excludes absorbed constituents (`represented_by_vague = 1`, bit 21).
            // Drawers with bit 21 clear pass this predicate, so the default excludes
            // only absorbed constituents. Conditional on absence so an explicit
            // tier from the caller suppresses this default.
            result.insert(0, Filter::RecallTier(crate::filter::RecallTier::CurrentAndVague));
        }
        result
    }

    fn is_bitmap_state_filter(f: &Filter) -> bool {
        match f {
            Filter::CurrentlyBelieve
            | Filter::UsedToBelieve
            | Filter::KnewOnceAndErased
            | Filter::State(_)
            | Filter::StateInCluster(_) => true,
            Filter::All(fs) | Filter::Any(fs) => fs.iter().any(Self::is_bitmap_state_filter),
            Filter::Not(inner) => Self::is_bitmap_state_filter(inner),
            _ => false,
        }
    }

    fn is_bitmap_trust_filter(f: &Filter) -> bool {
        match f {
            Filter::Trustworthy
            | Filter::RequiresConfirmation
            | Filter::Trust(_)
            | Filter::TrustAtMost(_) => true,
            Filter::All(fs) | Filter::Any(fs) => fs.iter().any(Self::is_bitmap_trust_filter),
            Filter::Not(inner) => Self::is_bitmap_trust_filter(inner),
            _ => false,
        }
    }

    pub(super) fn is_bitmap_sensitivity_filter(f: &Filter) -> bool {
        match f {
            Filter::Sensitivity(_) | Filter::SensitivityAtMost(_) => true,
            Filter::All(fs) | Filter::Any(fs) => fs.iter().any(Self::is_bitmap_sensitivity_filter),
            Filter::Not(inner) => Self::is_bitmap_sensitivity_filter(inner),
            _ => false,
        }
    }

    /// Classifier for the recall tier default axis (§ 4.2 of SPEC_CONSOLIDATION_VAGUE_RECALL).
    /// Returns true when `f` is — or contains (recursively in All/Any/Not) — a `RecallTier` filter.
    /// Same shape as `is_bitmap_sensitivity_filter`.
    fn is_recall_tier_filter(f: &Filter) -> bool {
        match f {
            Filter::RecallTier(_) => true,
            Filter::All(fs) | Filter::Any(fs) => fs.iter().any(Self::is_recall_tier_filter),
            Filter::Not(inner) => Self::is_recall_tier_filter(inner),
            _ => false,
        }
    }
}
