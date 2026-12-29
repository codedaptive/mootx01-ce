//! `EstateCoordinator::conflict_projection_sweep`: Run one typed conflict-projection sweep over
//! `handle` (DCP M3 — the proving lane; the lexical hunter proposes).

use super::*;

impl EstateCoordinator {
    /// Run one typed conflict-projection sweep over `handle` (DCP M3 —
    /// the proving lane; the lexical hunter proposes). Pure read:
    /// no tunnel proposals, no writes.
    pub fn conflict_projection_sweep(
        &self,
        handle: &EstateHandle,
    ) -> Result<crate::brain::conflict_projection_sweep::ConflictProjectionSweepReport, VerbDispatchError>
    {
        use crate::brain::conflict_projection_sweep::{pair_key, run_sweep, SWEEP_DEFAULT_BUCKET_CAP};
        use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};
        use substrate_ml::conflict_projection::ConflictRuleRegistry;

        let estate = self.estate_for_verb(handle)?;
        let remap_err = |e: locus_kit::error::LocusKitError| {
            VerbDispatchError::from(remap("conflictProjectionSweep", "", e))
        };
        let facts = estate.all_kg_facts().map_err(remap_err)?;

        // One drawer walk for both per-drawer inputs: validity instants
        // and sensitivity ceilings. LocusKit's clock is
        // epoch-millisecond; the sweep core's identity domain is whole
        // seconds (KI-003) — the division happens HERE, at the seam.
        let mut event_time_seconds = std::collections::HashMap::new();
        let mut sensitivity_raw = std::collections::HashMap::new();
        for drawer in estate.all_drawers().map_err(remap_err)? {
            event_time_seconds.insert(drawer.id.clone(), drawer.event_time.div_euclid(1000));
            sensitivity_raw
                .insert(drawer.id.clone(), drawer.adjective_sensitivity().raw_value());
        }

        // Accepted supersession: an ACTIVE supersedes tunnel between the
        // two source drawers (review-accept sets lifecycle Active).
        let mut accepted_pairs = std::collections::HashSet::new();
        for tunnel in estate.all_tunnels().map_err(remap_err)? {
            if tunnel.kind == TunnelKind::Supersedes
                && tunnel.lifecycle() == TunnelLifecycle::Active
            {
                if let (Some(s), Some(t)) =
                    (tunnel.source_drawer_id.as_ref(), tunnel.target_drawer_id.as_ref())
                {
                    accepted_pairs.insert(pair_key(s, t));
                }
            }
        }

        Ok(run_sweep(
            &facts,
            &event_time_seconds,
            &sensitivity_raw,
            &accepted_pairs,
            &ConflictRuleRegistry::v01(),
            SWEEP_DEFAULT_BUCKET_CAP,
        ))
    }
}
