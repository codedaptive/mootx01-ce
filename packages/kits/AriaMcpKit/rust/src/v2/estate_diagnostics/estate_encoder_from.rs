use super::EstateEncoder;

impl From<genius_locus_kit::EncoderPlacementReport> for EstateEncoder {
    fn from(report: genius_locus_kit::EncoderPlacementReport) -> Self {
        Self {
            kind: report.kind.as_str().to_owned(),
            lane: report.lane.as_str().to_owned(),
            model_id: report.model_id,
            requested_unit: report.requested_unit.as_str().to_owned(),
            unit: report.unit.as_str().to_owned(),
            fallback_reason: report.fallback_reason,
        }
    }
}
