//! `EstateCoordinator::endorse_tunnel`: Model-reviewer endorsement of a Proposed tunnel (review
//! ladder: endorse can NEVER activate, see the lifecycle note below).

use super::*;

impl EstateCoordinator {
    /// Model-reviewer endorsement of a Proposed tunnel (review ladder:
    /// endorse can NEVER activate, see the lifecycle note below).
    ///
    /// Appends to the ext ledger (one vote per distinct endorser —
    /// idempotent), sets the endorsed bit (14), and sets the contested
    /// bit (15) when the ledger already holds a model objection.
    /// Lifecycle is NOT touched: only the user activates, through
    /// `Estate::respond_to_tunnel(accept: true)`. `now` is epoch
    /// milliseconds. Returns
    /// (new_endorser, distinct_endorsers, contested).
    pub fn endorse_tunnel(
        &self,
        handle: &EstateHandle,
        tunnel_id: &str,
        endorser_id: &str,
        tier_lens: crate::brain::tiered_contradiction_search::ContradictionTier,
        now: i64,
    ) -> Result<(bool, usize, bool), VerbDispatchError> {
        use locus_kit::tunnel_operational::TunnelLifecycle;
        use locus_kit::tunnel_review_ledger::TunnelReviewLedger;
        use persistence_kit::timestamp::format_iso8601_whole_seconds;

        let remap_err = |e: locus_kit::error::LocusKitError| {
            VerbDispatchError::from(remap("endorseTunnel", tunnel_id, e))
        };
        if endorser_id.is_empty() {
            return Err(remap_err(locus_kit::error::LocusKitError::InvalidContent(
                "endorserID must not be empty".to_string(),
            )));
        }
        let estate = self.estate_for_verb(handle)?;
        let tunnel = estate
            .get_tunnel(tunnel_id)
            .map_err(remap_err)?
            .ok_or_else(|| {
                remap_err(locus_kit::error::LocusKitError::TunnelNotFound {
                    id: tunnel_id.to_string(),
                })
            })?;
        if tunnel.lifecycle() != TunnelLifecycle::Proposed {
            return Err(remap_err(locus_kit::error::LocusKitError::InvalidContent(
                format!(
                    "tunnel {} is {:?} — only a proposed tunnel can be endorsed",
                    tunnel_id,
                    tunnel.lifecycle()
                ),
            )));
        }
        let mut ledger =
            TunnelReviewLedger::parse(tunnel.ext.as_deref()).map_err(remap_err)?;
        let new_endorser = ledger.record_endorsement(
            endorser_id,
            &format_iso8601_whole_seconds(now),
            tier_lens.raw_value() as i64,
        );
        let mut updated = tunnel.with_endorsed();
        if ledger.is_contested_evidence() {
            updated = updated.with_contested();
        }
        match estate.stamp_tunnel_review(
            tunnel_id,
            updated.operational_bitmap,
            ledger.serialized().as_deref(),
        ) {
            Ok(()) => {}
            Err(locus_kit::error::LocusKitError::TunnelNoLongerProposed { .. }) => {
                // Concurrent respond_to_tunnel moved the lifecycle between our read and
                // this write — the model vote is a no-op; the user's decision prevails.
                return Ok((false, 0, false));
            }
            Err(e) => return Err(remap_err(e)),
        }
        Ok((
            new_endorser,
            ledger.distinct_endorser_count(),
            updated.is_contested(),
        ))
    }
}
