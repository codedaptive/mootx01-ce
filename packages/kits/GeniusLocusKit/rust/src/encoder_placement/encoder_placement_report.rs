//! One encoder placement report and its serve-start stderr line.

use corpus_kit::encoder::{ComputePlacement, PlacementUnit};

use super::encoder_placement_kind::EncoderPlacementKind;
use super::encoder_placement_unit::EncoderPlacementUnit;
use crate::encoder_compute_units::EncoderLane;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncoderPlacementReport {
    pub kind: EncoderPlacementKind,
    pub lane: EncoderLane,
    pub model_id: String,
    pub requested_unit: PlacementUnit,
    pub unit: EncoderPlacementUnit,
    pub fallback_reason: Option<String>,
    pub provider: Option<String>,
}

impl EncoderPlacementReport {
    pub fn from_placement(
        kind: EncoderPlacementKind,
        lane: EncoderLane,
        model_id: String,
        requested_unit: PlacementUnit,
        placement: Option<ComputePlacement>,
    ) -> Self {
        let (unit, fallback_reason, provider) = match placement {
            Some(placement) => (placement.unit.into(), placement.fallback_reason, Some(placement.provider)),
            None => (EncoderPlacementUnit::Cpu, None, None),
        };
        Self { kind, lane, model_id, requested_unit, unit, fallback_reason, provider }
    }

    pub fn not_loaded(
        kind: EncoderPlacementKind,
        lane: EncoderLane,
        model_id: String,
        requested_unit: PlacementUnit,
        reason: Option<String>,
    ) -> Self {
        Self {
            kind,
            lane,
            model_id,
            requested_unit,
            unit: EncoderPlacementUnit::NotLoaded,
            fallback_reason: reason,
            provider: None,
        }
    }

    pub fn serve_line(&self, estate_uuid: &[u8; 16]) -> String {
        let mut line = format!(
            "mootx01 encoder: estate {} {} {} {} on {}",
            uuid::Uuid::from_bytes(*estate_uuid),
            self.model_id,
            self.kind.as_str(),
            self.lane.as_str(),
            self.unit.as_str()
        );
        if let Some(provider) = &self.provider {
            line.push_str(&format!("/{provider}"));
        }
        if self.unit.as_str() != self.requested_unit.as_str() {
            line.push_str(&format!(" (requested {})", self.requested_unit.as_str()));
        }
        if let Some(reason) = &self.fallback_reason {
            line.push_str(&format!(" (fallback: {reason})"));
        }
        line
    }
}

#[cfg(test)]
#[path = "encoder_placement_report_tests.rs"]
mod tests;
