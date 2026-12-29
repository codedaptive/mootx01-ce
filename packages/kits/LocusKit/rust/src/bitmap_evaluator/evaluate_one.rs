// One function of 161 lines; stays whole under the small-files conversion's no-logic-change rule.
use super::*;
use super::bit_layout::*;

impl BitmapEvaluator {
    /// Compile a single Filter case to a bitmap-tier predicate. Cases
    /// outside the bitmap tier (structured / content)
    /// pass at this stage; they are evaluated in their respective
    /// tiers.
    pub(super) fn evaluate_one(filter: &Filter, adj: i64, op: i64, prov: i64) -> bool {
        match filter {
            // State axis (adjective bits 0–5). A cluster filter admits only the
            // declared raws of its cluster, compared on the raw field. An
            // undeclared raw is in no set and matches no cluster filter, so it
            // is never read as a declared state (LOCUSKIT_SPEC § B-8c). Tombstone 33 is
            // excluded before this match, in `evaluate_bitmap_tier`.
            Filter::CurrentlyBelieve => declared_state_raws::is_currently_believed(state_raw_of(adj)),
            Filter::UsedToBelieve => declared_state_raws::contains(state_raw_of(adj), declared_state_raws::KNEW_PAST),
            Filter::KnewOnceAndErased => declared_state_raws::contains(state_raw_of(adj), declared_state_raws::TERMINAL),
            Filter::State(s) => and_mask(adj, ADJ_STATE_MASK, s.raw_value()),
            Filter::StateInCluster(c) => declared_state_raws::contains(
                state_raw_of(adj),
                match c {
                    StateCluster::KnowNow => declared_state_raws::CURRENTLY_BELIEVED,
                    StateCluster::KnewPast => declared_state_raws::KNEW_PAST,
                    StateCluster::Terminal => declared_state_raws::TERMINAL,
                },
            ),

            // Trust axis (adjective bits 18–23)
            Filter::Trustworthy => threshold_compare(
                adj,
                ADJ_TRUST_MASK,
                ADJ_TRUST_SHIFT,
                ThresholdOp::LessThan,
                TRUST_THRESHOLD,
            ),
            Filter::RequiresConfirmation => threshold_compare(
                adj,
                ADJ_TRUST_MASK,
                ADJ_TRUST_SHIFT,
                ThresholdOp::GreaterThanOrEqual,
                TRUST_THRESHOLD,
            ),
            Filter::Trust(t) => and_mask(adj, ADJ_TRUST_MASK, t.raw_value() << ADJ_TRUST_SHIFT),
            Filter::TrustAtMost(t) => threshold_compare(
                adj,
                ADJ_TRUST_MASK,
                ADJ_TRUST_SHIFT,
                ThresholdOp::LessThanOrEqual,
                t.raw_value(),
            ),

            // Adjective sensitivity axis (adjective bits 6–11). Distinct
            // from the provenance sensitivity axis (bits 30–35 of
            // `provenance`); Filter cases route to the adjective axis
            // per spec § 7.9.2 because that is the access-gate-relevant
            // tier. `SensitivityAtMost` reads the field through the typed
            // decoder, so an undeclared raw reads as Secret: it is admitted
            // only by a Secret ceiling (LOCUSKIT_SPEC § B-8c).
            Filter::Sensitivity(s) => and_mask(adj, ADJ_SENS_MASK, s.raw_value() << ADJ_SENS_SHIFT),
            Filter::SensitivityAtMost(s) => {
                // `shift_extract` takes a low-aligned mask, so pass the six-bit
                // width (0x3F), not `ADJ_SENS_MASK`, which sits at bit 6.
                let raw = shift_extract(adj, ADJ_SENS_SHIFT, 0x3F);
                crate::adjectives::AdjectiveSensitivity::from_raw(raw).raw_value() <= s.raw_value()
            }

            // Exportability axis (adjective bits 12–17)
            Filter::Exportable => and_mask(
                adj,
                ADJ_EXPORT_MASK,
                AdjectiveExportability::Public.raw_value() << ADJ_EXPORT_SHIFT,
            ),
            Filter::Contained => and_mask(
                adj,
                ADJ_EXPORT_MASK,
                AdjectiveExportability::Private.raw_value() << ADJ_EXPORT_SHIFT,
            ),

            // Provenance — confirmation axis (bits 18–23)
            Filter::UserConfirmed => threshold_compare(
                prov,
                PROV_CONFIRM_MASK,
                PROV_CONFIRM_SHIFT,
                ThresholdOp::GreaterThanOrEqual,
                PROV_USER_CONFIRMED,
            ),
            Filter::AutomatedConfirmedOnly => and_mask(
                prov,
                PROV_CONFIRM_MASK,
                Confirmation::AutomatedConfirmed.raw_value() << PROV_CONFIRM_SHIFT,
            ),
            Filter::Unconfirmed => and_mask(prov, PROV_CONFIRM_MASK, 0),

            // Provenance — other axes
            Filter::SourceType(s) => {
                and_mask(prov, PROV_SOURCE_MASK, s.raw_value() << PROV_SOURCE_SHIFT)
            }
            Filter::ConfidenceAtLeast(c) => threshold_compare(
                prov,
                PROV_CONFIDENCE_MASK,
                PROV_CONFIDENCE_SHIFT,
                ThresholdOp::GreaterThanOrEqual,
                c.raw_value(),
            ),
            Filter::Channel(ch) => and_mask(
                prov,
                PROV_CHANNEL_MASK,
                ch.raw_value() << PROV_CHANNEL_SHIFT,
            ),

            // Operational axes
            Filter::CaptureChannel(c) => {
                and_mask(op, OP_CHANNEL_MASK, c.raw_value() << OP_CHANNEL_SHIFT)
            }
            Filter::ContentKind(k) => and_mask(
                op,
                OP_CONTENT_KIND_MASK,
                k.raw_value() << OP_CONTENT_KIND_SHIFT,
            ),
            Filter::HasFeatureFlag(flag) => {
                // Feature flags are already bit-positioned; a non-zero
                // intersection means at least one requested flag is set.
                (op & *flag) != 0
            }

            // Recall tier gate (SPEC_CONSOLIDATION_VAGUE_RECALL §4.2,
            // cookbook §2.4.2). Evaluates against the operational bitmap bits
            // 20–21: is_vague (bit 20) and represented_by_vague (bit 21).
            Filter::RecallTier(tier) => {
                use crate::drawer_operational::DrawerFeatureFlags;
                use crate::filter::RecallTier;
                match tier {
                    RecallTier::CurrentAndVague => {
                        // Default: include ordinary drawers (bit 21 = 0) and vague
                        // items (bit 20 = 1, bit 21 = 0). Exclude absorbed constituents
                        // (bit 21 = 1). Predicate: (op & 0x200000) == 0
                        (op & DrawerFeatureFlags::REPRESENTED_BY_VAGUE) == 0
                    }
                    RecallTier::All => {
                        // No bitmap gate — include everything.
                        true
                    }
                    RecallTier::VagueOnly => {
                        // Only vague items: bit 20 must be set.
                        (op & DrawerFeatureFlags::IS_VAGUE) != 0
                    }
                    RecallTier::CurrentOnly => {
                        // Only ordinary episodic drawers: neither bit 20 nor bit 21.
                        (op & (DrawerFeatureFlags::IS_VAGUE
                            | DrawerFeatureFlags::REPRESENTED_BY_VAGUE))
                            == 0
                    }
                }
            }

            // Composition — bitmap-tier portion. Structured / content
            // children pass at this tier and are re-evaluated in the
            // structured / content stages where they belong.
            Filter::All(fs) => fs.iter().all(|f| Self::evaluate_one(f, adj, op, prov)),
            Filter::Any(fs) => fs.iter().any(|f| Self::evaluate_one(f, adj, op, prov)),
            Filter::Not(f) => !Self::evaluate_one(f, adj, op, prov),

            // Non-bitmap cases — pass at this tier, evaluated in their
            // own tier below. Includes structured (room / wing / time
            // / lattice) and content (ContentMatches).
            _ => true,
        }
    }
}
