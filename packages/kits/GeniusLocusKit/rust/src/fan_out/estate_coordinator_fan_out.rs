// fan_out/estate_coordinator_fan_out.rs — the EstateCoordinator fan-out verbs:
// the overlap predicate and the routed recall.

use super::{EstateRecallContribution, LatticeRegion};
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::handle::EstateHandle;
use locus_kit::filter::RecallFrame;

impl EstateCoordinator {
    /// The handles of all open estates whose zoom windows overlap
    /// `region`.
    ///
    /// Overlap is non-emptiness of the closed-interval intersection:
    /// `region.low <= h.zoom_window_high && region.high >= h.zoom_window_low`.
    pub fn estates_overlapping(
        &self,
        region: LatticeRegion,
    ) -> Result<Vec<EstateHandle>, GeniusLocusKitError> {
        if region.low > region.high {
            return Err(GeniusLocusKitError::InvalidLatticeRegion {
                low: region.low,
                high: region.high,
            });
        }
        let mut out: Vec<EstateHandle> = self
            .handles()
            .into_iter()
            .filter(|h| h.zoom_window_low <= region.high && h.zoom_window_high >= region.low)
            .collect();
        // Sort by UUID so results come back in a deterministic order across runs.
        // The conformance gate compares the SET, not the sequence.
        out.sort_by_key(|h| h.estate_uuid);
        Ok(out)
    }

    /// Route `frame` to every open estate whose zoom window overlaps
    /// `region`, then return one contribution per contributing estate
    /// carrying that estate's recalled drawer ids.
    ///
    /// Each overlapping handle runs the supplied `RecallFrame` through its
    /// live `locus_kit::Estate.recall` (via the coordinator's internal
    /// `recall`, which leaves `trace_limit` None — fan-out is an
    /// internal read, B-10a compliant), and the resulting drawer ids
    /// are bundled into an `EstateRecallContribution` tagged with the
    /// originating handle. Estates disjoint from `region` are not
    /// consulted, so no work is done in them and they are absent from
    /// the result.
    ///
    /// `now` is explicit per the substrate's determinism convention.
    ///
    /// - Errors: `InvalidLatticeRegion` if `region.low > region.high`.
    pub fn fan_out_recall(
        &self,
        frame: RecallFrame,
        region: LatticeRegion,
        now: i64,
    ) -> Result<Vec<EstateRecallContribution>, GeniusLocusKitError> {
        let targets = self.estates_overlapping(region)?;
        let mut contributions: Vec<EstateRecallContribution> =
            Vec::with_capacity(targets.len());
        for handle in targets {
            // `recall` returns EstateNotOpen only if the handle is not in
            // the registry; `estates_overlapping` sourced these handles
            // from that same registry, so a miss means the registry was
            // mutated mid-fan-out (a close raced an in-flight fan-out).
            // Skip the missing entry rather than fail.
            let drawers = match self.recall(&handle, frame.clone(), now) {
                Ok(drawers) => drawers,
                Err(_) => continue,
            };
            let drawer_ids = drawers.into_iter().map(|d| d.id).collect();
            contributions.push(EstateRecallContribution { handle, drawer_ids });
        }
        Ok(contributions)
    }
}
