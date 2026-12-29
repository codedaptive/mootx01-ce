//! `EstateCoordinator::encoder_placements`: every encoder placement report of
//! one estate, read from the registered seams.

use corpus_kit::encoder::CrossEncoderProfile;

use super::encoder_placement_kind::EncoderPlacementKind;
use super::encoder_placement_report::EncoderPlacementReport;
use crate::coordinator::EstateCoordinator;
use crate::cross_encoder_lifecycle::CrossEncoderLane;
#[cfg(feature = "cross-encoder")]
use crate::cross_encoder_stage::reason;
use crate::encoder_compute_units::EncoderLane;
use crate::EstateHandle;

impl EstateCoordinator {
    /// Where each encoder of the estate at `handle` runs, per lane: the span
    /// encoder's recall and bulk reports when one is registered and its lane
    /// is live (none while the span-encoder lane is dead for this open), then
    /// the cross encoder's when this build can load one (feature
    /// `cross-encoder`) or a scorer slot is held. Empty when the estate has
    /// no encoder. Reads the registered seams only; never loads a model.
    pub fn encoder_placements(&self, handle: &EstateHandle) -> Vec<EncoderPlacementReport> {
        use EncoderLane::{Bulk, Recall};
        use EncoderPlacementKind::{Cross, Span};
        let mut reports = Vec::new();
        let units = self.encoder_compute_units();
        let span_encoder = match self.span_encoder_lane_dead_cause(handle) {
            Some(_) => None,
            None => self.span_encoders.get(handle),
        };
        if let Some(encoder) = span_encoder {
            let model_id = encoder.spec().model_id.clone();
            let recall = encoder.compute_placement();
            reports.push(EncoderPlacementReport::from_placement(Span, Recall, model_id.clone(), units.compute, recall.clone()));
            reports.push(if units.shares_one_encoder() {
                EncoderPlacementReport::from_placement(Span, Bulk, model_id, units.bulk, recall)
            } else if let Some(crate::coordinator::BulkSpanEncoderSlot::Loaded(bulk)) = self.bulk_span_encoders.borrow().get(handle) {
                EncoderPlacementReport::from_placement(Span, Bulk, model_id, units.bulk, bulk.compute_placement())
            } else {
                EncoderPlacementReport::not_loaded(Span, Bulk, model_id, units.bulk, None)
            });
        }
        let packaged = CrossEncoderProfile::minilm_l6().model_id;
        let recall_cross = match self.pair_scorers.borrow().get(handle) {
            Some(CrossEncoderLane::Resident { scorer, .. }) => Some(EncoderPlacementReport::from_placement(
                Cross, Recall, scorer.profile().model_id.clone(), units.compute, scorer.compute_placement(),
            )),
            #[cfg(feature = "cross-encoder")]
            Some(CrossEncoderLane::Off { reason }) => {
                Some(EncoderPlacementReport::not_loaded(Cross, Recall, packaged.clone(), units.compute, Some(reason.clone())))
            }
            #[cfg(feature = "cross-encoder")]
            Some(CrossEncoderLane::Retrying { .. }) => Some(EncoderPlacementReport::not_loaded(
                Cross, Recall, packaged.clone(), units.compute, Some(reason::TEMPORARILY_UNAVAILABLE.to_string()),
            )),
            // Checked and not resident (lane on, idle), or never checked.
            Some(CrossEncoderLane::Idle { .. }) | None => cfg!(feature = "cross-encoder")
                .then(|| EncoderPlacementReport::not_loaded(Cross, Recall, packaged.clone(), units.compute, None)),
        };
        if let Some(recall) = recall_cross {
            let bulk = if units.shares_one_encoder() {
                EncoderPlacementReport { lane: Bulk, requested_unit: units.bulk, ..recall.clone() }
            } else if let Some(scorer) = self.bulk_pair_scorers.borrow().get(handle) {
                EncoderPlacementReport::from_placement(
                    Cross, Bulk, scorer.profile().model_id.clone(), units.bulk, scorer.compute_placement(),
                )
            } else {
                EncoderPlacementReport::not_loaded(Cross, Bulk, recall.model_id.clone(), units.bulk, None)
            };
            reports.push(recall);
            reports.push(bulk);
        }
        reports
    }
}
