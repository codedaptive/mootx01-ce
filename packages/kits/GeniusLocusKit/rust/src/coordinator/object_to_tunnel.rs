//! `EstateCoordinator::object_to_tunnel`: Model-reviewer rejection/objection on a Proposed tunnel.

use super::*;

impl EstateCoordinator {
    /// Model-reviewer rejection/objection on a Proposed tunnel.
    ///
    /// Records the objection and reviewer identity, then: with NO model
    /// endorsement the proposal WITHDRAWS (the AI-rejected path — the
    /// objection entry makes it reopenable, and the decline matrix
    /// suppresses at this tier and below, never above); with a model
    /// endorsement present the tunnel STAYS Proposed and the contested
    /// bit (15) is set — genuine model disagreement is the most
    /// user-worthy queue position. Returns (withdrawn, contested).
    pub fn object_to_tunnel(
        &self,
        handle: &EstateHandle,
        tunnel_id: &str,
        reviewer_id: &str,
        tier_lens: crate::brain::tiered_contradiction_search::ContradictionTier,
        now: i64,
    ) -> Result<(bool, bool), VerbDispatchError> {
        use locus_kit::tunnel_operational::TunnelLifecycle;
        use locus_kit::tunnel_review_ledger::TunnelReviewLedger;
        use persistence_kit::timestamp::format_iso8601_whole_seconds;

        let remap_err = |e: locus_kit::error::LocusKitError| {
            VerbDispatchError::from(remap("objectToTunnel", tunnel_id, e))
        };
        if reviewer_id.is_empty() {
            return Err(remap_err(locus_kit::error::LocusKitError::InvalidContent(
                "reviewerID must not be empty".to_string(),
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
                    "tunnel {} is {:?} — only a proposed tunnel can be objected to",
                    tunnel_id,
                    tunnel.lifecycle()
                ),
            )));
        }
        let mut ledger =
            TunnelReviewLedger::parse(tunnel.ext.as_deref()).map_err(remap_err)?;
        ledger.record_objection(
            reviewer_id,
            &format_iso8601_whole_seconds(now),
            tier_lens.raw_value() as i64,
        );
        ledger.record_review(reviewer_id);

        let contested = ledger.is_contested_evidence();
        let updated = if contested {
            // Endorsed elsewhere → stays proposed, marked contested.
            tunnel.with_contested()
        } else {
            // AI-rejected: withdraw. The ledger's objection entry is the
            // reopenable record.
            tunnel.with_lifecycle(TunnelLifecycle::Withdrawn)
        };
        match estate.stamp_tunnel_review(
            tunnel_id,
            updated.operational_bitmap,
            ledger.serialized().as_deref(),
        ) {
            Ok(()) => {}
            Err(locus_kit::error::LocusKitError::TunnelNoLongerProposed { .. }) => {
                // Concurrent respond_to_tunnel moved the lifecycle between our read and
                // this write — the model vote is a no-op; the user's decision prevails.
                return Ok((false, false));
            }
            Err(e) => return Err(remap_err(e)),
        }
        Ok((!contested, contested))
    }
}
